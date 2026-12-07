//go:build windows && amd64

package wingame

import (
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"unsafe"

	"golang.org/x/sys/windows"
)

const (
	librarySHA      = "c1e060ee19444a259b2162f8af0f3fe8c4428a1c6f694dce20de194ac8d7d9a2"
	driverSHA       = "8da085332782708d8767bcace5327a6ec7283c17cfb85e40b03cd2323a90ddc2"
	flagIPChecksum  = 1 << 21
	flagUDPChecksum = 1 << 23
)

// Matches WINDIVERT_ADDRESS at the Network layer in the pinned x64 ABI.
type packetAddress struct {
	timestamp int64
	flags     uint32
	reserved  uint32
	ifIndex   uint32
	subIndex  uint32
	padding   [56]byte
}

type Driver struct {
	dll                     *windows.DLL
	open, recv, send, close *windows.Proc
	checksums               *windows.Proc
}

func verifyDriverFile(directory, file, digest string) error {
	path := filepath.Join(directory, file)
	info, err := os.Lstat(path)
	if err != nil || !info.Mode().IsRegular() || info.Size() > 256*1024 {
		return fmt.Errorf("%s must be installed from the Flagg driver bundle", file)
	}
	raw, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	checksum := sha256.Sum256(raw)
	if hex.EncodeToString(checksum[:]) != digest {
		return fmt.Errorf("%s does not match the supported signed WinDivert build", file)
	}
	return nil
}

func OpenDriver(directory string) (*Driver, error) {
	if !filepath.IsAbs(directory) || unsafe.Sizeof(packetAddress{}) != 80 {
		return nil, errors.New("unsupported WinDivert installation or ABI")
	}
	if err := verifyDriverFile(directory, "WinDivert.dll", librarySHA); err != nil {
		return nil, err
	}
	if err := verifyDriverFile(directory, "WinDivert64.sys", driverSHA); err != nil {
		return nil, err
	}
	dll, err := windows.LoadDLL(filepath.Join(directory, "WinDivert.dll"))
	if err != nil {
		return nil, err
	}
	driver := &Driver{dll: dll}
	for name, dst := range map[string]**windows.Proc{
		"WinDivertOpen": &driver.open, "WinDivertRecv": &driver.recv, "WinDivertSend": &driver.send,
		"WinDivertClose": &driver.close, "WinDivertHelperCalcChecksums": &driver.checksums,
	} {
		proc, err := dll.FindProc(name)
		if err != nil {
			_ = dll.Release()
			return nil, err
		}
		*dst = proc
	}
	handle, err := driver.openCapture("false")
	if err != nil {
		_ = dll.Release()
		return nil, fmt.Errorf("Windows could not load the signed packet driver: %w", err)
	}
	driver.close.Call(handle)
	return driver, nil
}

func (d *Driver) Close() { _ = d.dll.Release() }

func (d *Driver) openCapture(filter string) (uintptr, error) {
	text, err := windows.BytePtrFromString(filter)
	if err != nil {
		return 0, err
	}
	handle, _, callErr := d.open.Call(uintptr(unsafe.Pointer(text)), 0, 0, 0)
	if handle == uintptr(windows.InvalidHandle) {
		return 0, callErr
	}
	return handle, nil
}

func (d *Driver) receive(handle uintptr, packet []byte) (int, packetAddress, error) {
	var address packetAddress
	var received uint32
	ok, _, err := d.recv.Call(handle, uintptr(unsafe.Pointer(&packet[0])), uintptr(len(packet)),
		uintptr(unsafe.Pointer(&received)), uintptr(unsafe.Pointer(&address)))
	if ok == 0 || int(received) > len(packet) {
		return 0, address, err
	}
	return int(received), address, nil
}

func (d *Driver) sendPacket(handle uintptr, packet []byte, address packetAddress) bool {
	ok, _, _ := d.send.Call(handle, uintptr(unsafe.Pointer(&packet[0])), uintptr(len(packet)),
		0, uintptr(unsafe.Pointer(&address)))
	return ok != 0
}

func (d *Driver) injectReply(handle uintptr, packet []byte, original packetAddress) bool {
	if len(packet) == 0 {
		return false
	}
	inbound := packetAddress{ifIndex: original.ifIndex, subIndex: original.subIndex}
	// If WinDivert calculated both checksums, its helper updates the address's
	// checksum flags. The direction stays inbound for delivery to the game socket.
	ok, _, _ := d.checksums.Call(uintptr(unsafe.Pointer(&packet[0])), uintptr(len(packet)),
		uintptr(unsafe.Pointer(&inbound)), 0)
	return ok != 0 && inbound.flags&(flagIPChecksum|flagUDPChecksum) == flagIPChecksum|flagUDPChecksum &&
		d.sendPacket(handle, packet, inbound)
}
