package luzarixbrowser

import (
	"context"
	"fmt"
	"sync/atomic"
	"time"
	"unsafe"

	"golang.org/x/sys/windows"
)

var openFileMapping = windows.NewLazySystemDLL("kernel32.dll").NewProc("OpenFileMappingW")

// ringView is the mapped shared memory of a ring.
type ringView struct {
	base                unsafe.Pointer
	address             uintptr
	slotCount, slotSize uint64
}

func (v *ringView) u32(offset int) uint32 {
	return atomic.LoadUint32((*uint32)(unsafe.Add(v.base, offset)))
}
func (v *ringView) u64(offset int) uint64   { return atomic.LoadUint64(v.word(offset)) }
func (v *ringView) word(offset int) *uint64 { return (*uint64)(unsafe.Add(v.base, offset)) }

func (v *ringView) bytes(offset, length int) []byte {
	return unsafe.Slice((*byte)(unsafe.Add(v.base, offset)), length)
}

func (v *ringView) rect(offset int) Rect {
	return Rect{v.u32(offset), v.u32(offset + 4), v.u32(offset + 8), v.u32(offset + 12)}
}

func (v *ringView) unmap() { _ = windows.UnmapViewOfFile(v.address) }

// openView maps the ring `name` and checks its header.
func openView(name string) (*ringView, error) {
	wide, err := windows.UTF16PtrFromString(name)
	if err != nil {
		return nil, err
	}
	const access = windows.FILE_MAP_READ | windows.FILE_MAP_WRITE // the consumer entries are written
	section, _, problem := openFileMapping.Call(access, 0, uintptr(unsafe.Pointer(wide)))
	if section == 0 {
		return nil, fmt.Errorf("luzarixbrowser: no frame ring %s: %w", name, problem)
	}
	defer windows.CloseHandle(windows.Handle(section))
	address, err := windows.MapViewOfFile(windows.Handle(section), access, 0, 0, 0)
	if err != nil {
		return nil, err
	}
	// The address is of memory outside the Go heap, so the collector never moves or frees it.
	view := &ringView{base: *(*unsafe.Pointer)(unsafe.Pointer(&address)), address: address}
	var region windows.MemoryBasicInformation
	if err := windows.VirtualQuery(address, &region, unsafe.Sizeof(region)); err != nil {
		view.unmap()
		return nil, err
	}
	size := uint64(region.RegionSize)
	if size < ringHeaderSize || view.u32(0) != ringMagic || view.u32(atVersion)&0xffff != ringMajor {
		view.unmap()
		return nil, ErrNotARing
	}
	view.slotCount, view.slotSize = uint64(view.u32(atSlotCount)), view.u64(atSlotSize)
	if view.slotCount < 2 || view.slotCount > 4 || view.slotSize > (size-ringHeaderSize)/view.slotCount {
		view.unmap()
		return nil, ErrNotARing
	}
	return view, nil
}

// FrameRing reads the newest frame of a ring, by the name `frames.open` returned. A page that changes its size gets a
// new ring of the same name; Read goes on with that one. Use a FrameRing from one goroutine.
type FrameRing struct {
	name     string
	view     *ringView
	consumer *consumer
	seen     uint64
}

// OpenFrameRing opens the ring and takes a consumer entry, so the writer wakes this reader after each frame.
func OpenFrameRing(name string) (*FrameRing, error) {
	view, err := openView(name)
	if err != nil {
		return nil, err
	}
	ring := &FrameRing{name: name}
	if err := ring.take(view); err != nil {
		return nil, err
	}
	return ring, nil
}

func (r *FrameRing) take(view *ringView) error {
	consumer, err := register(view, r.name)
	if err != nil {
		view.unmap()
		return err
	}
	r.view, r.consumer, r.seen = view, consumer, 0
	return nil
}

// Close gives the consumer entry back and unmaps the ring; `frames.close` ends the delivery.
func (r *FrameRing) Close() error {
	if r.view != nil {
		if r.consumer != nil {
			r.consumer.release(r.view)
		}
		r.view.unmap()
		r.view, r.consumer = nil, nil
	}
	return nil
}

// Read waits for a frame not read yet and copies it into frame, until the context ends (its error) or the delivery
// does (ErrDeliveryEnded).
func (r *FrameRing) Read(ctx context.Context, frame *Frame) error {
	for {
		if r.view == nil || r.view.u32(atState) != ringOpen {
			if err := r.follow(ctx); err != nil {
				return err
			}
		}
		if r.newest(frame) {
			r.seen = frame.Number
			return nil
		}
		if err := ctx.Err(); err != nil {
			return err
		}
		if r.consumer != nil {
			r.consumer.wait(wakeInterval)
		} else {
			time.Sleep(pollInterval)
		}
	}
}

// follow opens the ring that follows a closed one. The closed one is let go first: the writer cannot make a larger
// ring of this name while it is held.
func (r *FrameRing) follow(ctx context.Context) error {
	_ = r.Close()
	for limit := time.Now().Add(followWait); ; time.Sleep(pollInterval) {
		if view, err := openView(r.name); err == nil {
			if view.u32(atState) == ringOpen {
				return r.take(view)
			}
			view.unmap()
		}
		if err := ctx.Err(); err != nil {
			return err
		}
		if time.Now().After(limit) {
			return ErrDeliveryEnded
		}
	}
}

// newest copies the latest complete frame; false when there is none that is new, or the writer was filling its slot.
func (r *FrameRing) newest(frame *Frame) bool {
	view := r.view
	if view.u64(atPublished) == 0 {
		return false
	}
	slot := int(uint64(view.u32(atLatest)) % view.slotCount)
	at, meta := atSlots+slot*slotEntrySize, atMeta+slot*metaEntrySize
	before := view.u64(at)
	number := view.u64(at + 8)
	width, height, stride := view.u32(at+24), view.u32(at+28), view.u32(at+32)
	size := uint64(stride) * uint64(height)
	if before%2 == 1 || number == r.seen || size == 0 || size > view.slotSize {
		return false
	}
	frame.Number, frame.TimeMicros = number, view.u64(at+16)
	frame.Width, frame.Height, frame.Stride = int(width), int(height), int(stride)
	frame.Pixels = append(frame.Pixels[:0], view.bytes(ringHeaderSize+slot*int(view.slotSize), int(size))...)
	frame.DPR, frame.Content, frame.Damage = 1, Rect{Width: width, Height: height}, frame.Damage[:0]
	if view.u64(meta) == number { // the browser's metadata of this frame
		frame.DPR, frame.Content = float64(view.u32(meta+8))/1000, view.rect(meta+16)
		for index := range min(int(view.u32(meta+12)), maxDamage) {
			frame.Damage = append(frame.Damage, view.rect(meta+32+index*16))
		}
	}
	// A changed sequence: the writer was filling the slot meanwhile.
	return view.u64(at) == before
}
