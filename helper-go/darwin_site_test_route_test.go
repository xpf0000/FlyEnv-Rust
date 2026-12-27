//go:build darwin && cgo

package main

import (
	"fmt"
	"net"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"syscall"
	"testing"
)

func authorizedTestRoute(t *testing.T) (*siteDNSManager, string, string, os.FileInfo) {
	t.Helper()
	m := privateSiteDNS(t)
	m.testBackup = filepath.Join(filepath.Dir(m.path), "protected")
	if err := os.Mkdir(m.path, 0755); err != nil {
		t.Fatal(err)
	}
	if err := os.Mkdir(m.testBackup, 0700); err != nil {
		t.Fatal(err)
	}
	live := filepath.Join(m.path, "test")
	if err := os.WriteFile(live, []byte("nameserver 127.0.0.1\n"), 0644); err != nil {
		t.Fatal(err)
	}
	if err := os.Chmod(live, 0644); err != nil {
		t.Fatal(err)
	}
	original, err := os.Stat(live)
	if err != nil {
		t.Fatal(err)
	}
	directory, err := os.Stat(m.path)
	if err != nil {
		t.Fatal(err)
	}
	st := original.Sys().(*syscall.Stat_t)
	token := fmt.Sprintf("%s %d %d %d %d\n", siteDNSOwner, directory.Sys().(*syscall.Stat_t).Ino, st.Ino, st.Birthtimespec.Sec, st.Gid)
	if err = os.WriteFile(filepath.Join(m.testBackup, "consent"), []byte(token), 0600); err != nil {
		t.Fatal(err)
	}
	return m, live, filepath.Join(m.testBackup, "test"), original
}

func assertTestOriginal(t *testing.T, path string, original os.FileInfo) {
	t.Helper()
	now, err := os.Lstat(path)
	if err != nil || !os.SameFile(now, original) || now.Mode() != original.Mode() || !now.ModTime().Equal(original.ModTime()) {
		t.Fatal("original resolver identity changed", err)
	}
	if data, e := os.ReadFile(path); e != nil || string(data) != "nameserver 127.0.0.1\n" {
		t.Fatal("original resolver bytes changed", e)
	}
}

func TestConsentedTestResolver(t *testing.T) {
	m, live, backup, original := authorizedTestRoute(t)
	names := []string{"shop.test", "cdn.test", "blog.example"}
	check := func(list []string, enabled, inspect bool) siteDNSStatus {
		t.Helper()
		status, err := m.apply(siteDNSOwner, list, true, enabled, inspect)
		if err != nil || len(status.Conflicts) > 0 {
			t.Fatal(status, err)
		}
		return status
	}
	if _, err := m.apply(strings.Repeat("b", 64), names, true, true, false); err == nil {
		t.Fatal("another installation claimed this consent")
	}
	if s := check(names, true, true); s.Changed || s.Running || len(s.Installed) > 0 {
		t.Fatal(s)
	}
	if s := check(names, false, false); s.Changed {
		t.Fatal(s)
	}
	assertTestOriginal(t, live, original)
	if _, err := os.Lstat(backup); !os.IsNotExist(err) {
		t.Fatal("unexpected backup on preview")
	}
	for i := 0; i < 2; i++ {
		if s := check(names, true, false); !s.Running || !s.Changed || !slices.Equal(s.Installed, []string{"blog.example", "test"}) {
			t.Fatal(s)
		}
		assertTestOriginal(t, backup, original)
		if s := check(names, true, false); s.Changed {
			t.Fatal(s)
		}
		m.server.stop()
		m.server = nil
		if s := check(names, true, true); s.Running || len(s.Installed) != 2 {
			t.Fatal(s)
		}
		if s := check(names, true, false); !s.Running {
			t.Fatal(s)
		}
		if i == 0 {
			if s := check([]string{"blog.example"}, true, false); !s.Running || !slices.Equal(s.Installed, []string{"blog.example"}) {
				t.Fatal(s)
			}
		}
		if s := check(nil, false, false); s.Running || len(s.Installed) > 0 {
			t.Fatal(s)
		}
		assertTestOriginal(t, live, original)
		if _, err := os.Lstat(backup); !os.IsNotExist(err) {
			t.Fatal("staging file left", err)
		}
	}
}

func TestConsentedRoutePreflightAndRollback(t *testing.T) {
	m, live, backup, original := authorizedTestRoute(t)
	names := []string{"shop.test"}
	expectNoChange := func(list []string) {
		t.Helper()
		if _, err := m.apply(siteDNSOwner, list, true, true, false); err == nil || m.server != nil {
			t.Fatal("unexpected activation")
		}
		assertTestOriginal(t, live, original)
	}
	taken, err := net.Listen("tcp4", fmt.Sprintf("127.0.0.1:%d", m.port))
	if err != nil {
		t.Fatal(err)
	}
	expectNoChange(names)
	taken.Close()
	if err = os.Symlink(live, backup); err != nil {
		t.Fatal(err)
	}
	expectNoChange(names)
	if err = os.Remove(backup); err != nil {
		t.Fatal(err)
	}
	if err = os.Symlink(live, filepath.Join(m.path, "z.example")); err != nil {
		t.Fatal(err)
	}
	expectNoChange([]string{"shop.test", "z.example"})
	d, err := m.openResolver(siteDNSOwner, false)
	if err != nil {
		t.Fatal(err)
	}
	defer d.close()
	if err = d.sync(nil, []string{"test", "z.example"}); err == nil {
		t.Fatal("late conflict did not roll back")
	}
	assertTestOriginal(t, live, original)
	if _, err = os.Lstat(backup); !os.IsNotExist(err) {
		t.Fatal("backup not rolled back")
	}
}

func TestConsentedRouteRejectsTampering(t *testing.T) {
	for _, kind := range []string{"receipt", "permissions", "hardlink", "original", "directory", "replacement", "live edit", "missing backup", "missing consent", "modified backup", "external swap"} {
		t.Run(kind, func(t *testing.T) {
			m, live, backup, _ := authorizedTestRoute(t)
			consent := filepath.Join(m.testBackup, "consent")
			names := []string{"shop.test"}
			must := func(err error) {
				t.Helper()
				if err != nil {
					t.Fatal(err)
				}
			}
			active := false
			switch kind {
			case "receipt":
				must(os.Chmod(consent, 0644))
			case "permissions":
				must(os.Chmod(m.testBackup, 0755))
			case "hardlink":
				must(os.Link(live, filepath.Join(m.testBackup, "link")))
			case "original":
				must(os.WriteFile(live, []byte("nameserver 192.0.2.1\n"), 0644))
			case "directory":
				must(os.Rename(m.path, m.path+"-old"))
				must(os.Mkdir(m.path, 0755))
				must(os.Rename(m.path+"-old/test", live))
			case "replacement":
				must(os.Rename(live, live+"-old"))
				must(os.WriteFile(live, []byte("nameserver 127.0.0.1\n"), 0644))
			default:
				_, err := m.apply(siteDNSOwner, names, true, true, false)
				must(err)
				active = true
				switch kind {
				case "live edit":
					must(os.WriteFile(live, []byte("external\n"), 0644))
				case "modified backup":
					must(os.WriteFile(backup, []byte("external\n"), 0644))
				case "missing backup":
					must(os.Remove(backup))
				case "missing consent":
					must(os.Remove(consent))
				case "external swap":
					must(os.Rename(live, filepath.Join(m.testBackup, "held")))
					must(os.Symlink(backup, live))
				}
			}
			before, err := os.Lstat(live)
			must(err)
			if _, err = m.apply(siteDNSOwner, names, true, !active, false); err == nil {
				t.Fatal("accepted modified state")
			}
			now, err := os.Lstat(live)
			must(err)
			if !os.SameFile(before, now) || active != (m.server != nil) {
				t.Fatal("live entry or listener changed")
			}
		})
	}
}

func TestConsentedRouteLostManagedFile(t *testing.T) {
	m, live, backup, original := authorizedTestRoute(t)
	if _, err := m.apply(siteDNSOwner, []string{"a.test"}, true, true, false); err != nil {
		t.Fatal(err)
	}
	if err := os.Remove(live); err != nil {
		t.Fatal(err)
	}
	if s, err := m.apply(siteDNSOwner, nil, true, false, true); err != nil || s.Changed {
		t.Fatal(s, err)
	}
	assertTestOriginal(t, backup, original)
	if s, err := m.apply(siteDNSOwner, nil, true, false, false); err != nil || s.Running || !s.Changed {
		t.Fatal(s, err)
	}
	assertTestOriginal(t, live, original)
}

func TestConsentedRouteInterleavedChanges(t *testing.T) {
	m, live, backup, original := authorizedTestRoute(t)
	d, err := m.openResolver(siteDNSOwner, false)
	if err != nil {
		t.Fatal(err)
	}
	defer d.close()
	if _, _, err = d.scan([]string{"test"}); err != nil {
		t.Fatal(err)
	}
	// Simulate a crash after staging and an outside write after preflight.
	if err = d.test.vault.create("test"); err != nil {
		t.Fatal(err)
	}
	if err = os.Rename(live, live+".held"); err != nil {
		t.Fatal(err)
	}
	if err = os.WriteFile(live, []byte("third-party"), 0644); err != nil {
		t.Fatal(err)
	}
	if err = d.create("test"); err == nil {
		t.Fatal("replaced intervening resolver")
	}
	if b, e := os.ReadFile(live); e != nil || string(b) != "third-party" {
		t.Fatal("lost concurrent write")
	}
	if err = os.Rename(live+".held", live); err != nil {
		t.Fatal(err)
	}
	if err = d.create("test"); err != nil {
		t.Fatal(err)
	}
	assertTestOriginal(t, backup, original)
	if err = os.Remove(live); err != nil {
		t.Fatal(err)
	}
	if _, _, err = d.scan(nil); err != nil || !d.recoverTest {
		t.Fatal(err)
	}
	if err = os.WriteFile(live, []byte("replacement"), 0644); err != nil {
		t.Fatal(err)
	}
	if err = d.sync(nil, nil); err == nil {
		t.Fatal("recovered over outside file")
	}
	if b, e := os.ReadFile(live); e != nil || string(b) != "replacement" {
		t.Fatal("lost replacement")
	}
	assertTestOriginal(t, backup, original)
}

func TestConsentedRouteBackupIsolation(t *testing.T) {
	m, live, backup, original := authorizedTestRoute(t)
	if _, err := m.apply(siteDNSOwner, []string{"a.test"}, true, true, false); err != nil {
		t.Fatal(err)
	}
	if err := os.Remove(live); err != nil {
		t.Fatal(err)
	}
	if _, err := m.apply(strings.Repeat("b", 64), []string{"b.test"}, true, true, false); err == nil {
		t.Fatal("alternate root claimed missing public entry")
	}
	if err := os.Rename(m.path, m.path+"-aside"); err != nil {
		t.Fatal(err)
	}
	if _, err := m.apply(siteDNSOwner, nil, false, false, false); err == nil {
		t.Fatal("reported successful cleanup with resolver directory missing")
	}
	assertTestOriginal(t, backup, original)
}

func TestUnrelatedDomainsDoNotClaimIdleTest(t *testing.T) {
	m, live, _, _ := authorizedTestRoute(t)
	if err := os.WriteFile(live, []byte("changed"), 0644); err != nil {
		t.Fatal(err)
	}
	for _, on := range []bool{true, false} {
		if _, err := m.apply(siteDNSOwner, []string{"other.example"}, true, on, false); err != nil {
			t.Fatal(err)
		}
	}
	if _, err := m.apply(siteDNSOwner, []string{"shop.test"}, true, true, false); err == nil {
		t.Fatal("accepted changed resolver")
	}
	if b, e := os.ReadFile(live); e != nil || string(b) != "changed" {
		t.Fatal("lost external file")
	}
}

func TestLostManagedTestCaseConflict(t *testing.T) {
	m, live, backup, original := authorizedTestRoute(t)
	if _, err := m.apply(siteDNSOwner, []string{"shop.test"}, true, true, false); err != nil {
		t.Fatal(err)
	}
	if err := os.Remove(live); err != nil {
		t.Fatal(err)
	}
	other := filepath.Join(m.path, "Test")
	if err := os.WriteFile(other, []byte("external"), 0644); err != nil {
		t.Fatal(err)
	}
	if _, err := m.apply(siteDNSOwner, nil, true, false, false); err == nil {
		t.Fatal("case variant ignored on recovery")
	}
	if b, e := os.ReadFile(other); e != nil || string(b) != "external" {
		t.Fatal("lost external variant")
	}
	assertTestOriginal(t, backup, original)
}
