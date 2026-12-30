//go:build darwin

package main

import (
	"fmt"
	"sort"
	"strings"
)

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

func dispatchSiteOperation(method string, arg any, p darwinPolicy) (any, error) {
	siteMutation.Lock()
	defer siteMutation.Unlock()
	if method == "commitSiteHosts" {
		return commitSiteHosts(arg, p.DataRoot, darwinHosts)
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
