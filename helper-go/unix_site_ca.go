//go:build darwin || linux

package main

import (
	"fmt"
	"os"
	"path/filepath"
	"syscall"
)

// The old SSL RPCs only know server/CA. The native site owner has a separate
// root, which may coexist with identically named certificates in the system trust store.
// No path, certificate bytes or tool arguments come from the caller.
func trustSiteAuthority(args []any, policy unixPolicy, snapshotDir string, install func(string) error) error {
	if len(args) != 1 {
		return fmt.Errorf("expected a site CA fingerprint")
	}
	expected, ok := args[0].(string)
	if !ok || len(expected) != 64 {
		return fmt.Errorf("expected a SHA-256 fingerprint")
	}
	unixCAMutex.Lock()
	defer unixCAMutex.Unlock()
	file, err := openRegularFile(filepath.Join(policy.DataRoot, "hosts", "certificates", "authority", unixCAFile), unixCALimit)
	if err != nil {
		return err
	}
	defer file.Close()
	stat, err := file.Stat()
	if err != nil || int(stat.Sys().(*syscall.Stat_t).Uid) != policy.UID {
		return fmt.Errorf("expected site CA owned by the enrolled user")
	}
	data, err := readBoundedFile(file, unixCALimit)
	if err != nil {
		return err
	}
	pemBytes, err := checkedSiteCA(data, expected)
	if err != nil {
		return err
	}
	snapshot, err := writeCASnapshot(snapshotDir, pemBytes)
	if err != nil {
		return err
	}
	defer os.Remove(snapshot)
	return install(snapshot)
}
