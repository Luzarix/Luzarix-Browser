package luzarixbrowser_test

import (
	"context"
	"encoding/json"
	"testing"

	"github.com/Luzarix/Luzarix-Browser/clients/go/luzarixbrowser/api"
)

func TestTypedParamsLeaveOutOnlyWhatWasNotSet(t *testing.T) {
	off := false
	for wanted, params := range map[string]any{
		`{"url":"socks5://host:1"}`:           api.ProxyAddParams{URL: "socks5://host:1"},
		`{"url":"socks5://host:1","tags":[]}`: api.ProxyAddParams{URL: "socks5://host:1", Tags: []string{}},
		`{"history":false}`:                   api.ExportInclude{History: &off},
		`{"query":{"css":"a"}}`:               api.ElementLocator{Query: &api.Query{CSS: "a"}},
		`{"generate":{}}`:                     api.DeviceSource{Generate: &api.FingerprintRequest{}},
	} {
		written, err := json.Marshal(params)
		if err != nil || string(written) != wanted {
			t.Errorf("%s, want %s (%v)", written, wanted, err)
		}
	}
}

func TestTypedScenario(t *testing.T) {
	client := connect(t, "profile.*")
	ctx := context.Background()
	created, err := api.Call(ctx, client, api.MethodProfilesCreate, api.ProfileCreateParams{
		Meta:   api.ProfileMeta{Name: "GoTyped"},
		Device: api.DeviceSource{Generate: &api.FingerprintRequest{OS: ptr(api.OsNameWindows)}},
	})
	if err != nil || created.Profile.Name != "GoTyped" {
		t.Fatalf("create: %v %+v", err, created)
	}
	if _, err := api.Call(ctx, client, api.MethodProfilesStart, api.ProfileStartParams{Profile: "GoTyped"}); err != nil {
		t.Fatal(err)
	}
	waitState(t, client, "running")
	page, err := api.Call(ctx, client, api.MethodPagesOpen,
		api.PageOpenParams{Profile: "GoTyped", URL: ptr("https://example.com/login")})
	if err != nil || page.URL != "https://example.com/login" {
		t.Fatalf("open: %v %+v", err, page)
	}
	snapshot, err := api.Call(ctx, client, api.MethodTracerSnapshot, api.SnapshotParams{Profile: "GoTyped"})
	if err != nil || snapshot.Model == nil || snapshot.Model.URL != page.URL {
		t.Fatalf("snapshot: %v %+v", err, snapshot)
	}
	if _, err := api.Call(ctx, client, api.MethodProfilesStop, api.ProfileStopParams{Profile: "GoTyped"}); err != nil {
		t.Fatal(err)
	}
	if _, err := api.Call(ctx, client, api.MethodProfilesDelete, api.ProfileAction{Profile: "GoTyped"}); err != nil {
		t.Fatal(err)
	}
}

func ptr[T any](value T) *T { return &value }
