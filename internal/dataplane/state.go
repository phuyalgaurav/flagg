//go:build linux

package dataplane

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"syscall"
)

func withLock(path string, run func() error) error {
	info, err := os.Lstat(path)
	if err != nil || !info.IsDir() || info.Mode().Perm()&0077 != 0 {
		return errors.New("create a private relay state directory before granting permits")
	}
	lock, err := os.OpenFile(filepath.Join(path, "lock"), os.O_CREATE|os.O_RDWR, 0600)
	if err != nil {
		return err
	}
	defer lock.Close()
	if err := syscall.Flock(int(lock.Fd()), syscall.LOCK_EX|syscall.LOCK_NB); err != nil {
		return fmt.Errorf("lock relay state: %w", err)
	}
	return run()
}

// Persist the consumed sequence before asking the kernel to install it. An
// ambiguous failure requires a fresh signed sequence instead of an unsafe retry.
func advanceSequence(path string, permit Permit) error {
	destination := filepath.Join(path, permit.Address.String())
	previous, err := os.ReadFile(destination)
	switch {
	case err == nil:
		sequence, err := strconv.ParseUint(strings.TrimSpace(string(previous)), 10, 64)
		if err != nil || permit.Sequence <= sequence {
			return errors.New("permit sequence is stale or state is unreadable")
		}
	case !errors.Is(err, os.ErrNotExist):
		return err
	}
	file, err := os.CreateTemp(path, ".sequence-*")
	if err != nil {
		return err
	}
	defer os.Remove(file.Name())
	_, writeErr := fmt.Fprintln(file, permit.Sequence)
	if err := errors.Join(writeErr, file.Sync(), file.Close()); err != nil {
		return err
	}
	if err := os.Rename(file.Name(), destination); err != nil {
		return err
	}
	dir, err := os.Open(path)
	if err != nil {
		return err
	}
	defer dir.Close()
	return dir.Sync()
}
