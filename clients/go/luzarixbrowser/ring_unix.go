//go:build !windows

package luzarixbrowser

import (
	"context"
	"errors"
)

// FrameRing reads the frames of a page from shared memory; on this system that is not implemented yet.
type FrameRing struct{}

// OpenFrameRing fails: frame rings are read on Windows only.
func OpenFrameRing(string) (*FrameRing, error) {
	return nil, errors.New("luzarixbrowser: frame rings are read on Windows only")
}

// Read is never reached.
func (*FrameRing) Read(context.Context, *Frame) error { return ErrDeliveryEnded }

// Close does nothing.
func (*FrameRing) Close() error { return nil }
