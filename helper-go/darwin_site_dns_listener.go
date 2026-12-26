//go:build darwin

package main

import (
	"encoding/binary"
	"io"
	"maps"
	"net"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"time"
)

type siteDNSListener struct {
	udp       *net.UDPConn
	tcp       net.Listener
	zone      atomic.Pointer[siteDNSZone]
	ioWorkers sync.WaitGroup
	clients   sync.WaitGroup
	mu        sync.Mutex
	streams   map[net.Conn]bool
}

func startSiteDNS(port int, zone *siteDNSZone) (*siteDNSListener, error) {
	udp, err := net.ListenUDP("udp4", &net.UDPAddr{IP: net.IPv4(127, 0, 0, 1), Port: port})
	if err != nil {
		return nil, err
	}
	tcp, err := net.Listen("tcp4", net.JoinHostPort("127.0.0.1", strconv.Itoa(udp.LocalAddr().(*net.UDPAddr).Port)))
	if err != nil {
		udp.Close()
		return nil, err
	}
	l := &siteDNSListener{udp: udp, tcp: tcp, streams: make(map[net.Conn]bool)}
	l.zone.Store(zone)
	l.ioWorkers.Add(2)
	go l.serveUDP()
	go l.serveTCP()
	return l, nil
}

func (l *siteDNSListener) update(zone *siteDNSZone) bool {
	old := l.zone.Load()
	if old.ipv6 == zone.ipv6 && maps.Equal(old.names, zone.names) {
		return false
	}
	l.zone.Store(zone)
	return true
}

func (l *siteDNSListener) stop() {
	l.udp.Close()
	l.tcp.Close()
	l.ioWorkers.Wait()
	l.mu.Lock()
	for c := range l.streams {
		c.Close()
	}
	l.mu.Unlock()
	l.clients.Wait()
}

func (l *siteDNSListener) serveUDP() {
	defer l.ioWorkers.Done()
	buf := make([]byte, 65535)
	for {
		n, peer, err := l.udp.ReadFromUDP(buf)
		if err != nil {
			return
		}
		if !peer.IP.IsLoopback() {
			continue
		}
		if response := l.zone.Load().answer(buf[:n]); response != nil {
			// A client can disappear before the answer is written.
			if _, err = l.udp.WriteToUDP(response, peer); err != nil {
				continue
			}
		}
	}
}

func (l *siteDNSListener) serveTCP() {
	defer l.ioWorkers.Done()
	for {
		conn, err := l.tcp.Accept()
		if err != nil {
			return
		}
		l.mu.Lock()
		if len(l.streams) >= 32 || !conn.RemoteAddr().(*net.TCPAddr).IP.IsLoopback() {
			l.mu.Unlock()
			conn.Close()
			continue
		}
		l.streams[conn] = true
		l.mu.Unlock()
		l.clients.Add(1)
		go l.exchange(conn)
	}
}

func (l *siteDNSListener) exchange(conn net.Conn) {
	defer l.clients.Done()
	defer func() { l.mu.Lock(); delete(l.streams, conn); l.mu.Unlock(); conn.Close() }()
	var size [2]byte
	for {
		if conn.SetDeadline(time.Now().Add(5*time.Second)) != nil {
			return
		}
		if _, err := io.ReadFull(conn, size[:]); err != nil {
			return
		}
		query := make([]byte, binary.BigEndian.Uint16(size[:]))
		if _, err := io.ReadFull(conn, query); err != nil {
			return
		}
		response := l.zone.Load().answer(query)
		if response == nil {
			return
		}
		binary.BigEndian.PutUint16(size[:], uint16(len(response)))
		if _, err := conn.Write(size[:]); err != nil {
			return
		}
		if _, err := conn.Write(response); err != nil {
			return
		}
	}
}

func (z *siteDNSZone) contains(name string) bool {
	if z.names[name] {
		return true
	}
	for {
		_, suffix, ok := strings.Cut(name, ".")
		if !ok {
			return false
		}
		if z.names["*."+suffix] {
			return true
		}
		name = suffix
	}
}

// Only one ordinary IN question is accepted. No external resolution,
// recursive decoding or forwarding. The first name has no prior label to
// compress against. Strip optional request records from the response.
func (z *siteDNSZone) answer(q []byte) []byte {
	if len(q) < 17 || q[2]&0xfa != 0 || binary.BigEndian.Uint16(q[4:]) != 1 {
		return nil
	}
	offset := 12
	var labels []string
	for {
		if offset >= len(q) || offset-12 >= 255 {
			return nil
		}
		size := int(q[offset])
		offset++
		if size == 0 {
			break
		}
		if size > 63 || offset+size > len(q) {
			return nil
		}
		label := string(q[offset : offset+size])
		if strings.ContainsAny(label, ".\x00") {
			return nil
		}
		labels = append(labels, label)
		offset += size
	}
	if len(labels) == 0 || offset+4 > len(q) || binary.BigEndian.Uint16(q[offset+2:]) != 1 {
		return nil
	}
	kind := binary.BigEndian.Uint16(q[offset:])
	name := strings.ToLower(strings.Join(labels, "."))
	out := append([]byte(nil), q[:offset+4]...)
	out[2] = 0x84 | (q[2] & 1) // response, authoritative, echo recursion desired
	out[3] = 0
	clear(out[6:12])
	if !z.contains(name) {
		out[3] = 3
		return out
	}
	var ip []byte
	switch {
	case kind == 1:
		ip = []byte{127, 0, 0, 1}
	case kind == 28 && z.ipv6:
		ip = net.IPv6loopback
	default:
		return out // NOERROR, no data for this type
	}
	out[7] = 1
	// Name pointer, type, class IN, TTL zero (site changes are immediate).
	out = append(out, 0xc0, 0x0c, 0, byte(kind), 0, 1, 0, 0, 0, 0, 0, byte(len(ip)))
	return append(out, ip...)
}
