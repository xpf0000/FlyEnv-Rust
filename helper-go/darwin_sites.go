//go:build darwin

package main

import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"time"
)

var siteMutation sync.Mutex

type siteNetworkRequest struct {
	Root                                           string
	PreviousHosts                                  string
	Names                                          []string
	Enabled, IPv6, WriteHosts, Inspect, ClearHosts bool
}

type siteNetworkResult struct {
	siteDNSStatus
	DNSApplied   bool   `json:"dnsApplied"`
	HostsApplied bool   `json:"hostsApplied"`
	HostsReceipt string `json:"hostsReceipt"`
	HostsChanged bool   `json:"hostsChanged"`
	Failure      string `json:"failure"`
	Warning      string `json:"warning"`
}

type siteHostsEdit struct {
	Root, Device, Inode, Digest, ResultDigest, RequestID, Operation string
	Entries, Content                                                *string
	ExpiresAt                                                       int64
}

func dispatchSiteOperation(method string, arg any, p darwinPolicy) (any, error) {
	siteMutation.Lock()
	defer siteMutation.Unlock()
	if method == "commitSiteHosts" {
		var edit siteHostsEdit
		if err := decodeUnix(arg, &edit); err != nil {
			return nil, err
		}
		if edit.Root != p.DataRoot {
			return nil, fmt.Errorf("site data root mismatch")
		}
		return edit.commit(darwinHosts)
	}
	var req siteNetworkRequest
	if err := decodeUnix(arg, &req); err != nil {
		return nil, err
	}
	if req.Root != p.DataRoot || req.Names == nil || (req.WriteHosts && req.ClearHosts) ||
		(req.PreviousHosts != "" && len(req.PreviousHosts) != 64) {
		return nil, fmt.Errorf("invalid site network request")
	}
	return req.apply(darwinHosts, applySiteDNS, refreshDarwinDNS)
}

// Hosts, resolver and cache refresh report independent completion. Do not
// replay a published file because the resolver or cache refresh failed.
func (r siteNetworkRequest) apply(store *hostsStore, resolve func([]string, bool, bool, bool) (siteDNSStatus, error), refresh func() error) (siteNetworkResult, error) {
	var out siteNetworkResult
	zone, _, err := newSiteDNSZone(r.Names, r.IPv6)
	if err != nil {
		return out, err
	}
	status, err := resolve(r.Names, r.IPv6, r.Enabled, r.Inspect)
	out.siteDNSStatus = status
	// A failed directory scan may return nil slices. Keep the response shape
	// stable so a decoder can still consume an independent hosts receipt.
	if out.Installed == nil {
		out.Installed = []string{}
	}
	if out.Conflicts == nil {
		out.Conflicts = []string{}
	}
	if err != nil {
		out.Failure = err.Error()
	}
	if r.Inspect {
		return out, nil
	}
	out.DNSApplied = err == nil
	if r.WriteHosts || (r.ClearHosts && (store.siteEntries != "" || r.PreviousHosts != "")) {
		names := []string{}
		if r.WriteHosts {
			for name := range zone.names {
				if !strings.HasPrefix(name, "*.") {
					names = append(names, name)
				}
			}
			sort.Strings(names)
		}
		var lines []string
		for _, name := range names {
			lines = append(lines, "127.0.0.1     "+name)
			if r.IPv6 {
				lines = append(lines, "::1     "+name)
			}
		}
		entries := strings.Join(lines, "\n")
		snap, e := store.read()
		if e == nil {
			e = store.update(snap.Digest, func(current string) (string, error) {
				next, err := publishSiteHosts(current, entries, store.siteEntries, r.PreviousHosts)
				out.HostsChanged = err == nil && current != next
				return next, err
			})
			if e != nil {
				out.HostsChanged = false
			} else {
				store.siteEntries = entries
				out.HostsApplied = true
				if entries != "" {
					out.HostsReceipt = digest(siteHostBlock(entries))
				}
			}
		}
		if e != nil {
			out.Failure = strings.TrimSpace(out.Failure + "\n" + e.Error())
		}
	} else {
		out.HostsApplied = true
	}
	if out.HostsChanged || status.Changed {
		if e := refresh(); e != nil {
			out.Warning = e.Error()
		}
	}
	return out, nil
}

// An authenticated request identifies the data root, not the author of any
// old block in the shared system file. With no receipt after a cold start,
// adopt only an exact match. The confirmed manual editor can reconcile other
// blocks using its own inode, digest and expiry checks.
func publishSiteHosts(current, entries, previous, receipt string) (string, error) {
	if previous != "" {
		local := digest(siteHostBlock(previous))
		if receipt != "" && receipt != local {
			return "", fmt.Errorf("FlyEnv hosts receipt changed; review the system hosts file")
		}
		receipt = local
	}
	if receipt == "" && entries != "" {
		receipt = digest(siteHostBlock(entries))
	}
	next, err := mergeOwnedSiteHosts(current, entries, receipt)
	if err == nil && receipt == "" && next != current {
		return "", fmt.Errorf("unrecognized FlyEnv hosts block; review the system hosts file")
	}
	return next, err
}

func (r siteHostsEdit) commit(s *hostsStore) (bool, error) {
	if len(r.Digest) != 64 || len(r.ResultDigest) != 64 || len(r.RequestID) != 48 {
		return false, fmt.Errorf("invalid hosts confirmation")
	}
	check := func(info os.FileInfo) error {
		meta := info.Sys().(*syscall.Stat_t)
		if strconv.FormatUint(uint64(meta.Dev), 10) != r.Device || strconv.FormatUint(meta.Ino, 10) != r.Inode {
			return fmt.Errorf("hosts identity changed")
		}
		if left := r.ExpiresAt - time.Now().UnixMilli(); left <= 0 || left > 90000 {
			return fmt.Errorf("hosts confirmation expired")
		}
		return nil
	}
	changed := false
	err := s.updateChecked(r.Digest, func(current string) (string, error) {
		var next string
		var err error
		switch {
		case r.Operation == "replace" && r.Content != nil && r.Entries == nil:
			next = *r.Content
		case r.Operation == "sync" && r.Content == nil && r.Entries != nil:
			next, err = mergeSiteHosts(current, *r.Entries)
		case r.Operation == "clear" && r.Content == nil && r.Entries == nil:
			next, err = mergeSiteHosts(current, "")
		default:
			return "", fmt.Errorf("invalid hosts operation")
		}
		if err != nil || digest(next) != r.ResultDigest {
			return "", fmt.Errorf("hosts preview changed")
		}
		changed = current != next
		return next, nil
	}, check)
	if err == nil {
		switch r.Operation {
		case "sync":
			s.siteEntries = *r.Entries
		case "clear":
			s.siteEntries = ""
		case "replace":
			if s.siteEntries != "" {
				preserved, e := mergeSiteHosts(*r.Content, s.siteEntries)
				if e != nil || preserved != *r.Content {
					s.siteEntries = ""
				}
			}
		}
	}
	return changed && err == nil, err
}

// Match the Rust preview exactly. Legacy clients retain their original RPC.
// Marker examples inside comments cannot establish ownership of a record.
func mergeSiteHosts(content, entries string) (string, error) {
	return mergeOwnedSiteHosts(content, entries, "")
}

const siteBegin, siteEnd = "#X-HOSTS-BEGIN#", "#X-HOSTS-END#"

func siteHostBlock(entries string) string {
	return siteBegin + "\n" + entries + "\n" + siteEnd
}

func mergeOwnedSiteHosts(content, entries, expected string) (string, error) {
	var out strings.Builder
	text := strings.TrimPrefix(content, "\uFEFF")
	out.WriteString(content[:len(content)-len(text)])
	block := ""
	if entries != "" {
		block = siteHostBlock(entries)
	}
	matched := false
	start, copied, offset := -1, 0, 0
	ambiguous := fmt.Errorf("ambiguous FlyEnv hosts markers; edit hosts manually")
	for line := range strings.SplitAfterSeq(text, "\n") {
		body := strings.TrimSuffix(strings.TrimSuffix(line, "\n"), "\r")
		switch body {
		case siteBegin:
			if start >= 0 {
				return "", ambiguous
			}
			start = offset
		case siteEnd:
			if start < 0 {
				return "", ambiguous
			}
			if expected != "" {
				if matched || digest(text[start:offset+len(siteEnd)]) != expected {
					return "", fmt.Errorf("FlyEnv hosts block was edited independently")
				}
				matched = true
			}
			out.WriteString(text[copied:start])
			if block != "" {
				out.WriteString(block)
				block = ""
				copied = offset + len(siteEnd)
			} else {
				copied = offset + len(line)
			}
			start = -1
		}
		offset += len(line)
	}
	if start >= 0 {
		return "", ambiguous
	}
	out.WriteString(text[copied:])
	if block != "" {
		if text != "" && !strings.HasSuffix(text, "\n") {
			out.WriteByte('\n')
		}
		out.WriteString(block)
		out.WriteByte('\n')
	}
	return out.String(), nil
}
