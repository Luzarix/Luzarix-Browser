//go:build windows

// Command saveframes starts a profile, opens a page and saves a few of its frames as PNG files, read from shared
// memory. Run with Luzarix Browser installed or LB_LBD naming an `lbd`:
//
//	go run ./examples/saveframes [folder]
package main

import (
	"context"
	"errors"
	"fmt"
	"image"
	"image/png"
	"log"
	"os"
	"path/filepath"
	"time"

	lb "github.com/Luzarix/Luzarix-Browser/clients/go/luzarixbrowser"
)

const profile = "Frames example"

func main() {
	folder := "frames"
	if len(os.Args) > 1 {
		folder = os.Args[1]
	}
	if err := run(folder); err != nil {
		log.Fatal(err)
	}
}

func run(folder string) error {
	ctx, cancel := context.WithTimeout(context.Background(), 3*time.Minute)
	defer cancel()
	client, err := lb.Connect(ctx, lb.Options{Client: "saveframes/1.0", Events: []string{"profile.*"}, StartService: true})
	if err != nil {
		return err
	}
	defer client.Close()
	target := map[string]any{"profile": profile}
	err = client.Call(ctx, lb.MethodProfilesDelete, target, nil)
	if err != nil && !lb.IsKind(err, lb.KindNotFound) {
		return err
	}
	if err := client.Call(ctx, lb.MethodProfilesCreate, map[string]any{"meta": map[string]any{"name": profile},
		"device": map[string]any{"generate": map[string]any{"os": "windows"}}}, nil); err != nil {
		return err
	}
	if err := client.Call(ctx, lb.MethodProfilesStart, target, nil); err != nil {
		return err
	}
	for event := range client.Events() {
		var state struct{ Status string }
		if event.Name == lb.EventProfileState && event.Decode(&state) == nil && state.Status == "running" {
			break
		}
	}
	if err := client.Call(ctx, lb.MethodPagesOpen,
		map[string]any{"profile": profile, "url": "https://example.com/"}, nil); err != nil {
		return err
	}
	if err := save(ctx, client, folder); err != nil {
		return err
	}
	if err := client.Call(ctx, lb.MethodProfilesStop, target, nil); err != nil {
		return err
	}
	return client.Call(ctx, lb.MethodProfilesDelete, target, nil)
}

func save(ctx context.Context, client *lb.Client, folder string) error {
	var delivery struct{ Frames, Name string }
	if err := client.Call(ctx, lb.MethodFramesOpen,
		map[string]any{"profile": profile, "kind": "ring", "max_fps": 10}, &delivery); err != nil {
		return err
	}
	ring, err := lb.OpenFrameRing(delivery.Name)
	if err != nil {
		return err
	}
	defer ring.Close()
	if err := os.MkdirAll(folder, 0o755); err != nil {
		return err
	}
	var frame lb.Frame
	for index := range 3 {
		// A still page draws nothing new: stop at the first quiet two seconds.
		quiet, cancel := context.WithTimeout(ctx, 2*time.Second)
		err := ring.Read(quiet, &frame)
		cancel()
		if errors.Is(err, context.DeadlineExceeded) {
			break
		} else if err != nil {
			return err
		}
		path := filepath.Join(folder, fmt.Sprintf("frame-%d.png", index))
		if err := write(path, &frame); err != nil {
			return err
		}
		fmt.Printf("%s %dx%d changed: %v\n", path, frame.Width, frame.Height, frame.Damage)
	}
	return client.Call(ctx, lb.MethodFramesClose, map[string]any{"profile": profile, "frames": delivery.Frames}, nil)
}

// write turns the frame's B, G, R, X rows into an opaque PNG.
func write(path string, frame *lb.Frame) error {
	picture := image.NewNRGBA(image.Rect(0, 0, frame.Width, frame.Height))
	for y := range frame.Height {
		row := frame.Pixels[y*frame.Stride:]
		for x := range frame.Width {
			at := picture.PixOffset(x, y)
			picture.Pix[at], picture.Pix[at+1], picture.Pix[at+2], picture.Pix[at+3] = row[x*4+2], row[x*4+1], row[x*4], 255
		}
	}
	file, err := os.Create(path)
	if err != nil {
		return err
	}
	defer file.Close()
	return png.Encode(file, picture)
}
