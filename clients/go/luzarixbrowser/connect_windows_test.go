package luzarixbrowser

import (
	"errors"
	"os"
	"path/filepath"
	"testing"
)

func TestTheInstalledServiceIsFoundWhenNothingNamesOne(t *testing.T) {
	folder := t.TempDir()
	t.Setenv(lbdVariable, "")
	t.Setenv("PATH", folder)
	t.Setenv("LOCALAPPDATA", folder)
	if _, err := lbdPath(); !errors.Is(err, ErrServiceUnavailable) {
		t.Fatalf("no program anywhere, but the answer was %v", err)
	}
	program := filepath.Join(folder, "Programs", productFolder, "lbd.exe")
	if err := os.MkdirAll(filepath.Dir(program), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(program, nil, 0o755); err != nil {
		t.Fatal(err)
	}
	if found, err := lbdPath(); err != nil || found != program {
		t.Fatalf("found %q, %v", found, err)
	}
}
