package luzarixbrowser_test

import (
	"context"
	"os"
	"path/filepath"
	"testing"
	"time"

	lb "github.com/Luzarix/Luzarix-Browser/clients/go/luzarixbrowser"
)

// A portable copy of the program: the client starts its `lbd` and talks to that one, not to the user's.
func TestAPortableCopyHasAServiceOfItsOwn(t *testing.T) {
	lbd, _ := binaries(t)
	for name, value := range map[string]string{"LB_DATA_DIR": "", "LB_API_ENDPOINT": "", "LB_GEO_OFFLINE": "1"} {
		t.Setenv(name, value)
	}
	_ = os.Unsetenv("LB_DATA_DIR") // for lbd an empty name is a name
	_ = os.Unsetenv("LB_API_ENDPOINT")
	folder, err := os.MkdirTemp("", "lb-go-portable-")
	if err != nil {
		t.Fatal(err)
	}
	copied := filepath.Join(folder, "Browser ä")
	data := filepath.Join(copied, "Luzarix Browser Data")
	if err := os.MkdirAll(data, 0o755); err != nil {
		t.Fatal(err)
	}
	program, err := os.ReadFile(lbd)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(copied, "lbd.exe"), program, 0o755); err != nil {
		t.Fatal(err)
	}
	t.Setenv("LB_LBD", filepath.Join(copied, "lbd.exe"))
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	client, err := lb.Connect(ctx, lb.Options{Client: "go-tests-portable/1.0", StartService: true})
	if err != nil {
		t.Fatal(err)
	}
	defer client.Close()
	var info struct {
		DataDir string `json:"data_dir"`
	}
	if err := client.Call(ctx, lb.MethodServiceInfo, nil, &info); err != nil {
		t.Fatal(err)
	}
	if info.DataDir != data {
		t.Fatalf("the service keeps its data in %q, not in %q", info.DataDir, data)
	}
	if err := client.Call(ctx, lb.MethodServiceShutdown, map[string]any{}, nil); err != nil {
		t.Fatal(err)
	}
}
