package luzarixbrowser

import (
	"fmt"
	"os"
	"sync/atomic"
	"time"

	"golang.org/x/sys/windows"
)

// consumer is a reader's entry in a ring and its event (docs/reference/frames.md, "Reader").
type consumer struct {
	offset int
	entry  uint64
	event  windows.Handle
}

// register takes a free entry, or one of a process that has ended; nil when all are in use (the reader polls then).
func register(view *ringView, ring string) (*consumer, error) {
	entry := uint64(os.Getpid())
	for index := range maxConsumers {
		offset := atConsumers + index*8
		seen := view.u64(offset)
		if seen != 0 && processAlive(uint32(seen)) {
			continue
		}
		name, err := windows.UTF16PtrFromString(fmt.Sprintf("%s-c%d", ring, index))
		if err != nil {
			return nil, err
		}
		event, err := windows.CreateEvent(nil, 0, 0, name) // auto-reset; an existing one is opened
		if event == 0 {
			return nil, err
		}
		if atomic.CompareAndSwapUint64(view.word(offset), seen, entry) {
			return &consumer{offset: offset, entry: entry, event: event}, nil
		}
		_ = windows.CloseHandle(event)
	}
	return nil, nil
}

func processAlive(pid uint32) bool {
	process, err := windows.OpenProcess(windows.SYNCHRONIZE|windows.PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
	if err != nil {
		return err != windows.ERROR_INVALID_PARAMETER // access denied: it exists
	}
	defer windows.CloseHandle(process)
	state, _ := windows.WaitForSingleObject(process, 0)
	return state == uint32(windows.WAIT_TIMEOUT)
}

func (c *consumer) wait(limit time.Duration) {
	_, _ = windows.WaitForSingleObject(c.event, uint32(limit.Milliseconds()))
}

// release gives the entry back (only while it is still this one's).
func (c *consumer) release(view *ringView) {
	atomic.CompareAndSwapUint64(view.word(c.offset), c.entry, 0)
	_ = windows.CloseHandle(c.event)
}
