//go:build darwin && cgo

package main

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"io"
	"net"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
	"time"
)

var siteDNSOwner = strings.Repeat("a", 64)

func privateSiteDNS(t *testing.T) *siteDNSManager {
	t.Helper()
	listener, err := net.Listen("tcp4", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	port := listener.Addr().(*net.TCPAddr).Port
	listener.Close()
	m := &siteDNSManager{path: filepath.Join(canonicalTempDir(t), "resolver"), uid: uint32(os.Geteuid()), port: port}
	t.Cleanup(func() {
		if m.server != nil {
			m.server.stop()
		}
	})
	return m
}

func siteQuery(name string, kind byte) []byte {
	packet := []byte{0x12, 0x34, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0}
	for _, s := range strings.Split(name, ".") {
		packet = append(packet, byte(len(s)))
		packet = append(packet, s...)
	}
	return append(packet, 0, 0, kind, 0, 1)
}

func siteExchange(t *testing.T, c net.Conn, name string, kind, rcode byte, answer []byte) {
	t.Helper()
	query := siteQuery(name, kind)
	stream := c.RemoteAddr().Network() == "tcp"
	data := query
	if stream {
		data = append(binary.BigEndian.AppendUint16(nil, uint16(len(query))), query...)
	}
	if err := c.SetDeadline(time.Now().Add(time.Second)); err != nil {
		t.Fatal(err)
	}
	if _, err := c.Write(data); err != nil {
		t.Fatal(err)
	}
	buf := make([]byte, 512)
	if stream {
		if _, err := io.ReadFull(c, buf[:2]); err != nil {
			t.Fatal(err)
		}
		buf = buf[:binary.BigEndian.Uint16(buf)]
		if _, err := io.ReadFull(c, buf); err != nil {
			t.Fatal(err)
		}
	} else {
		n, err := c.Read(buf)
		if err != nil {
			t.Fatal(err)
		}
		buf = buf[:n]
	}
	count := byte(0)
	if answer != nil {
		count = 1
	}
	if len(buf) < len(query) || !bytes.Equal(buf[:12], []byte{0x12, 0x34, 0x85, rcode, 0, 1, 0, count, 0, 0, 0, 0}) ||
		!bytes.Equal(buf[12:len(query)], query[12:]) {
		t.Fatalf("bad reply for %s: %x", name, buf)
	}
	expected := []byte{}
	if answer != nil {
		expected = append([]byte{0xc0, 12, 0, kind, 0, 1, 0, 0, 0, 0, 0, byte(len(answer))}, answer...)
	}
	if !bytes.Equal(buf[len(query):], expected) {
		t.Fatalf("unexpected records: %x", buf)
	}
}

func TestSiteDNSLiveLoopback(t *testing.T) {
	m := privateSiteDNS(t)
	names := []string{"shop.test", "*.a.test", "SHOP.test.", "localhost", "127.0.0.1", "::1", "a.localhost", "app.example"}
	domains := []string{"app.example", "test"}
	inspect, err := m.apply(siteDNSOwner, names, true, true, true)
	if err != nil || inspect.Running || inspect.Changed || !slices.Equal(inspect.Domains, domains) {
		t.Fatal(inspect, err)
	}
	if _, err = os.Lstat(m.path); !os.IsNotExist(err) {
		t.Fatal("preview created a directory")
	}
	status, err := m.apply(siteDNSOwner, names, true, true, false)
	if err != nil || !status.Running || !status.Changed || !slices.Equal(status.Installed, domains) {
		t.Fatal(status, err)
	}
	file := filepath.Join(m.path, "test")
	initial, err := os.Stat(file)
	if err != nil {
		t.Fatal(err)
	}
	contents, err := os.ReadFile(file)
	if err != nil || !strings.HasSuffix(string(contents), fmt.Sprintf("nameserver 127.0.0.1\nport %d\n", m.port)) {
		t.Fatal(string(contents), err)
	}
	status, err = m.apply(siteDNSOwner, names, true, true, false)
	if err != nil || status.Changed {
		t.Fatal(status, err)
	}
	addr := fmt.Sprintf("127.0.0.1:%d", status.Port)
	udp, err := net.Dial("udp4", addr)
	if err != nil {
		t.Fatal(err)
	}
	defer udp.Close()
	tcp, err := net.Dial("tcp4", addr)
	if err != nil {
		t.Fatal(err)
	}
	defer tcp.Close()
	if _, err = udp.Write([]byte{1, 2, 3}); err != nil {
		t.Fatal(err)
	}
	siteExchange(t, udp, "SHop.test", 1, 0, []byte{127, 0, 0, 1})
	siteExchange(t, tcp, "sub.a.test", 28, 0, net.IPv6loopback)
	siteExchange(t, tcp, "sub.sub.a.test", 1, 0, []byte{127, 0, 0, 1})
	siteExchange(t, tcp, "a.test", 1, 3, nil)
	siteExchange(t, udp, "other.org", 1, 3, nil)
	siteExchange(t, udp, "shop.test", 65, 0, nil)
	status, err = m.apply(siteDNSOwner, names, false, true, false)
	if err != nil || !status.Changed {
		t.Fatal(status, err)
	}
	siteExchange(t, tcp, "sub.a.test", 28, 0, nil)
	names[0] = "new.test"
	names[2] = "new.test"
	status, err = m.apply(siteDNSOwner, names, false, true, false)
	if err != nil || !status.Changed {
		t.Fatal(status, err)
	}
	siteExchange(t, tcp, "shop.test", 1, 3, nil)
	siteExchange(t, udp, "new.test", 1, 0, []byte{127, 0, 0, 1})
	now, err := os.Stat(file)
	if err != nil || !os.SameFile(now, initial) {
		t.Fatal("same suffix was rewritten")
	}
	if _, err = tcp.Write([]byte{0}); err != nil {
		t.Fatal(err)
	}
	status, err = m.apply(siteDNSOwner, nil, false, false, false)
	if err != nil || status.Running || !status.Changed || len(status.Installed) > 0 {
		t.Fatal(status, err)
	}
	entries, err := os.ReadDir(m.path)
	if err != nil || len(entries) != 0 {
		t.Fatal(entries, err)
	}
	rebound, err := startSiteDNS(m.port, &siteDNSZone{})
	if err != nil {
		t.Fatal(err)
	}
	rebound.stop()
}

func TestSiteDNSPreflightAndOwnership(t *testing.T) {
	m := privateSiteDNS(t)
	if err := os.Mkdir(m.path, 0755); err != nil {
		t.Fatal(err)
	}
	existing := filepath.Join(m.path, "test")
	original := []byte("nameserver 127.0.0.1\n")
	if err := os.WriteFile(existing, original, 0644); err != nil {
		t.Fatal(err)
	}
	if err := os.Symlink(existing, filepath.Join(m.path, "alias.dev")); err != nil {
		t.Fatal(err)
	}
	names := []string{"shop.test", "alias.dev", "third.dev"}
	status, err := m.apply(siteDNSOwner, names, true, true, true)
	if err != nil || !slices.Equal(status.Conflicts, []string{"alias.dev", "test"}) {
		t.Fatal(status, err)
	}
	if _, err = m.apply(siteDNSOwner, names, true, true, false); err == nil || m.server != nil {
		t.Fatal("expected conflict")
	}
	if _, err = os.Stat(filepath.Join(m.path, "third.dev")); !os.IsNotExist(err) {
		t.Fatal("partial preflight write")
	}
	if _, err = m.apply(siteDNSOwner, []string{"fourth.dev"}, true, true, false); err != nil {
		t.Fatal(err)
	}
	m.server.stop()
	m.server = nil
	status, err = m.apply(siteDNSOwner, nil, true, false, true)
	if err != nil || status.Running || !slices.Equal(status.Installed, []string{"fourth.dev"}) {
		t.Fatal(status, err)
	}
	if _, err = m.apply(strings.Repeat("b", 64), []string{"fourth.dev"}, true, true, false); err == nil {
		t.Fatal("claimed another owner")
	}
	if _, err = m.apply(siteDNSOwner, nil, true, false, false); err != nil {
		t.Fatal(err)
	}
	if data, err := os.ReadFile(existing); err != nil || !bytes.Equal(original, data) {
		t.Fatal("foreign test changed")
	}
	if _, err = os.Readlink(filepath.Join(m.path, "alias.dev")); err != nil {
		t.Fatal(err)
	}
}

func TestSiteDNSRefusesTamper(t *testing.T) {
	for _, kind := range []string{"edit", "hardlink", "mode", "directory", "swap"} {
		t.Run(kind, func(t *testing.T) {
			m := privateSiteDNS(t)
			if _, err := m.apply(siteDNSOwner, []string{"app.test"}, true, true, false); err != nil {
				t.Fatal(err)
			}
			file := filepath.Join(m.path, "test")
			var err error
			switch kind {
			case "edit":
				err = os.WriteFile(file, []byte("nameserver 192.0.2.1\n"), 0644)
			case "hardlink":
				err = os.Link(file, m.path+".link")
			case "mode":
				err = os.Chmod(file, 0666)
			case "directory":
				err = os.Chmod(m.path, 0777)
			case "swap":
				err = os.Rename(m.path, m.path+".old")
				if err == nil {
					err = os.Symlink(m.path+".old", m.path)
				}
			}
			if err != nil {
				t.Fatal(err)
			}
			before, err := os.ReadFile(file)
			if err != nil {
				t.Fatal(err)
			}
			if _, err = m.apply(siteDNSOwner, nil, true, false, false); err == nil {
				t.Fatal("accepted unsafe cleanup")
			}
			if data, err := os.ReadFile(file); err != nil || !bytes.Equal(before, data) {
				t.Fatal("file changed")
			}
		})
	}
}

func TestSiteDNSInvalidInputAndPortConflict(t *testing.T) {
	m := privateSiteDNS(t)
	for _, name := range []string{"", ".", "..", "../hosts", "test\nport 53", "bad..test", "--invalid", "*.*.test", strings.Repeat("a", 64) + ".test"} {
		if _, err := m.apply(siteDNSOwner, []string{name}, true, true, false); err == nil {
			t.Fatalf("accepted %q", name)
		}
	}
	tcp, err := net.Listen("tcp4", fmt.Sprintf("127.0.0.1:%d", m.port))
	if err != nil {
		t.Fatal(err)
	}
	defer tcp.Close()
	if _, err = m.apply(siteDNSOwner, []string{"a.test"}, true, true, false); err == nil || m.server != nil {
		t.Fatal("ignored TCP collision")
	}
	udp, err := net.ListenUDP("udp4", &net.UDPAddr{IP: net.IPv4(127, 0, 0, 1), Port: m.port})
	if err != nil {
		t.Fatal(err)
	}
	defer udp.Close()
	tcp.Close()
	if _, err = m.apply(siteDNSOwner, []string{"a.test"}, true, true, false); err == nil || m.server != nil {
		t.Fatal("ignored UDP collision")
	}
	if _, err = os.Stat(filepath.Join(m.path, "test")); !os.IsNotExist(err) {
		t.Fatal("installed a dead route")
	}
}
