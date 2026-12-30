//go:build linux || darwin

package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"time"
)

var siteMutation sync.Mutex

type siteHostsEdit struct {
	Root, Device, Inode, Digest, ResultDigest, RequestID, Operation string
	Entries, Content                                                *string
	ExpiresAt                                                       int64
}

// The signed Helper must check root, file identity, preview and expiration
// through publication on both platforms. Callers hold siteMutation.
func commitSiteHosts(arg any, root string, store *hostsStore) (bool, error) {
	var edit siteHostsEdit
	if err := decodeUnix(arg, &edit); err != nil {
		return false, err
	}
	if edit.Root != root {
		return false, fmt.Errorf("site data root mismatch")
	}
	return edit.commit(store)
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
