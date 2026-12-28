package luzarixbrowser_test

import (
	"bytes"
	"context"
	"errors"
	"os"
	"slices"
	"testing"
	"time"

	lb "github.com/Luzarix/Luzarix-Browser/clients/go/luzarixbrowser"
)

func openRing(t *testing.T, name string) *lb.FrameRing {
	t.Helper()
	ring, err := lb.OpenFrameRing(name)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = ring.Close() })
	return ring
}

func read(ring *lb.FrameRing, frame *lb.Frame, limit time.Duration) error {
	ctx, cancel := context.WithTimeout(context.Background(), limit)
	defer cancel()
	return ring.Read(ctx, frame)
}

func TestRingFrameCarriesPixelsAndDamage(t *testing.T) {
	writer := makeRing(t, ringName(), 8, 4)
	ring := openRing(t, writer.name)
	var frame lb.Frame
	if err := read(ring, &frame, 0); !errors.Is(err, context.DeadlineExceeded) {
		t.Fatalf("before the first frame: %v", err)
	}
	writer.publish(0x42, false, [4]uint32{1, 1, 2, 2}, [4]uint32{4, 0, 4, 4})
	if err := read(ring, &frame, time.Second); err != nil {
		t.Fatal(err)
	}
	if frame.Number != 1 || frame.Width != 8 || frame.Height != 4 || frame.Stride != 32 || frame.DPR != 1.5 ||
		!bytes.Equal(frame.Pixels, bytes.Repeat([]byte{0x42}, 128)) || frame.Content != (lb.Rect{Width: 8, Height: 4}) ||
		!slices.Equal(frame.Damage, []lb.Rect{{1, 1, 2, 2}, {4, 0, 4, 4}}) {
		t.Fatalf("frame: %+v", frame)
	}
	if err := read(ring, &frame, 50*time.Millisecond); !errors.Is(err, context.DeadlineExceeded) {
		t.Fatalf("the same frame twice: %v", err)
	}
}

func TestRingSkipsAFrameBeingWrittenAndWakes(t *testing.T) {
	writer := makeRing(t, ringName(), 8, 4)
	ring := openRing(t, writer.name)
	var frame lb.Frame
	writer.publish(1, true)
	if err := read(ring, &frame, 100*time.Millisecond); !errors.Is(err, context.DeadlineExceeded) {
		t.Fatalf("a torn frame was read: %v", err)
	}
	time.AfterFunc(200*time.Millisecond, func() { writer.publish(2, false) })
	if err := read(ring, &frame, 5*time.Second); err != nil || frame.Number != 2 {
		t.Fatalf("%v %d", err, frame.Number)
	}
}

func TestRingConsumerEntriesAreTakenAndGivenBack(t *testing.T) {
	writer := makeRing(t, ringName(), 8, 4)
	first, second := openRing(t, writer.name), openRing(t, writer.name)
	pid := uint64(os.Getpid())
	if entries := writer.consumers(); entries != [8]uint64{pid, pid} {
		t.Fatalf("taken: %v", entries)
	}
	_ = first.Close()
	_ = second.Close()
	if entries := writer.consumers(); entries != [8]uint64{} {
		t.Fatalf("given back: %v", entries)
	}
}

func TestRingLargerOneOfTheSameNameIsTakenOver(t *testing.T) {
	first := makeRing(t, ringName(), 8, 4)
	ring := openRing(t, first.name)
	var frame lb.Frame
	first.publish(1, false)
	if err := read(ring, &frame, time.Second); err != nil {
		t.Fatal(err)
	}
	first.close()
	followed := make(chan bool)
	go func() {
		time.Sleep(200 * time.Millisecond)
		second := makeRing(t, first.name, 64, 32)
		second.publish(2, false)
		followed <- second.existed
	}()
	err := read(ring, &frame, 5*time.Second)
	if existed := <-followed; existed {
		t.Fatal("the reader still held the closed ring")
	}
	if err != nil || frame.Width != 64 || frame.Height != 32 {
		t.Fatalf("%v %dx%d", err, frame.Width, frame.Height)
	}
}

func TestRingMissingOrEnded(t *testing.T) {
	if _, err := lb.OpenFrameRing(`Local\luzarix-browser-frames-nobody`); err == nil {
		t.Fatal("a ring that is not there was opened")
	}
	writer := makeRing(t, ringName(), 8, 4)
	ring := openRing(t, writer.name)
	writer.close()
	if err := read(ring, &lb.Frame{}, 5*time.Second); !errors.Is(err, lb.ErrDeliveryEnded) {
		t.Fatalf("%v", err)
	}
}

func TestRingOfAServiceGivesEveryFrameOnce(t *testing.T) {
	client := connect(t, "profile.*")
	ctx := context.Background()
	target := map[string]any{"profile": "GoFrames"}
	must := func(err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}
	must(client.Call(ctx, lb.MethodProfilesCreate, map[string]any{"meta": map[string]any{"name": "GoFrames"}}, nil))
	must(client.Call(ctx, lb.MethodProfilesStart, target, nil))
	waitState(t, client, "running")
	defer func() {
		_ = client.Call(ctx, lb.MethodProfilesStop, map[string]any{"profile": "GoFrames", "force": true}, nil)
	}()
	must(client.Call(ctx, lb.MethodPagesOpen, map[string]any{"profile": "GoFrames", "url": "https://example.com/"}, nil))
	var delivery struct {
		Frames, Name  string
		Width, Height int
	}
	must(client.Call(ctx, lb.MethodFramesOpen, map[string]any{"profile": "GoFrames", "kind": "ring", "max_fps": 30},
		&delivery))
	ring := openRing(t, delivery.Name)
	var frame lb.Frame
	last := uint64(0)
	for range 5 {
		must(read(ring, &frame, 5*time.Second))
		if frame.Number <= last || frame.Width != delivery.Width || frame.Height != delivery.Height ||
			len(frame.Pixels) != frame.Stride*frame.Height {
			t.Fatalf("frame %d after %d: %dx%d", frame.Number, last, frame.Width, frame.Height)
		}
		last = frame.Number
	}
	must(client.Call(ctx, lb.MethodFramesClose, map[string]any{"profile": "GoFrames", "frames": delivery.Frames}, nil))
	begun := time.Now()
	for read(ring, &frame, 5*time.Second) == nil {
	}
	if time.Since(begun) > 4*time.Second {
		t.Fatal("the closed delivery was not noticed")
	}
}
