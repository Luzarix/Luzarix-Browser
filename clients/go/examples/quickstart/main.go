// Command quickstart starts the profile "Shop", opens a page and stops the profile. Run with Luzarix
// Browser installed or LB_LBD naming an `lbd`:
//
//	go run ./examples/quickstart
package main

import (
	"context"
	"fmt"
	"log"
	"time"

	lb "github.com/Luzarix/Luzarix-Browser/clients/go/luzarixbrowser"
)

func main() {
	if err := run(); err != nil {
		log.Fatal(err)
	}
}

func run() error {
	ctx, cancel := context.WithTimeout(context.Background(), 2*time.Minute)
	defer cancel()
	client, err := lb.Connect(ctx, lb.Options{Client: "quickstart/1.0", Events: []string{"profile.*"}, StartService: true})
	if err != nil {
		return err
	}
	defer client.Close()
	target := map[string]any{"profile": "Shop"}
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
		map[string]any{"profile": "Shop", "url": "https://example.com/login"}, nil); err != nil {
		return err
	}
	fmt.Println("the page is open")
	// Another program made the profile (`lbctl`, say), so stopping it takes `force`.
	return client.Call(ctx, lb.MethodProfilesStop, map[string]any{"profile": "Shop", "force": true}, nil)
}
