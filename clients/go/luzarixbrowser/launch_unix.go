//go:build !windows

package luzarixbrowser

import (
	"os/exec"
	"syscall"
)

// startDetached runs `lbd` in a session of its own; it outlives the client.
func startDetached(program string) error {
	command := exec.Command(program)
	command.SysProcAttr = &syscall.SysProcAttr{Setsid: true}
	if err := command.Start(); err != nil {
		return err
	}
	return command.Process.Release()
}
