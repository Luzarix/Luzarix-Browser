package luzarixbrowser

import (
	"context"
	"fmt"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"time"
)

const (
	productFolder    = "Luzarix Browser"
	portableFolder   = "Luzarix Browser Data"
	dataDirVariable  = "LB_DATA_DIR"
	endpointVariable = "LB_API_ENDPOINT"
	lbdVariable      = "LB_LBD"
	// StartTimeout is how long a client waits for a service it started (docs/reference/api.md "Transport").
	StartTimeout = 10 * time.Second
)

// Options of Connect.
type Options struct {
	// Client is `name/version`; the name is recorded as the creator of the profiles this client creates.
	Client string
	// Events lists the events to receive: exact names (`profile.state`) or groups (`page.*`).
	Events []string
	// Endpoint overrides the per-user endpoint (also LB_API_ENDPOINT).
	Endpoint string
	// StartService starts `lbd` when none listens.
	StartService bool
	// Token for remote access (docs/reference/api.md "Session"); empty on the local endpoint.
	Token string
}

// APIEndpoint is where the service of the current user listens (LB_API_ENDPOINT moves it). A portable copy of the
// program has an endpoint of its own: it is meant when the `lbd` this client would start belongs to one.
func APIEndpoint() (string, error) {
	if explicit := os.Getenv(endpointVariable); explicit != "" {
		return explicit, nil
	}
	if data := portableData(); data != "" {
		return portableEndpoint(data)
	}
	return userEndpoint()
}

// portableData is the data folder beside the `lbd` this client would start, "" when its copy is not portable.
func portableData() string {
	program, err := lbdPath()
	if err != nil || os.Getenv(dataDirVariable) != "" {
		return ""
	}
	folder := filepath.Join(filepath.Dir(program), portableFolder)
	if info, err := os.Stat(folder); err != nil || !info.IsDir() {
		return ""
	}
	return folder
}

// lbdPath is the `lbd` to start: LB_LBD, else the one on the PATH, else the installed one.
func lbdPath() (string, error) {
	if explicit := os.Getenv(lbdVariable); explicit != "" {
		return explicit, nil
	}
	if found, err := exec.LookPath("lbd"); err == nil {
		return found, nil
	}
	if installed := installedLbd(); installed != "" {
		return installed, nil
	}
	return "", fmt.Errorf("%w: Luzarix Browser is not installed in its default folder (set %s to its lbd)",
		ErrServiceUnavailable, lbdVariable)
}

// connectWithin dials, retrying every 100 ms until the context ends.
func connectWithin(ctx context.Context, address string) (net.Conn, error) {
	for {
		conn, err := dial(ctx, address)
		if err == nil {
			return conn, nil
		}
		select {
		case <-ctx.Done():
			return nil, err
		case <-time.After(100 * time.Millisecond):
		}
	}
}

// dialService connects to the service, starting `lbd` once when none answers and options allow it.
func dialService(ctx context.Context, address string, start bool) (net.Conn, error) {
	quick, cancel := context.WithTimeout(ctx, 250*time.Millisecond)
	conn, err := connectWithin(quick, address)
	cancel()
	if err == nil {
		return conn, nil
	}
	if !start {
		return nil, fmt.Errorf("%w: nothing listens at %s", ErrServiceUnavailable, address)
	}
	program, err := lbdPath()
	if err != nil {
		return nil, err
	}
	if err := startDetached(program); err != nil {
		return nil, fmt.Errorf("%w: %v", ErrServiceUnavailable, err)
	}
	waiting, stop := context.WithTimeout(ctx, StartTimeout)
	defer stop()
	conn, err = connectWithin(waiting, address)
	if err != nil {
		return nil, fmt.Errorf("%w: the service did not come up at %s", ErrServiceUnavailable, address)
	}
	return conn, nil
}

// Connect opens a session: connects (starting the service when asked), says `session.hello` and returns the client.
func Connect(ctx context.Context, options Options) (*Client, error) {
	address := options.Endpoint
	if address == "" {
		var err error
		if address, err = APIEndpoint(); err != nil {
			return nil, err
		}
	}
	conn, err := dialService(ctx, address, options.StartService)
	if err != nil {
		return nil, err
	}
	client := openClient(conn)
	name := options.Client
	if name == "" {
		name = "luzarix-browser-go/0.1.0"
	}
	events := options.Events
	if events == nil {
		events = []string{} // an empty list, never null
	}
	params := map[string]any{"client": name, "versions": []string{APIVersion}, "events": events}
	if options.Token != "" {
		params["token"] = options.Token
	}
	if err := client.Call(ctx, "session.hello", params, &client.Hello); err != nil {
		_ = client.Close()
		return nil, err
	}
	return client, nil
}
