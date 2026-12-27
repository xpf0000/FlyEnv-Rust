//go:build darwin

package main

import (
	"crypto/sha256"
	"fmt"
	"net"
	"slices"
	"strings"
	"sync"
)

type siteDNSStatus struct {
	Domains   []string `json:"domains"`
	Installed []string `json:"installed"`
	Conflicts []string `json:"conflicts"`
	Running   bool     `json:"running"`
	Changed   bool     `json:"changed"`
	Port      int      `json:"port"`
}

type siteDNSManager struct {
	sync.Mutex
	path       string
	testBackup string
	uid        uint32
	port       int
	server     *siteDNSListener
}

var macSiteDNS = siteDNSManager{path: "/private/etc/resolver", testBackup: "/private/var/db/com.flyenv.helper.site-test", port: 1053}

// Only the authenticated helper's installed policy determines ownership. No
// filesystem location, listener address, port or marker comes from the RPC.
func applySiteDNS(names []string, ipv6 bool, enabled bool, inspect bool) (siteDNSStatus, error) {
	p := installedDarwinPolicy
	if p.UID <= 0 || p.DataRoot == "" {
		return siteDNSStatus{}, fmt.Errorf("macOS site DNS policy unavailable")
	}
	owner := fmt.Sprintf("%x", sha256.Sum256([]byte(fmt.Sprintf("%d\x00%s", p.UID, p.DataRoot))))
	return macSiteDNS.apply(owner, names, ipv6, enabled, inspect)
}

func validSiteSuffix(s string) bool {
	if len(s) == 0 || len(s) > 253 || net.ParseIP(s) != nil || s == "localhost" || strings.HasSuffix(s, ".localhost") {
		return false
	}
	for _, label := range strings.Split(s, ".") {
		if len(label) == 0 || len(label) > 63 || label[0] == '-' || label[len(label)-1] == '-' {
			return false
		}
		for _, c := range label {
			if !(c >= 'a' && c <= 'z' || c >= '0' && c <= '9' || c == '-') {
				return false
			}
		}
	}
	return true
}

type siteDNSZone struct {
	names map[string]bool
	ipv6  bool
}

func newSiteDNSZone(names []string, ipv6 bool) (*siteDNSZone, []string, error) {
	z := &siteDNSZone{names: make(map[string]bool), ipv6: ipv6}
	unique := make(map[string]bool)
	domains := []string{}
	for _, raw := range names {
		name := strings.TrimSuffix(strings.ToLower(raw), ".")
		suffix := strings.TrimPrefix(name, "*.")
		if net.ParseIP(suffix) != nil || suffix == "localhost" || strings.HasSuffix(suffix, ".localhost") {
			continue
		}
		if !validSiteSuffix(suffix) {
			return nil, nil, fmt.Errorf("invalid site DNS name")
		}
		z.names[name] = true
		if strings.HasSuffix(suffix, ".test") {
			suffix = "test"
		}
		if !unique[suffix] {
			unique[suffix] = true
			domains = append(domains, suffix)
		}
	}
	slices.Sort(domains)
	return z, domains, nil
}

// All calls serialize through the helper. Bind both sockets before installing
// any routes. Live edits only exchange an immutable answer set. Explicit
// disable retires owned routes before draining the listener.
func (m *siteDNSManager) apply(owner string, names []string, ipv6, enabled, inspect bool) (siteDNSStatus, error) {
	m.Lock()
	defer m.Unlock()
	status := siteDNSStatus{Port: m.port, Running: m.server != nil, Installed: []string{}, Conflicts: []string{}}
	zone, domains, err := newSiteDNSZone(names, ipv6)
	if err != nil {
		return status, err
	}
	status.Domains = domains
	target := domains
	if !enabled && !inspect {
		target = []string{}
	}
	dir, err := m.openResolver(owner, !inspect && len(target) > 0)
	if err != nil {
		return status, err
	}
	if dir != nil {
		defer dir.close()
		status.Installed, status.Conflicts, err = dir.scan(target)
		if err != nil {
			return status, err
		}
	}
	if inspect {
		return status, nil
	}
	if len(status.Conflicts) > 0 {
		return status, fmt.Errorf("resolver entries already in use or modified: %s", strings.Join(status.Conflicts, ", "))
	}
	if len(target) > 0 && m.server == nil {
		m.server, err = startSiteDNS(m.port, zone)
		if err != nil {
			return status, err
		}
		status.Changed = true
		status.Running = true
	}
	if dir != nil && (!slices.Equal(status.Installed, target) || dir.recoverTest) {
		if err = dir.sync(status.Installed, target); err != nil {
			// Preserve previously active answers. An unsuccessful first
			// launch does not leave a listener behind.
			if status.Changed {
				m.server.stop()
				m.server = nil
				status.Running = false
			}
			return status, err
		}
		status.Installed = target
		status.Changed = true
	}
	if m.server != nil {
		if len(target) == 0 {
			m.server.stop()
			m.server = nil
			status.Changed = true
			status.Running = false
		} else if m.server.update(zone) {
			status.Changed = true
		}
	}
	return status, nil
}
