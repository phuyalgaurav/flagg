//go:build windows && amd64

package main

import (
	"crypto/ecdh"
	"crypto/rand"
	"errors"
	"os"
	"path/filepath"
	"unsafe"

	"golang.org/x/sys/windows"
)

func crypt(raw []byte, protect bool) ([]byte, error) {
	if len(raw) == 0 || len(raw) > 2048 {
		return nil, errors.New("invalid protected WireGuard key")
	}
	input := windows.DataBlob{Size: uint32(len(raw)), Data: &raw[0]}
	var output windows.DataBlob
	var err error
	if protect {
		err = windows.CryptProtectData(&input, nil, nil, 0, nil, windows.CRYPTPROTECT_UI_FORBIDDEN, &output)
	} else {
		err = windows.CryptUnprotectData(&input, nil, nil, 0, nil, windows.CRYPTPROTECT_UI_FORBIDDEN, &output)
	}
	if err != nil {
		return nil, err
	}
	bytes := unsafe.Slice(output.Data, output.Size)
	defer func() {
		clear(bytes)
		_, _ = windows.LocalFree(windows.Handle(unsafe.Pointer(output.Data)))
	}()
	return append([]byte(nil), bytes...), nil
}

func deviceKey(directory string) (*ecdh.PrivateKey, error) {
	file := filepath.Join(directory, "device.dpapi")
	if encrypted, err := os.ReadFile(file); err == nil {
		raw, err := crypt(encrypted, false)
		defer clear(raw)
		if err != nil {
			return nil, err
		}
		return ecdh.X25519().NewPrivateKey(raw)
	} else if !os.IsNotExist(err) {
		return nil, err
	}
	key, err := ecdh.X25519().GenerateKey(rand.Reader)
	if err != nil {
		return nil, err
	}
	raw := key.Bytes()
	encrypted, err := crypt(raw, true)
	clear(raw)
	if err != nil {
		return nil, err
	}
	output, err := os.OpenFile(file, os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0600)
	if err != nil {
		return nil, err
	}
	_, writeErr := output.Write(encrypted)
	if err := errors.Join(writeErr, output.Close()); err != nil {
		_ = os.Remove(file)
		return nil, err
	}
	return key, nil
}
