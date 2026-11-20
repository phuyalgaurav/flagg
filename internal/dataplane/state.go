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

func lastSequence(path string, permit Permit) (uint64, error) {
	previous, err := os.ReadFile(filepath.Join(path, permit.Address.String()))
	if errors.Is(err, os.ErrNotExist) {
		return 0, nil
	}
	if err != nil {
		return 0, err
	}
	return strconv.ParseUint(strings.TrimSpace(string(previous)), 10, 64)
}

// Persist the consumed sequence before asking the kernel to install it.
func advanceSequence(path string, permit Permit) error {
	sequence, err := lastSequence(path, permit)
	if err != nil || permit.Sequence <= sequence {
		return errors.New("permit sequence is stale or state is unreadable")
	}
	return saveState(filepath.Join(path, permit.Address.String()), fmt.Sprintln(permit.Sequence))
}

func saveState(destination, value string) error {
	path := filepath.Dir(destination)
	file, err := os.CreateTemp(path, ".relay-state-*")
	if err != nil {
		return err
	}
	defer os.Remove(file.Name())
	_, writeErr := file.WriteString(value)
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
