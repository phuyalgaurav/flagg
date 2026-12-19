//go:build windows && amd64

package wingame

import (
	"encoding/binary"
	"net/netip"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"time"
	"unsafe"

	"golang.org/x/sys/windows"
)

var udpTable = windows.NewLazySystemDLL("iphlpapi.dll").NewProc("GetExtendedUdpTable")

func udpOwners() []SocketOwner {
	const ownerPID = 1 // UDP_TABLE_OWNER_PID
	var size uint32
	code, _, _ := udpTable.Call(0, uintptr(unsafe.Pointer(&size)), 0, windows.AF_INET, ownerPID, 0)
	if code != uintptr(windows.ERROR_INSUFFICIENT_BUFFER) || size < 4 || size > 1<<20 {
		return nil
	}
	buffer := make([]byte, size)
	code, _, _ = udpTable.Call(uintptr(unsafe.Pointer(&buffer[0])), uintptr(unsafe.Pointer(&size)), 0, windows.AF_INET, ownerPID, 0)
	if code != 0 || size < 4 || int(size) > len(buffer) {
		return nil
	}
	count := binary.LittleEndian.Uint32(buffer)
	if count > (size-4)/12 {
		return nil
	}
	owners := make([]SocketOwner, 0, count)
	for index := uint32(0); index < count; index++ {
		row := buffer[4+index*12 : 4+(index+1)*12]
		owners = append(owners, SocketOwner{
			Address: netip.AddrFrom4([4]byte(row[:4])),
			Port:    binary.BigEndian.Uint16(row[4:6]),
			PID:     binary.LittleEndian.Uint32(row[8:]),
		})
	}
	return owners
}

type Ownership struct {
	mu       sync.Mutex
	owners   []SocketOwner
	sampled  time.Time
	image    string
	ownerSID string
}

func NewOwnership(executable, ownerSID string) *Ownership {
	return &Ownership{image: executable, ownerSID: ownerSID}
}

func (o *Ownership) PID(local netip.AddrPort, refresh bool) uint32 {
	o.mu.Lock()
	defer o.mu.Unlock()
	if refresh || time.Since(o.sampled) >= 150*time.Millisecond {
		o.owners = udpOwners()
		o.sampled = time.Now()
	}
	return Identify(o.owners, local)
}

func (o *Ownership) Matches(pid uint32) bool {
	if pid == 0 {
		return false
	}
	process, err := windows.OpenProcess(windows.PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
	if err != nil {
		return false
	}
	defer windows.CloseHandle(process)
	var token windows.Token
	if err := windows.OpenProcessToken(process, windows.TOKEN_QUERY, &token); err != nil {
		return false
	}
	defer token.Close()
	user, err := token.GetTokenUser()
	if err != nil || user.User.Sid.String() != o.ownerSID {
		return false
	}
	name := make([]uint16, 32768)
	size := uint32(len(name))
	if err := windows.QueryFullProcessImageName(process, 0, &name[0], &size); err != nil {
		return false
	}
	file := windows.UTF16ToString(name[:size])
	physical, err := filepath.EvalSymlinks(file)
	if err != nil || !strings.EqualFold(physical, o.image) {
		return false
	}
	info, err := os.Stat(physical)
	return err == nil && info.Mode().IsRegular()
}
