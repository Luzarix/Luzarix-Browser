package luzarixbrowser_test

import (
	"encoding/binary"
	"fmt"
	"os"
	"sync/atomic"
	"testing"
	"time"
	"unsafe"

	"golang.org/x/sys/windows"
)

const slots = 3

// ringWriter writes a ring as docs/reference/frames.md lays it out, for what the fake engine never does: damage rectangles, a
// torn frame, a ring that is closed and followed by a larger one.
type ringWriter struct {
	name          string
	width, height int
	slotSize      int
	section       windows.Handle
	address       uintptr
	memory        []byte
	existed       bool
}

func ringName() string {
	return fmt.Sprintf(`Local\luzarix-browser-frames-gotest-%d-%d`, os.Getpid(), time.Now().UnixNano())
}

func makeRing(t *testing.T, name string, width, height int) *ringWriter {
	t.Helper()
	w := &ringWriter{name: name, width: width, height: height, slotSize: (width*4*height + 4095) / 4096 * 4096}
	total := 4096 + slots*w.slotSize
	wide, _ := windows.UTF16PtrFromString(name)
	section, err := windows.CreateFileMapping(windows.InvalidHandle, nil, windows.PAGE_READWRITE, 0, uint32(total), wide)
	if section == 0 {
		t.Fatal(err)
	}
	w.section, w.existed = section, err == windows.ERROR_ALREADY_EXISTS
	w.address, err = windows.MapViewOfFile(section, windows.FILE_MAP_READ|windows.FILE_MAP_WRITE, 0, 0, 0)
	if err != nil {
		t.Fatal(err)
	}
	w.memory = unsafe.Slice(*(**byte)(unsafe.Pointer(&w.address)), total)
	clear(w.memory[:4096])
	w.put32(0, 0x3152464C, 1|1<<16, 4096, slots)
	w.put64(16, uint64(w.slotSize), 4096)
	w.put32(36, 1)
	t.Cleanup(w.close)
	return w
}

func (w *ringWriter) put32(offset int, values ...uint32) {
	for i, value := range values {
		binary.LittleEndian.PutUint32(w.memory[offset+i*4:], value)
	}
}

func (w *ringWriter) put64(offset int, values ...uint64) {
	for i, value := range values {
		binary.LittleEndian.PutUint64(w.memory[offset+i*8:], value)
	}
}

func (w *ringWriter) get(offset int) uint64 {
	return atomic.LoadUint64((*uint64)(unsafe.Pointer(&w.memory[offset])))
}

func (w *ringWriter) publish(value byte, torn bool, damage ...[4]uint32) {
	number := w.get(40) + 1
	slot := int(number % slots)
	at, meta := 128+slot*64, 512+slot*256
	pixels := w.memory[4096+slot*w.slotSize:][:w.width*4*w.height]
	for i := range pixels {
		pixels[i] = value
	}
	sequence := number * 2
	if torn {
		sequence++
	}
	w.put64(at, sequence, number, 1000*number)
	w.put32(at+24, uint32(w.width), uint32(w.height), uint32(w.width*4), 0x34325258)
	w.put64(meta, number)
	w.put32(meta+8, 1500, uint32(len(damage)), 0, 0, uint32(w.width), uint32(w.height))
	for i, rect := range damage {
		w.put32(meta+32+i*16, rect[:]...)
	}
	w.put32(48, uint32(slot))
	atomic.StoreUint64((*uint64)(unsafe.Pointer(&w.memory[40])), number)
	w.wake()
}

func (w *ringWriter) consumers() (entries [8]uint64) {
	for i := range entries {
		entries[i] = w.get(64 + i*8)
	}
	return entries
}

func (w *ringWriter) wake() {
	for index, entry := range w.consumers() {
		if entry == 0 {
			continue
		}
		name, _ := windows.UTF16PtrFromString(fmt.Sprintf("%s-c%d", w.name, index))
		if event, err := windows.OpenEvent(windows.EVENT_MODIFY_STATE, false, name); err == nil {
			_ = windows.SetEvent(event)
			_ = windows.CloseHandle(event)
		}
	}
}

func (w *ringWriter) close() {
	if w.address != 0 {
		w.put32(36, 2)
		w.wake()
		_ = windows.UnmapViewOfFile(w.address)
		_ = windows.CloseHandle(w.section)
		w.address = 0
	}
}
