package luzarixbrowser_test

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"sync"
	"testing"
	"time"

	lb "github.com/Luzarix/Luzarix-Browser/clients/go/luzarixbrowser"
)

func waitState(t *testing.T, client *lb.Client, status string) {
	t.Helper()
	deadline := time.After(60 * time.Second)
	for {
		select {
		case event, ok := <-client.Events():
			if !ok {
				t.Fatal("the session ended while waiting")
			}
			var state struct {
				Status string `json:"status"`
			}
			if event.Name == lb.EventProfileState && event.Decode(&state) == nil && state.Status == status {
				return
			}
		case <-deadline:
			t.Fatalf("no profile reached %s", status)
		}
	}
}

func TestScenarioCreateStartOpenSnapshotStop(t *testing.T) {
	client := connect(t, "profile.*", "page.*")
	ctx := context.Background()
	if client.Hello.Version != lb.APIVersion {
		t.Fatalf("hello: %+v", client.Hello)
	}
	var created struct {
		Profile struct{ Name string } `json:"profile"`
	}
	if err := client.Call(ctx, lb.MethodProfilesCreate, map[string]any{"meta": map[string]any{"name": "GoScenario"}},
		&created); err != nil || created.Profile.Name != "GoScenario" {
		t.Fatalf("create: %v %+v", err, created)
	}
	if err := client.Call(ctx, lb.MethodProfilesStart, map[string]any{"profile": "GoScenario"}, nil); err != nil {
		t.Fatal(err)
	}
	waitState(t, client, "running")
	var page struct{ URL string }
	if err := client.Call(ctx, lb.MethodPagesOpen, map[string]any{"profile": "GoScenario",
		"url": "https://example.com/login"}, &page); err != nil || page.URL != "https://example.com/login" {
		t.Fatalf("open: %v %+v", err, page)
	}
	var snapshot struct {
		Model struct{ URL string } `json:"model"`
	}
	if err := client.Call(ctx, lb.MethodTracerSnapshot, map[string]any{"profile": "GoScenario"}, &snapshot); err != nil ||
		snapshot.Model.URL != "https://example.com/login" {
		t.Fatalf("snapshot: %v %+v", err, snapshot)
	}
	if err := client.Call(ctx, lb.MethodProfilesStop, map[string]any{"profile": "GoScenario"}, nil); err != nil {
		t.Fatal(err)
	}
	if err := client.Call(ctx, lb.MethodProfilesDelete, map[string]any{"profile": "GoScenario"}, nil); err != nil {
		t.Fatal(err)
	}
}

func TestErrorsCarryTheirKind(t *testing.T) {
	client := connect(t)
	ctx := context.Background()
	err := client.Call(ctx, lb.MethodProfilesGet, map[string]any{"profile": "there-is-no-such-profile"}, nil)
	if !lb.IsKind(err, lb.KindNotFound) || !errors.Is(err, &lb.APIError{Kind: lb.KindNotFound}) {
		t.Fatalf("want not_found, got %v", err)
	}
	var api *lb.APIError
	if !errors.As(err, &api) || api.Retryable || api.Code != -32004 {
		t.Fatalf("error object: %+v", api)
	}
	for range 2 {
		err = client.Call(ctx, lb.MethodProfilesCreate, map[string]any{"meta": map[string]any{"name": "GoTwice"}}, nil)
	}
	if !lb.IsKind(err, lb.KindConflict) {
		t.Fatalf("want conflict, got %v", err)
	}
	err = client.Call(ctx, lb.MethodProfilesCreate, map[string]any{"meta": map[string]any{"name": "GoWrong"},
		"no_such_member": 1}, nil)
	if !lb.IsKind(err, lb.KindInvalidParams) {
		t.Fatalf("want invalid_params, got %v", err)
	}
	_ = client.Call(ctx, lb.MethodProfilesDelete, map[string]any{"profile": "GoTwice"}, nil)
}

func TestPipelinedCallsAreMatchedByID(t *testing.T) {
	client := connect(t)
	var wait sync.WaitGroup
	failures := make(chan error, 40)
	for range 40 {
		wait.Add(1)
		go func() {
			defer wait.Done()
			var info map[string]any
			if err := client.Call(context.Background(), lb.MethodServiceInfo, nil, &info); err != nil || info["version"] == nil {
				failures <- fmt.Errorf("info: %v %v", err, info)
			}
		}()
	}
	wait.Wait()
	close(failures)
	for err := range failures {
		t.Error(err)
	}
}

func TestCallsFailAfterClose(t *testing.T) {
	client := connect(t)
	_ = client.Close()
	err := client.Call(context.Background(), lb.MethodServiceInfo, nil, nil)
	if !errors.Is(err, lb.ErrClosed) {
		t.Fatalf("want ErrClosed, got %v", err)
	}
	if _, open := <-client.Events(); open {
		t.Fatal("the events channel stays open after Close")
	}
}

func TestNoServiceWithoutStartIsUnavailable(t *testing.T) {
	address := filepath.Join(t.TempDir(), "nobody.sock")
	if runtime.GOOS == "windows" {
		address = `\\.\pipe\lb-go-nobody-listens`
	}
	_, err := lb.Connect(context.Background(), lb.Options{Endpoint: address})
	if !errors.Is(err, lb.ErrServiceUnavailable) {
		t.Fatalf("want ErrServiceUnavailable, got %v", err)
	}
}

func TestEventDecodes(t *testing.T) {
	event := lb.Event{Name: "x", Params: json.RawMessage(`{"a": 1}`)}
	var payload struct{ A int }
	if err := event.Decode(&payload); err != nil || payload.A != 1 {
		t.Fatalf("decode: %v %+v", err, payload)
	}
}

func TestAClientStartsTheServiceWhenNoneRuns(t *testing.T) {
	lbd, engine := binaries(t)
	svc := environment(t, lbd, engine)
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	client, err := lb.Connect(ctx, lb.Options{Client: "go-tests-start/1.0", Endpoint: svc.endpoint, StartService: true})
	if err != nil {
		t.Fatalf("connect with start: %v", err)
	}
	defer client.Close()
	if err := client.Call(ctx, lb.MethodServiceShutdown, map[string]any{"stop_profiles": true}, nil); err != nil {
		t.Fatal(err)
	}
	pid := filepath.Join(svc.data, "lbd.pid")
	for range 100 {
		if _, err := os.Stat(pid); err != nil {
			return
		}
		time.Sleep(100 * time.Millisecond)
	}
	t.Fatal("the service ended after its shutdown")
}
