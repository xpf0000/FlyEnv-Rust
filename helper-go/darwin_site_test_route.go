//go:build darwin

package main

import (
	"fmt"
	"os"
	"strings"

	"golang.org/x/sys/unix"
)

// An optional, root-provisioned grant is specific to a policy, directory and
// existing loopback-only resolver. There is no RPC to authorize a takeover.
// The original stays on the same volume and is exchanged, never reconstructed.
type testRoute struct {
	vault   *siteResolverDir
	consent string
}
type testState int

const (
	idleTest testState = iota
	activeTest
	lostManagedTest
)

func (d *siteResolverDir) openTestRoute(path string) error {
	// No testBackup on this manager: do not recursively search for a grant.
	m := siteDNSManager{path: path, uid: d.uid, port: d.port}
	vault, err := m.openResolver(d.owner, false)
	if err != nil || vault == nil {
		return err
	}
	defer func() {
		if d.test == nil {
			vault.file.Close()
		}
	}()
	vault.testStaging = true
	consent, err := vault.testConsent()
	if err != nil {
		return err
	}
	if strings.HasPrefix(consent, d.owner+" ") {
		d.test = &testRoute{vault, consent}
	} else {
		// Another binding must not fill a missing public slot while its original
		// belongs to this grant.
		d.testReserved = true
	}
	return nil
}

func (d *siteResolverDir) testConsent() (string, error) {
	if err := d.verify(); err != nil {
		return "", err
	}
	var st unix.Stat_t
	if err := unix.Fstat(d.fd(), &st); err != nil {
		return "", err
	}
	if st.Mode&07777 != 0700 {
		return "", fmt.Errorf("unprotected test resolver backup directory")
	}
	data, _, err := d.testFile("consent", 0600, 160)
	return data, err
}

// Both consent and the original are single, root-owned regular files with
// no Helper marker, no delegated ACL and no links outside the pinned dir.
func (d *siteResolverDir) testFile(name string, mode uint16, limit int64) (string, unix.Stat_t, error) {
	st, err := d.stat(name)
	if err != nil {
		return "", st, err
	}
	if st.Mode != unix.S_IFREG|mode || st.Uid != d.uid || st.Nlink != 1 || st.Size > limit {
		return "", st, fmt.Errorf("invalid protected test resolver file: %s", name)
	}
	fd, err := unix.Openat(d.fd(), name, unix.O_RDONLY|unix.O_CLOEXEC|unix.O_NOFOLLOW|unix.O_NONBLOCK, 0)
	if err != nil {
		return "", st, err
	}
	file := os.NewFile(uintptr(fd), name)
	defer file.Close()
	if err = validateProtectedACL(file); err != nil {
		return "", st, err
	}
	if _, err = unix.Fgetxattr(fd, resolverOwner, nil); err != unix.ENOATTR {
		return "", st, fmt.Errorf("unexpected test resolver marker")
	}
	data, err := readBoundedFile(file, limit)
	if err != nil {
		return "", st, err
	}
	var held unix.Stat_t
	if err = unix.Fstat(fd, &held); err != nil {
		return "", st, err
	}
	now, err := d.stat(name)
	if err != nil {
		return "", st, err
	}
	if held.Dev != st.Dev || held.Ino != st.Ino || held.Ctim != st.Ctim ||
		now.Dev != held.Dev || now.Ino != held.Ino || now.Ctim != held.Ctim {
		return "", st, fmt.Errorf("test resolver file changed: %s", name)
	}
	return string(data), st, nil
}

func (r *testRoute) state(d *siteResolverDir) (testState, error) {
	if err := d.verify(); err != nil {
		return 0, err
	}
	consent, err := r.vault.testConsent()
	if err != nil {
		return 0, err
	}
	if consent != r.consent {
		return 0, fmt.Errorf("test resolver consent changed")
	}
	var directory unix.Stat_t
	if err = unix.Fstat(d.fd(), &directory); err != nil {
		return 0, err
	}
	live, liveErr := d.entry("test")
	saved, savedErr := r.vault.entry("test")
	if liveErr != nil && !os.IsNotExist(liveErr) {
		return 0, liveErr
	}
	if savedErr != nil && !os.IsNotExist(savedErr) {
		return 0, savedErr
	}
	var original *siteResolverDir
	var state testState
	switch {
	case live == foreignResolver && liveErr == nil && (os.IsNotExist(savedErr) || saved == managedResolver):
		state, original = idleTest, d
	case saved == foreignResolver && savedErr == nil && (os.IsNotExist(liveErr) || live == managedResolver):
		state, original = activeTest, r.vault
		if os.IsNotExist(liveErr) {
			state = lostManagedTest
		}
	default:
		return 0, fmt.Errorf("test resolver entry or backup changed")
	}
	data, st, err := original.testFile("test", 0644, 21)
	if err != nil {
		return 0, err
	}
	expected := fmt.Sprintf("%s %d %d %d %d\n", d.owner, directory.Ino, st.Ino, st.Btim.Sec, st.Gid)
	if st.Dev != directory.Dev || data != "nameserver 127.0.0.1\n" || expected != consent {
		return 0, fmt.Errorf("test resolver does not match administrator consent")
	}
	return state, nil
}

func (r *testRoute) require(d *siteResolverDir, want testState) error {
	state, err := r.state(d)
	if err != nil {
		return err
	}
	if state != want {
		return fmt.Errorf("test resolver changed during update")
	}
	return nil
}

func (r *testRoute) exchange(d *siteResolverDir, enable bool) error {
	before, after := idleTest, activeTest
	if !enable {
		before, after = after, before
	}
	if err := r.require(d, before); err != nil {
		return err
	}
	if enable {
		// A verified stage can survive a crash immediately before/after swap.
		if _, err := r.vault.stat("test"); os.IsNotExist(err) {
			if err = r.vault.create("test"); err != nil {
				return err
			}
		} else if err != nil {
			return err
		}
		if err := r.require(d, before); err != nil {
			return err
		}
	}
	if err := nativeMoveTest(d.fd(), r.vault.fd(), false); err != nil {
		return err
	}
	if err := r.require(d, after); err != nil {
		return err
	}
	if !enable {
		return r.vault.remove("test")
	}
	return nil
}

func (r *testRoute) restoreMissing(d *siteResolverDir) error {
	if err := r.require(d, lostManagedTest); err != nil {
		return err
	}
	if err := nativeMoveTest(r.vault.fd(), d.fd(), true); err != nil {
		return err
	}
	return r.require(d, idleTest)
}
