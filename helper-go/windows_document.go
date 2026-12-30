package main

import (
	"encoding/binary"
	"os"
	"path/filepath"
	"strings"
	"unicode/utf16"
)

// The native document variant is scoped separately from the system hosts
// editor. Both caller and elevated peer derive the desktop user's data root.
func phpDocument(root, path, role string, write bool) (string, bool) {
	if root == "" || !filepath.IsAbs(path) || filepath.Clean(path) != path {
		return "", false
	}
	rel, err := filepath.Rel(filepath.Join(root, "app"), path)
	if err != nil || !filepath.IsLocal(rel) {
		return "", false
	}
	parts := strings.Split(rel, string(filepath.Separator))
	if len(parts) < 2 {
		return "", false
	}
	for _, part := range parts {
		if part == "" || strings.ContainsAny(part, ":\u0000/\\") || strings.HasSuffix(part, ".") || strings.HasSuffix(part, " ") {
			return "", false
		}
	}
	dir := filepath.Dir(path)
	switch role {
	case "php-ini":
		return dir, filepath.Base(path) == "php.ini"
	case "php-default":
		return dir, !write && filepath.Base(path) == "php.ini.default"
	case "php-error":
		return filepath.Dir(filepath.Dir(dir)), len(parts) >= 4 && filepath.Base(dir) == "log" && filepath.Base(filepath.Dir(dir)) == "var" && strings.EqualFold(filepath.Ext(path), ".log")
	default:
		return "", false
	}
}

// Accept exactly the directory layouts recognized by Windows discovery.
// The privileged caller also validates the full launcher path immediately
// before accepting it. A redirected bin folder cannot attest a sibling ini.
func phpInstalled(dir string, validate func(string) error) bool {
	for _, folder := range []string{dir, filepath.Join(dir, "bin"), filepath.Join(dir, "sbin")} {
		meta, err := os.Lstat(folder)
		if err != nil || !meta.IsDir() {
			continue
		}
		launcher := filepath.Join(folder, "php-cgi.exe")
		file, err := os.Lstat(launcher)
		if err == nil && file.Mode().IsRegular() && validate(launcher) == nil {
			return true
		}
	}
	return false
}

// With an explicit launcher, prove the exact discovery relationship. Never
// recursively search a user directory on the privileged side.
func phpSelectedLauncher(dir, relative string, validate func(string) error) bool {
	if !filepath.IsLocal(relative) || filepath.Clean(relative) != relative || strings.ContainsAny(relative, ":\x00") {
		return false
	}
	parts := strings.Split(relative, string(filepath.Separator))
	if !strings.EqualFold(parts[len(parts)-1], "php-cgi.exe") || (len(parts) > 1 && parts[0] != "bin" && parts[0] != "sbin") {
		return false
	}
	folder := dir
	for i, part := range parts[:len(parts)-1] {
		if i > 0 && (part == "bin" || part == "sbin") || strings.HasSuffix(part, ".") || strings.HasSuffix(part, " ") {
			return false
		}
		folder = filepath.Join(folder, part)
		info, err := os.Lstat(folder)
		if err != nil || !info.IsDir() {
			return false
		}
	}
	exe := filepath.Join(dir, relative)
	info, err := os.Lstat(exe)
	return err == nil && info.Mode().IsRegular() && validate(exe) == nil
}

// The original user's installed data directory remains the only authority.
// An image generation grants neither directory creation nor batch access.
func pickedDocument(root, path, role string, write bool) bool {
	if root == "" || !filepath.IsAbs(path) || filepath.Clean(path) != path {
		return false
	}
	rel, err := filepath.Rel(root, path)
	if err != nil || rel == "." || !filepath.IsLocal(rel) {
		return false
	}
	parts := strings.Split(rel, string(filepath.Separator))
	for _, part := range parts {
		if part == "" || strings.ContainsAny(part, ":\x00/\\?*<>|\"") || strings.HasSuffix(part, ".") || strings.HasSuffix(part, " ") {
			return false
		}
		for _, c := range part {
			if c < 32 || c == 127 {
				return false
			}
		}
	}
	if !write {
		return role == "selected-text"
	}
	if role != "selected-image" || strings.EqualFold(parts[0], "tools") {
		return false
	}
	switch strings.ToLower(filepath.Ext(path)) {
	case ".jpg", ".jpeg", ".png", ".gif", ".tiff", ".webp", ".heif", ".avif":
		return true
	}
	return false
}

func previewHeader(path string, b []byte) bool {
	if len(b) < 12 {
		return false
	}
	switch strings.ToLower(filepath.Ext(path)) {
	case ".jpg", ".jpeg":
		return b[0] == 0xff && b[1] == 0xd8 && b[2] == 0xff
	case ".png":
		return string(b[:8]) == "\x89PNG\r\n\x1a\n"
	case ".gif":
		return string(b[:6]) == "GIF87a" || string(b[:6]) == "GIF89a"
	case ".webp":
		return string(b[:4]) == "RIFF" && string(b[8:12]) == "WEBP"
	case ".tiff":
		return string(b[:4]) == "II*\x00" || string(b[:4]) == "MM\x00*"
	case ".heif", ".avif":
		if string(b[4:8]) != "ftyp" {
			return false
		}
		switch string(b[8:12]) {
		case "avif", "avis":
			return strings.EqualFold(filepath.Ext(path), ".avif")
		case "heic", "heix", "mif1", "msf1":
			return strings.EqualFold(filepath.Ext(path), ".heif")
		}
	}
	return false
}

// FILE_RENAME_INFO. Both ReplaceIfExists and the aligned RootDirectory
// handle remain zero. FileNameLength counts bytes without the terminator.
func previewRenameInfo(path string, word int) []byte {
	name := utf16.Encode([]rune(path))
	start := word*2 + 4
	info := make([]byte, start+2*(len(name)+1))
	binary.LittleEndian.PutUint32(info[start-4:start], uint32(len(name)*2))
	for i, v := range name {
		binary.LittleEndian.PutUint16(info[start+2*i:], v)
	}
	return info
}
