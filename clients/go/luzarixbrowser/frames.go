package luzarixbrowser

import (
	"errors"
	"time"
)

// Offsets of the frame ring `lfr/1` with the browser's metadata (docs/reference/frames.md, "Header").
const (
	ringHeaderSize = 4096
	ringMagic      = 0x3152464C // "LFR1"
	ringMajor      = 1
	ringOpen       = 1
	atVersion      = 4
	atSlotCount    = 12
	atSlotSize     = 16
	atState        = 36
	atPublished    = 40
	atLatest       = 48
	atConsumers    = 64
	maxConsumers   = 8
	atSlots        = 128
	slotEntrySize  = 64
	atMeta         = 512
	metaEntrySize  = 256
	maxDamage      = 8
)

const (
	// pollInterval is how often a ring without a free consumer entry is asked for a new frame.
	pollInterval = time.Millisecond
	// wakeInterval is the longest sleep on the writer's signal before the ring and the context are looked at again.
	wakeInterval = 50 * time.Millisecond
	// followWait is how long the ring that follows a closed one is waited for: a moment when the size changed.
	followWait = time.Second
)

var (
	// ErrNotARing is returned when the shared memory holds no frame ring this library reads.
	ErrNotARing = errors.New("luzarixbrowser: not a frame ring this library reads")
	// ErrDeliveryEnded is returned when the ring was closed and none of the same name followed.
	ErrDeliveryEnded = errors.New("luzarixbrowser: the frame delivery ended")
)

// Rect is a rectangle in frame pixels.
type Rect struct{ X, Y, Width, Height uint32 }

// Frame is one picture of a page's window: 4 bytes a pixel (blue, green, red, unused), rows Stride bytes apart.
type Frame struct {
	Number uint64
	// TimeMicros is when it was taken, on the host's monotonic clock (Windows: QueryPerformanceCounter).
	TimeMicros            uint64
	Width, Height, Stride int
	// Pixels holds Stride * Height bytes; Read reuses its storage.
	Pixels []byte
	// DPR is the device pixel ratio.
	DPR float64
	// Content is the page's viewport inside the frame.
	Content Rect
	// Damage is what changed since the frame before; empty means all of it.
	Damage []Rect
}
