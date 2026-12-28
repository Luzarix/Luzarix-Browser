package luzarixbrowser_test

import (
	"context"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"sync"
	"testing"
	"time"

	lb "github.com/Luzarix/Luzarix-Browser/clients/go/luzarixbrowser"
)

// service is a real lbd on a data folder and endpoint of its own, with the fake engine as the engine.
type service struct {
	data, endpoint string
	process        *exec.Cmd
}

// binaries finds lbd and the fake engine of the workspace's debug build (`cargo build --workspace` in service/).
func binaries(t *testing.T) (lbd, engine string) {
	t.Helper()
	target := os.Getenv("CARGO_TARGET_DIR")
	if target == "" {
		config, _ := os.ReadFile(filepath.Join("..", "..", "..", "service", ".cargo", "config.toml"))
		for _, line := range strings.Split(string(config), "\n") {
			if key, value, ok := strings.Cut(line, "="); ok && strings.TrimSpace(key) == "target-dir" {
				target = strings.Trim(strings.TrimSpace(value), `"`)
			}
		}
	}
	if target == "" {
		target = filepath.Join("..", "..", "..", "service", "target")
	}
	suffix := ""
	if runtime.GOOS == "windows" {
		suffix = ".exe"
	}
	lbd = filepath.Join(target, "debug", "lbd"+suffix)
	engine = filepath.Join(target, "debug", "lb-fake-engine"+suffix)
	for _, path := range []string{lbd, engine} {
		if _, err := os.Stat(path); err != nil {
			// A skipped test looks like a passed one: in CI the programs must be there.
			if os.Getenv("CI") != "" {
				t.Fatalf("%s is not built (cargo build --workspace in service/)", path)
			}
			t.Skipf("%s is not built (cargo build --workspace in service/)", path)
		}
	}
	return lbd, engine
}

func environment(t *testing.T, lbd, engine string) *service {
	t.Helper()
	data := t.TempDir()
	name := fmt.Sprintf("lb-go-%d-%d", os.Getpid(), time.Now().UnixNano())
	endpoint := filepath.Join(data, "lbd.sock")
	if runtime.GOOS == "windows" {
		endpoint = `\\.\pipe\` + name
	}
	for key, value := range map[string]string{"LB_DATA_DIR": data, "LB_API_ENDPOINT": endpoint, "LB_LBD": lbd,
		"LB_ENGINE_EXECUTABLE": engine, "LB_GEO_OFFLINE": "1", "LB_QUIET_SECONDS": "30"} {
		t.Setenv(key, value)
	}
	return &service{data: data, endpoint: endpoint}
}

var (
	shared     *service
	sharedOnce sync.Once
)

// runningService starts one lbd for the tests of this package.
func runningService(t *testing.T) *service {
	t.Helper()
	lbd, engine := binaries(t)
	sharedOnce.Do(func() {
		shared = environment(t, lbd, engine)
		shared.process = exec.Command(lbd)
		if err := shared.process.Start(); err != nil {
			t.Fatalf("lbd did not start: %v", err)
		}
	})
	if shared == nil || shared.process == nil {
		t.Skip("the shared service did not start")
	}
	for key, value := range map[string]string{"LB_DATA_DIR": shared.data, "LB_API_ENDPOINT": shared.endpoint} {
		t.Setenv(key, value)
	}
	return shared
}

func TestMain(m *testing.M) {
	code := m.Run()
	if shared != nil && shared.process != nil {
		ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
		defer cancel()
		if client, err := lb.Connect(ctx, lb.Options{Endpoint: shared.endpoint}); err == nil {
			_ = client.Call(ctx, lb.MethodServiceShutdown, map[string]any{"stop_profiles": true}, nil)
			_ = client.Close()
		}
		_ = shared.process.Wait()
	}
	os.Exit(code)
}

func connect(t *testing.T, events ...string) *lb.Client {
	t.Helper()
	svc := runningService(t)
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()
	var client *lb.Client
	var err error
	for range 100 { // lbd needs a moment to listen
		if client, err = lb.Connect(ctx, lb.Options{Client: "go-tests/1.0", Events: events, Endpoint: svc.endpoint}); err == nil {
			t.Cleanup(func() { _ = client.Close() })
			return client
		}
		time.Sleep(100 * time.Millisecond)
	}
	t.Fatalf("no connection: %v", err)
	return nil
}
