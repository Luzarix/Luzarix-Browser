//go:build windows

package luzarixbrowser

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
	"net"
	"os"
	"strings"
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

// portableEndpoint is the named pipe of a portable copy: the user's with the start of a hash of its data folder's real
// path.
func portableEndpoint(data string) (string, error) {
	user, err := userEndpoint()
	if err != nil {
		return "", err
	}
	path, err := realPath(data)
	if err != nil {
		return "", err
	}
	hash := sha256.Sum256([]byte(path))
	return user + "-" + hex.EncodeToString(hash[:8]), nil
}

// realPath is the path of a folder as Windows stores it, without the prefix `\\?\`.
func realPath(folder string) (string, error) {
	name, err := windows.UTF16PtrFromString(folder)
	if err != nil {
		return "", err
	}
	share := uint32(windows.FILE_SHARE_READ | windows.FILE_SHARE_WRITE | windows.FILE_SHARE_DELETE)
	handle, err := windows.CreateFile(name, 0, share, nil, windows.OPEN_EXISTING, windows.FILE_FLAG_BACKUP_SEMANTICS, 0)
	if err != nil {
		return "", err
	}
	defer windows.CloseHandle(handle)
	buffer := make([]uint16, windows.MAX_LONG_PATH)
	size, err := windows.GetFinalPathNameByHandle(handle, &buffer[0], uint32(len(buffer)), 0)
	if err != nil {
		return "", err
	}
	path := windows.UTF16ToString(buffer[:size])
	if share, found := strings.CutPrefix(path, `\\?\UNC\`); found {
		return `\\` + share, nil
	}
	return strings.TrimPrefix(path, `\\?\`), nil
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

// installedLbd is the `lbd` in the installer's default folder, "" when the program is not installed there.
func installedLbd() string {
	program := os.Getenv("LOCALAPPDATA") + `\Programs\` + productFolder + `\lbd.exe`
	if info, err := os.Stat(program); err != nil || info.IsDir() {
		return ""
	}
	return program
}
