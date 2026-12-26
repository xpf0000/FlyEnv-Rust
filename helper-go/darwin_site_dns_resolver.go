//go:build darwin

package main

import (
	"crypto/rand"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"syscall"

	"golang.org/x/sys/unix"
)

const resolverOwner = "com.flyenv.site-dns.owner"

type siteResolverDir struct {
	file  *os.File
	owner string
	uid   uint32
	port  int
}

func (m *siteDNSManager) openResolver(owner string, create bool) (*siteResolverDir, error) {
	f, err := openNoSymlinks(m.path, unix.O_RDONLY|unix.O_DIRECTORY, 0)
	if os.IsNotExist(err) && !create {
		return nil, nil
	}
	if os.IsNotExist(err) {
		parent, e := openNoSymlinks(filepath.Dir(m.path), unix.O_RDONLY|unix.O_DIRECTORY, 0)
		if e != nil {
			return nil, e
		}
		defer parent.Close()
		if e = unix.Mkdirat(int(parent.Fd()), filepath.Base(m.path), 0755); e != nil && e != unix.EEXIST {
			return nil, e
		}
		f, err = openNoSymlinks(m.path, unix.O_RDONLY|unix.O_DIRECTORY, 0)
	}
	if err != nil {
		return nil, err
	}
	d := &siteResolverDir{file: f, owner: owner, uid: m.uid, port: m.port}
	if err = unix.Flock(d.fd(), unix.LOCK_EX|unix.LOCK_NB); err == nil {
		err = d.verify()
	}
	if err != nil {
		f.Close()
		return nil, err
	}
	return d, nil
}

func (d *siteResolverDir) fd() int { return int(d.file.Fd()) }

// Keep all entry operations relative to the pinned directory, even if
// another process replaces the resolver directory under /private/etc.
func (d *siteResolverDir) verify() error {
	current, err := openNoSymlinks(d.file.Name(), unix.O_RDONLY|unix.O_DIRECTORY, 0)
	if err != nil {
		return err
	}
	defer current.Close()
	now, err := current.Stat()
	if err != nil {
		return err
	}
	held, err := d.file.Stat()
	if err != nil {
		return err
	}
	if !os.SameFile(now, held) || held.Sys().(*syscall.Stat_t).Uid != d.uid || held.Mode().Perm()&0022 != 0 {
		return fmt.Errorf("unsafe or replaced responder directory")
	}
	return validateProtectedACL(d.file)
}

func (d *siteResolverDir) stat(name string) (unix.Stat_t, error) {
	var st unix.Stat_t
	err := unix.Fstatat(d.fd(), name, &st, unix.AT_SYMLINK_NOFOLLOW)
	return st, err
}

func (d *siteResolverDir) contents(name string, ino uint64) string {
	return fmt.Sprintf("# FlyEnv site DNS v1 %s %s %d\nnameserver 127.0.0.1\nport %d\n", d.owner, name, ino, d.port)
}

type siteResolverState int

const (
	foreignResolver siteResolverState = iota
	managedResolver
	changedResolver
)

func (d *siteResolverDir) entry(name string) (siteResolverState, error) {
	st, err := d.stat(name)
	if err != nil {
		return foreignResolver, err
	}
	if st.Mode&unix.S_IFMT != unix.S_IFREG {
		return foreignResolver, nil
	}
	fd, err := unix.Openat(d.fd(), name, unix.O_RDONLY|unix.O_CLOEXEC|unix.O_NOFOLLOW|unix.O_NONBLOCK, 0)
	if err != nil {
		return foreignResolver, err
	}
	f := os.NewFile(uintptr(fd), name)
	defer f.Close()
	var marker [64]byte
	n, err := unix.Fgetxattr(fd, resolverOwner, marker[:])
	if err == unix.ENOATTR || err == unix.ERANGE {
		return foreignResolver, nil
	}
	if err != nil {
		return foreignResolver, err
	}
	if string(marker[:n]) != d.owner {
		return foreignResolver, nil
	}
	var held unix.Stat_t
	if err = unix.Fstat(fd, &held); err != nil {
		return changedResolver, err
	}
	if held.Dev != st.Dev || held.Ino != st.Ino || held.Nlink != 1 || held.Uid != d.uid ||
		held.Mode&07777 != 0644 || validateProtectedACL(f) != nil {
		return changedResolver, nil
	}
	expected := d.contents(name, held.Ino)
	if held.Size != int64(len(expected)) {
		return changedResolver, nil
	}
	data, err := readBoundedFile(f, int64(len(expected)))
	if err != nil {
		return changedResolver, err
	}
	current, err := d.stat(name)
	if err != nil {
		return changedResolver, err
	}
	if string(data) != expected || current.Dev != held.Dev || current.Ino != held.Ino || current.Nlink != 1 {
		return changedResolver, nil
	}
	return managedResolver, nil
}

func (d *siteResolverDir) scan(target []string) ([]string, []string, error) {
	installed, conflicts := []string{}, []string{}
	// Open a fresh iterator for each scan. A duplicate fd shares its offset.
	fd, err := unix.Openat(d.fd(), ".", unix.O_RDONLY|unix.O_DIRECTORY|unix.O_CLOEXEC, 0)
	if err != nil {
		return nil, nil, err
	}
	iterator := os.NewFile(uintptr(fd), d.file.Name())
	defer iterator.Close()
	names, err := iterator.Readdirnames(-1)
	if err != nil {
		return nil, nil, err
	}
	for _, name := range names {
		key := strings.ToLower(name)
		if !validSiteSuffix(key) {
			continue
		}
		state, err := d.entry(name)
		if err != nil {
			return nil, nil, err
		}
		if state == managedResolver && key == name {
			installed = append(installed, name)
		} else if _, wanted := slices.BinarySearch(target, key); wanted || state == changedResolver {
			conflicts = append(conflicts, key)
		}
	}
	slices.Sort(installed)
	slices.Sort(conflicts)
	return installed, slices.Compact(conflicts), d.verify()
}

func (d *siteResolverDir) create(name string) (err error) {
	if err = d.verify(); err != nil {
		return err
	}
	var nonce [12]byte
	if _, err = rand.Read(nonce[:]); err != nil {
		return err
	}
	tmp := fmt.Sprintf(".flyenv-%x", nonce)
	fd, err := unix.Openat(d.fd(), tmp, unix.O_WRONLY|unix.O_CLOEXEC|unix.O_CREAT|unix.O_EXCL|unix.O_NOFOLLOW, 0600)
	if err != nil {
		return err
	}
	f := os.NewFile(uintptr(fd), tmp)
	defer f.Close()
	var held unix.Stat_t
	if err = unix.Fstat(fd, &held); err != nil {
		return err
	}
	matches := func() bool {
		st, e := d.stat(tmp)
		return e == nil && st.Dev == held.Dev && st.Ino == held.Ino
	}
	defer func() {
		if matches() {
			if e := unix.Unlinkat(d.fd(), tmp, 0); err == nil {
				err = e
			}
		}
	}()
	if held.Uid != d.uid || held.Nlink != 1 {
		return fmt.Errorf("unsafe resolver staging file")
	}
	if err = validateProtectedACL(f); err != nil {
		return err
	}
	if _, err = f.WriteString(d.contents(name, held.Ino)); err != nil {
		return err
	}
	if err = unix.Fsetxattr(fd, resolverOwner, []byte(d.owner), unix.XATTR_CREATE); err != nil {
		return err
	}
	if err = f.Chmod(0644); err != nil {
		return err
	}
	if err = f.Sync(); err != nil {
		return err
	}
	if err = d.verify(); err != nil {
		return err
	}
	if !matches() {
		return fmt.Errorf("resolver staging file changed")
	}
	// Unlike rename, linkat cannot replace a foreign file created after scan.
	return unix.Linkat(d.fd(), tmp, d.fd(), name, 0)
}

func (d *siteResolverDir) remove(name string) error {
	if err := d.verify(); err != nil {
		return err
	}
	state, err := d.entry(name)
	if err != nil {
		return err
	}
	if state != managedResolver {
		return fmt.Errorf("resolver entry changed: %s", name)
	}
	return unix.Unlinkat(d.fd(), name, 0)
}

func (d *siteResolverDir) sync(installed, target []string) (err error) {
	var added []string
	defer func() {
		if err != nil {
			for _, name := range added {
				if cleanup := d.remove(name); cleanup != nil {
					err = fmt.Errorf("%w; resolver cleanup: %v", err, cleanup)
				}
			}
		}
	}()
	for _, name := range target {
		if _, present := slices.BinarySearch(installed, name); !present {
			if err = d.create(name); err != nil {
				return err
			}
			added = append(added, name)
		}
	}
	for _, name := range installed {
		if _, keep := slices.BinarySearch(target, name); !keep {
			if err = d.remove(name); err != nil {
				return err
			}
		}
	}
	actual, conflicts, err := d.scan(target)
	if err != nil {
		return err
	}
	if !slices.Equal(actual, target) || len(conflicts) != 0 {
		return fmt.Errorf("resolver entries changed during update")
	}
	return nil
}
