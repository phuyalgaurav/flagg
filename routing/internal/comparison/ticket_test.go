package comparison

import (
	"encoding/binary"
	"net/netip"
	"testing"
	"time"
)

func TestTicketPreservesEarliestMillisecond(t *testing.T) {
	earliest := time.Unix(0, 900_000)
	expires := time.Unix(15, 100_000)
	target := netip.MustParseAddrPort("192.0.2.1:4000")
	ticket := Ticket(Key{1}, target, netip.Addr{}, earliest, expires, []byte("probe"))
	wireExpires := int64(binary.BigEndian.Uint64(ticket[16:24]))
	wireWindow := int64(binary.BigEndian.Uint32(ticket[28:32]))
	if got := wireExpires - wireWindow; got != earliest.UnixMilli() {
		t.Fatalf("ticket starts at %d ms; want %d ms", got, earliest.UnixMilli())
	}
}
