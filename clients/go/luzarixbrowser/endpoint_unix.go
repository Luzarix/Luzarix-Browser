//go:build !windows

package luzarixbrowser

import (
	"context"
	"net"
	"os"
	"path/filepath"
	"time"
)

// userEndpoint is the Unix socket in the data folder: .../Luzarix Browser/lbd.sock.
func userEndpoint() (string, error) {
	return filepath.Join(dataDir(), "lbd.sock"), nil
}

// portableEndpoint is the Unix socket in the data folder of a portable copy.
func portableEndpoint(data string) (string, error) { return filepath.Join(data, "lbd.sock"), nil }

// dial connects once; the error says nothing listens.
func dial(ctx context.Context, address string) (net.Conn, error) {
	dialer := net.Dialer{Timeout: 200 * time.Millisecond}
	return dialer.DialContext(ctx, "unix", address)
}

// dataDir is ~/Library/Application Support/Luzarix Browser unless LB_DATA_DIR moves it.
func dataDir() string {
	if explicit := os.Getenv(dataDirVariable); explicit != "" {
		return explicit
	}
	home, _ := os.UserHomeDir()
	return filepath.Join(home, "Library", "Application Support", productFolder)
}

// installedLbd is empty: there is no installer for this system yet.
func installedLbd() string { return "" }
