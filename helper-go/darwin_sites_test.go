//go:build darwin && cgo

package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"syscall"
	"testing"
	"time"
)

const siteUserLines = "# unmanaged\r\n127.0.0.1 localhost\r\n"
const siteBlockBegin = "#X-HOSTS-BEGIN#\n"
const siteBlockEnd = "\n#X-HOSTS-END#\n"

func privateSiteHosts(t *testing.T, contents string) *hostsStore {
	t.Helper()
	path := filepath.Join(canonicalTempDir(t), "hosts")
	if err := os.WriteFile(path, []byte(contents), 0640); err != nil {
		t.Fatal(err)
	}
	return &hostsStore{path: path}
}

func checkSiteFile(t *testing.T, s *hostsStore, expected string) os.FileInfo {
	t.Helper()
	data, err := os.ReadFile(s.path)
	if err != nil || string(data) != expected {
		t.Fatalf("hosts: got %q, expected %q, error: %v", data, expected, err)
	}
	info, err := os.Stat(s.path)
	if err != nil || info.Mode().Perm() != 0640 {
		t.Fatalf("hosts metadata: %v, %v", info, err)
	}
	return info
}

func previewSiteEdit(t *testing.T, s *hostsStore, operation, expected string) siteHostsEdit {
	t.Helper()
	info, err := os.Stat(s.path)
	if err != nil {
		t.Fatal(err)
	}
	meta := info.Sys().(*syscall.Stat_t)
	snap, err := s.read()
	if err != nil {
		t.Fatal(err)
	}
	return siteHostsEdit{
		Operation: operation, Device: fmt.Sprint(uint64(meta.Dev)), Inode: fmt.Sprint(meta.Ino),
		Digest: snap.Digest, ResultDigest: digest(expected), RequestID: strings.Repeat("a", 48),
		ExpiresAt: time.Now().Add(time.Minute).UnixMilli(),
	}
}

func TestSiteHostsConfirmedActions(t *testing.T) {
	s := privateSiteHosts(t, siteUserLines)
	entries := "127.0.0.1     shop.test"
	managed := siteUserLines + siteBlockBegin + entries + siteBlockEnd
	sync := previewSiteEdit(t, s, "sync", managed)
	sync.Entries = &entries
	if changed, err := sync.commit(s); !changed || err != nil {
		t.Fatal(changed, err)
	}
	info := checkSiteFile(t, s, managed)
	if changed, err := sync.commit(s); changed || err == nil {
		t.Fatal("stale request published again")
	}
	noop := previewSiteEdit(t, s, "sync", managed)
	noop.Entries = &entries
	if changed, err := noop.commit(s); changed || err != nil {
		t.Fatal(changed, err)
	}
	if !os.SameFile(info, checkSiteFile(t, s, managed)) {
		t.Fatal("no-op replaced hosts")
	}
	clear := previewSiteEdit(t, s, "clear", siteUserLines)
	if changed, err := clear.commit(s); !changed || err != nil {
		t.Fatal(changed, err)
	}
	checkSiteFile(t, s, siteUserLines)
	edited := siteUserLines + "192.0.2.3 user.test\n"
	replace := previewSiteEdit(t, s, "replace", edited)
	replace.Content = &edited
	if changed, err := replace.commit(s); !changed || err != nil {
		t.Fatal(changed, err)
	}
	checkSiteFile(t, s, edited)
}

func TestSiteHostsCASRejectsStaleOrDifferentPreviews(t *testing.T) {
	for _, kind := range []string{"changed-in-place", "same-content-new-inode", "device", "wrong-result", "expired", "future", "request", "mixed", "unknown"} {
		t.Run(kind, func(t *testing.T) {
			original := siteUserLines
			s := privateSiteHosts(t, original)
			edited := "127.0.0.1 approved.test\n"
			req := previewSiteEdit(t, s, "replace", edited)
			req.Content = &edited
			switch kind {
			case "changed-in-place":
				original += "# independent update\n"
				if err := os.WriteFile(s.path, []byte(original), 0640); err != nil {
					t.Fatal(err)
				}
			case "same-content-new-inode":
				if err := os.Rename(s.path, s.path+".previous"); err != nil {
					t.Fatal(err)
				}
				if err := os.WriteFile(s.path, []byte(original), 0640); err != nil {
					t.Fatal(err)
				}
			case "device":
				req.Device = "other"
			case "wrong-result":
				req.ResultDigest = digest("other")
			case "expired":
				req.ExpiresAt = time.Now().Add(-time.Second).UnixMilli()
			case "future":
				req.ExpiresAt = time.Now().Add(2 * time.Minute).UnixMilli()
			case "request":
				req.RequestID = ""
			case "mixed":
				req.Entries = &edited
			case "unknown":
				req.Operation = "other"
			}
			before := checkSiteFile(t, s, original)
			if changed, err := req.commit(s); changed || err == nil {
				t.Fatal("stale or invalid edit accepted")
			}
			if !os.SameFile(before, checkSiteFile(t, s, original)) {
				t.Fatal("failed save changed the file")
			}
		})
	}
}

func TestSiteNetworkAutomaticDomainChanges(t *testing.T) {
	s := privateSiteHosts(t, siteUserLines+siteBlockBegin+"old"+siteBlockEnd+"# tail\n")
	s.siteEntries = "old" // a previously published, known block
	req := siteNetworkRequest{Names: []string{"b.test", "A.test", "a.test", "*.b.test", "localhost", "a.localhost", "127.0.0.1", "::1"}, Enabled: true, IPv6: true, WriteHosts: true, Inspect: true}
	refreshes := 0
	refresh := func() error { refreshes++; return nil }
	changes := false
	calls := 0
	resolve := func(names []string, ipv6, enabled, inspect bool) (siteDNSStatus, error) {
		calls++
		if !slices.Equal(names, req.Names) || ipv6 != req.IPv6 || enabled != req.Enabled || inspect != req.Inspect {
			t.Fatal("lost DNS options")
		}
		return siteDNSStatus{Port: 1053, Changed: changes, Running: enabled}, nil
	}
	apply := func(wantHosts bool, wantRefresh int) {
		t.Helper()
		before := calls
		status, e := req.apply(s, resolve, refresh)
		if e != nil || status.Failure != "" || status.Warning != "" || status.HostsChanged != wantHosts || refreshes != wantRefresh || calls != before+1 {
			t.Fatalf("%+v, err=%v, refreshes=%d, calls=%d", status, e, refreshes, calls)
		}
	}
	apply(false, 0)
	checkSiteFile(t, s, siteUserLines+siteBlockBegin+"old"+siteBlockEnd+"# tail\n")
	req.Inspect = false
	changes = true
	apply(true, 1)
	both := siteUserLines + siteBlockBegin + "127.0.0.1     a.test\n::1     a.test\n127.0.0.1     b.test\n::1     b.test" + siteBlockEnd + "# tail\n"
	published := checkSiteFile(t, s, both)
	changes = false
	apply(false, 1)
	if !os.SameFile(published, checkSiteFile(t, s, both)) {
		t.Fatal("same entries caused a rewrite")
	}
	req.Names = []string{"renamed.test"}
	req.IPv6 = false
	changes = true
	apply(true, 2)
	renamed := siteUserLines + siteBlockBegin + "127.0.0.1     renamed.test" + siteBlockEnd + "# tail\n"
	published = checkSiteFile(t, s, renamed)
	req.WriteHosts = false
	req.Names = []string{"dns-only.test"}
	apply(false, 3)
	if !os.SameFile(published, checkSiteFile(t, s, renamed)) {
		t.Fatal("DNS-only request modified hosts")
	}
	req.ClearHosts = true
	req.Enabled = false
	apply(true, 4)
	checkSiteFile(t, s, siteUserLines+"# tail\n")
	changes = false
	apply(false, 4)
	req.ClearHosts = false
	req.Names = []string{"bad\nentry"}
	if _, err := req.apply(s, resolve, refresh); err == nil || calls != 7 || refreshes != 4 {
		t.Fatal("invalid name reached a system action")
	}
}

func TestSiteNetworkIndependentFailures(t *testing.T) {
	req := siteNetworkRequest{Names: []string{"shop.test"}, Enabled: true, WriteHosts: true}
	s := privateSiteHosts(t, siteUserLines)
	refreshes := 0
	refresh := func() error { refreshes++; return errors.New("refresh refused") }
	resolve := func([]string, bool, bool, bool) (siteDNSStatus, error) {
		return siteDNSStatus{}, errors.New("resolver conflict")
	}
	out, err := req.apply(s, resolve, refresh)
	if err != nil || !out.HostsChanged || !out.HostsApplied || out.DNSApplied || out.Failure != "resolver conflict" || out.Warning != "refresh refused" || refreshes != 1 {
		t.Fatal(out, err)
	}
	data, err := json.Marshal(out)
	if err != nil || !strings.Contains(string(data), `"installed":[]`) || !strings.Contains(string(data), `"conflicts":[]`) || len(out.HostsReceipt) != 64 {
		t.Fatalf("lost partial receipt: %s, %v", data, err)
	}
	checkSiteFile(t, s, siteUserLines+siteBlockBegin+"127.0.0.1     shop.test"+siteBlockEnd)
	broken := siteUserLines + siteBlockBegin + "missing end marker"
	s = privateSiteHosts(t, broken)
	resolve = func([]string, bool, bool, bool) (siteDNSStatus, error) {
		return siteDNSStatus{Changed: true, Running: true}, nil
	}
	out, err = req.apply(s, resolve, refresh)
	if err != nil || out.HostsChanged || out.HostsApplied || !out.DNSApplied || !out.Running || !strings.Contains(out.Failure, "ambiguous") || out.Warning != "refresh refused" || refreshes != 2 {
		t.Fatal(out, err)
	}
	checkSiteFile(t, s, broken)
}

func TestSiteMarkersAreWholeLines(t *testing.T) {
	const unrelated = "# example #X-HOSTS-BEGIN#\n192.0.2.1 keep\n# example #X-HOSTS-END#\n"
	const block = "#X-HOSTS-BEGIN#\r\nold\r\n#X-HOSTS-END#\r\n"
	for _, input := range []string{unrelated, "\uFEFF" + block + unrelated, "\uFEFF" + unrelated + block + block} {
		got, err := mergeSiteHosts(input, "")
		if err != nil || got != strings.ReplaceAll(input, block, "") {
			t.Fatalf("%q: %v", got, err)
		}
	}
	for _, malformed := range []string{siteBlockBegin + unrelated, siteBlockEnd, siteBlockBegin + block} {
		if _, err := mergeSiteHosts(malformed, "new"); err == nil {
			t.Fatal("ambiguous block")
		}
	}
}

func TestSiteCleanupKeepsIndependentEdits(t *testing.T) {
	s := privateSiteHosts(t, siteUserLines)
	resolve := func([]string, bool, bool, bool) (siteDNSStatus, error) { return siteDNSStatus{}, nil }
	refresh := func() error { return nil }
	req := siteNetworkRequest{WriteHosts: true, Names: []string{"demo.test"}}
	if out, e := req.apply(s, resolve, refresh); e != nil || !out.HostsChanged {
		t.Fatal(e, out)
	}
	changed := siteUserLines + siteBlockBegin + "192.0.2.1 keep" + siteBlockEnd
	if err := os.WriteFile(s.path, []byte(changed), 0640); err != nil {
		t.Fatal(err)
	}
	req.WriteHosts = false
	req.ClearHosts = true
	if out, e := req.apply(s, resolve, refresh); e != nil || out.Failure == "" || out.HostsChanged {
		t.Fatal(e, out)
	}
	checkSiteFile(t, s, changed)
}

func TestSiteNetworkPreviousReceiptSurvivesHelperRestart(t *testing.T) {
	resolve := func([]string, bool, bool, bool) (siteDNSStatus, error) { return siteDNSStatus{}, nil }
	refresh := func() error { return nil }
	for _, change := range []string{"unchanged", "managed-edit", "outside-edit", "missing", "duplicate"} {
		t.Run(change, func(t *testing.T) {
			s := privateSiteHosts(t, siteUserLines)
			req := siteNetworkRequest{WriteHosts: true, Names: []string{"shop.test"}}
			out, err := req.apply(s, resolve, refresh)
			if err != nil || !out.HostsApplied || len(out.HostsReceipt) != 64 {
				t.Fatal(out, err)
			}
			block := siteBlockBegin + "127.0.0.1     shop.test" + siteBlockEnd
			input := siteUserLines + block
			expected := siteUserLines
			conflict := false
			switch change {
			case "managed-edit":
				input = strings.Replace(input, "shop.", "external.", 1)
				conflict = true
			case "duplicate":
				input += block
				conflict = true
			case "missing":
				input = siteUserLines
			case "outside-edit":
				input += "# keep\n"
				expected += "# keep\n"
			}
			if err := os.WriteFile(s.path, []byte(input), 0640); err != nil {
				t.Fatal(err)
			}
			restarted := &hostsStore{path: s.path}
			clear := siteNetworkRequest{ClearHosts: true, Names: []string{}, PreviousHosts: out.HostsReceipt}
			next, err := clear.apply(restarted, resolve, refresh)
			if err != nil || !next.DNSApplied || (next.Failure != "") != conflict || next.HostsApplied == conflict {
				t.Fatal(next, err)
			}
			if conflict {
				expected = input
			}
			checkSiteFile(t, restarted, expected)
		})
	}
}

func TestSiteColdStartAndRebindingDoNotClaimUnknownBlocks(t *testing.T) {
	resolve := func([]string, bool, bool, bool) (siteDNSStatus, error) { return siteDNSStatus{}, nil }
	refresh := func() error { return nil }
	old := "127.0.0.1     old.test"
	next := "127.0.0.1     new.test"
	block := siteHostBlock(old)
	for _, body := range []string{block, block + "\n" + block, strings.ReplaceAll(block, "\n", "\r\n")} {
		initial := siteUserLines + body + "\n"
		s := privateSiteHosts(t, initial)
		for _, names := range [][]string{{}, {"new.test"}} {
			out, err := (siteNetworkRequest{WriteHosts: true, Names: names}).apply(s, resolve, refresh)
			if err != nil || out.HostsApplied || out.HostsChanged || out.Failure == "" || s.siteEntries != "" {
				t.Fatal(out, err)
			}
			checkSiteFile(t, s, initial)
		}
	}
	s := privateSiteHosts(t, siteUserLines+block+"\n")
	req := siteNetworkRequest{WriteHosts: true, Names: []string{"old.test"}}
	prior, err := req.apply(s, resolve, refresh)
	if err != nil || !prior.HostsApplied || prior.HostsChanged || prior.HostsReceipt != digest(block) {
		t.Fatal(prior, err)
	}
	req.Names = []string{"new.test"}
	req.PreviousHosts = prior.HostsReceipt
	published, err := req.apply(s, resolve, refresh)
	if err != nil || !published.HostsChanged || !published.HostsApplied {
		t.Fatal(published, err)
	}
	for _, clear := range []bool{false, true} {
		stale := siteNetworkRequest{WriteHosts: !clear, ClearHosts: clear, PreviousHosts: prior.HostsReceipt, Names: []string{"other.test"}}
		out, err := stale.apply(s, resolve, refresh)
		if err != nil || out.HostsApplied || out.HostsChanged || out.Failure == "" {
			t.Fatal(out, err)
		}
		checkSiteFile(t, s, siteUserLines+siteHostBlock(next)+"\n")
	}
}

func TestSiteConfirmedManualSyncCanReconcileAColdBlock(t *testing.T) {
	s := privateSiteHosts(t, siteUserLines+siteBlockBegin+"previous"+siteBlockEnd)
	entries := "127.0.0.1     new.test"
	expected := siteUserLines + siteHostBlock(entries) + "\n"
	sync := previewSiteEdit(t, s, "sync", expected)
	sync.Entries = &entries
	if changed, err := sync.commit(s); err != nil || !changed || s.siteEntries != entries {
		t.Fatal(changed, err)
	}
	resolve := func([]string, bool, bool, bool) (siteDNSStatus, error) { return siteDNSStatus{}, nil }
	req := siteNetworkRequest{WriteHosts: true, Names: []string{"new.test"}}
	out, err := req.apply(s, resolve, func() error { return nil })
	if err != nil || !out.HostsApplied || out.HostsChanged || out.HostsReceipt != digest(siteHostBlock(entries)) {
		t.Fatal(out, err)
	}
	clear := previewSiteEdit(t, s, "clear", siteUserLines)
	if changed, err := clear.commit(s); err != nil || !changed || s.siteEntries != "" {
		t.Fatal(changed, err)
	}
}
