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
	Names                                          []string
	Enabled, IPv6, WriteHosts, Inspect, ClearHosts bool
}

type siteNetworkResult struct {
	siteDNSStatus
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
	if req.Root != p.DataRoot || req.Names == nil || (req.WriteHosts && req.ClearHosts) {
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
	if err != nil {
		out.Failure = err.Error()
	}
	if r.Inspect {
		return out, nil
	}
	if r.WriteHosts || (r.ClearHosts && store.siteEntries != "") {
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
				if store.siteEntries != "" {
					previous, err := mergeSiteHosts(current, store.siteEntries)
					if err != nil {
						return "", err
					}
					if previous != current {
						cleared, err := mergeSiteHosts(current, "")
						if err != nil {
							return "", err
						}
						if cleared != current {
							return "", fmt.Errorf("FlyEnv hosts block was edited independently")
						}
					}
				}
				next, err := mergeSiteHosts(current, entries)
				out.HostsChanged = err == nil && current != next
				return next, err
			})
			if e != nil {
				out.HostsChanged = false
			} else {
				store.siteEntries = entries
			}
		}
		if e != nil {
			out.Failure = strings.TrimSpace(out.Failure + "\n" + e.Error())
		}
	}
	if out.HostsChanged || status.Changed {
		if e := refresh(); e != nil {
			out.Warning = e.Error()
		}
	}
	return out, nil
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
	return changed && err == nil, err
}

// Match the Rust preview exactly. Legacy clients retain their original RPC.
// Marker examples inside comments cannot establish ownership of a record.
func mergeSiteHosts(content, entries string) (string, error) {
	const begin, end = "#X-HOSTS-BEGIN#", "#X-HOSTS-END#"
	var out strings.Builder
	text := strings.TrimPrefix(content, "\uFEFF")
	out.WriteString(content[:len(content)-len(text)])
	block := ""
	if entries != "" {
		block = begin + "\n" + entries + "\n" + end
	}
	start, copied, offset := -1, 0, 0
	ambiguous := fmt.Errorf("ambiguous FlyEnv hosts markers; edit hosts manually")
	for line := range strings.SplitAfterSeq(text, "\n") {
		body := strings.TrimSuffix(strings.TrimSuffix(line, "\n"), "\r")
		switch body {
		case begin:
			if start >= 0 {
				return "", ambiguous
			}
			start = offset
		case end:
			if start < 0 {
				return "", ambiguous
			}
			out.WriteString(text[copied:start])
			if block != "" {
				out.WriteString(block)
				block = ""
				copied = offset + len(end)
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
