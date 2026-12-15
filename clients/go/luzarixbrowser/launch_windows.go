//go:build windows

package luzarixbrowser

import (
	"errors"
	"os/exec"
	"syscall"

	"golang.org/x/sys/windows"
)

// startDetached runs `lbd` with no console and no ties to this process; it outlives the client.
func startDetached(program string) error {
	command := exec.Command(program)
	flags := uint32(windows.DETACHED_PROCESS | windows.CREATE_NEW_PROCESS_GROUP)
	// Leave the caller's job when its rules allow it; start inside it when they do not.
	command.SysProcAttr = &syscall.SysProcAttr{CreationFlags: flags | windows.CREATE_BREAKAWAY_FROM_JOB,
		HideWindow: true}
	err := command.Start()
	if errors.Is(err, windows.ERROR_ACCESS_DENIED) {
		command = exec.Command(program)
		command.SysProcAttr = &syscall.SysProcAttr{CreationFlags: flags, HideWindow: true}
		err = command.Start()
	}
	if err != nil {
		return err
	}
	return command.Process.Release()
}
