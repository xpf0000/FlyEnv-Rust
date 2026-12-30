//go:build linux || (darwin && cgo)

package main

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"syscall"
	"testing"
	"time"
)

func TestHelperSiteEditorUsesEnrolledRootAndExactPreview(t *testing.T) {
	root, err := filepath.EvalSymlinks(t.TempDir())
	if err != nil {
		t.Fatal(err)
	}
	store := &hostsStore{path: filepath.Join(root, "hosts")}
	const initial = "# example #X-HOSTS-BEGIN# in a comment\n127.0.0.1 localhost\n"
	const entries = "127.0.0.1     one.test\n::1     one.test"
	expected := initial + siteHostBlock(entries) + "\n"
	if err := os.WriteFile(store.path, []byte(initial), 0644); err != nil {
		t.Fatal(err)
	}
	info, err := os.Stat(store.path)
	if err != nil {
		t.Fatal(err)
	}
	meta := info.Sys().(*syscall.Stat_t)
	plan := map[string]any{
		"root": root, "device": fmt.Sprint(uint64(meta.Dev)), "inode": fmt.Sprint(meta.Ino),
		"operation": "sync", "digest": digest(initial), "resultDigest": digest(expected),
		"requestId": strings.Repeat("a", 48), "expiresAt": time.Now().Add(time.Minute).UnixMilli(),
		"entries": entries, "content": nil,
	}
	for k, v := range map[string]any{"root": root + "/other", "expiresAt": int64(1), "inode": "invalid", "device": "invalid", "digest": digest("stale"), "resultDigest": digest("different"), "operation": "unknown"} {
		good := plan[k]
		plan[k] = v
		if changed, err := commitSiteHosts(plan, root, store); changed || err == nil {
			t.Fatalf("%s accepted", k)
		}
		plan[k] = good
	}
	if changed, err := commitSiteHosts(plan, root, store); !changed || err != nil {
		t.Fatal(changed, err)
	}
	if changed, err := commitSiteHosts(plan, root, store); changed || err == nil {
		t.Fatal("plan replay")
	}
	if b, err := os.ReadFile(store.path); err != nil || string(b) != expected {
		t.Fatal(string(b), err)
	}
}
