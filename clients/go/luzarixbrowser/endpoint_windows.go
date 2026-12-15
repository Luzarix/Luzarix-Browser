//go:build windows

package luzarixbrowser

import (
	"context"
	"net"
	"os"
	"time"

	"github.com/Microsoft/go-winio"
	"golang.org/x/sys/windows"
)

// userEndpoint is the named pipe of the current user: \\.\pipe\luzarix-browser-<SID>.
func userEndpoint() (string, error) {
	user, err := windows.GetCurrentProcessToken().GetTokenUser()
	if err != nil {
		return "", err
	}
	return `\\.\pipe\luzarix-browser-` + user.User.Sid.String(), nil
}

// dial connects once; the error says nothing listens.
func dial(ctx context.Context, address string) (net.Conn, error) {
	timeout := 200 * time.Millisecond
	if deadline, ok := ctx.Deadline(); ok {
		if left := time.Until(deadline); left < timeout {
			timeout = left
		}
	}
	return winio.DialPipe(address, &timeout)
}

// dataDir is %LOCALAPPDATA%\Luzarix Browser unless LB_DATA_DIR moves it.
func dataDir() string {
	if explicit := os.Getenv(dataDirVariable); explicit != "" {
		return explicit
	}
	return os.Getenv("LOCALAPPDATA") + `\` + productFolder
}
