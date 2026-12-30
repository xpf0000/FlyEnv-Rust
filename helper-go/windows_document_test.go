package main

import (
	"bytes"
	"encoding/binary"
	"errors"
	"os"
	"path/filepath"
	"testing"
	"unicode/utf16"
)

func TestManagedPHPDocumentShape(t *testing.T) {
	root := t.TempDir()
	dir := filepath.Join(root, "app", "php", "8.4")
	for _, test := range []struct {
		path, role string
		write, ok  bool
	}{
		{"php.ini", "php-ini", true, true},
		{"php.ini.default", "php-default", false, true},
		{"php.ini.default", "php-default", true, false},
		{"php-cgi.exe", "php-ini", true, false},
		{"php.ini", "hosts", false, false},
		{"var/log/php.log", "php-error", true, true},
		{"var/log/php.ini", "php-error", true, false},
		{"log/php.log", "php-error", true, false},
		{"var/log/php.log:bad.log", "php-error", true, false},
		{"../../../app-old/php.ini", "php-ini", true, false},
		{"../../../credentials/php.ini", "php-ini", false, false},
		{"../../../app/php.ini", "php-ini", false, false},
	} {
		path := filepath.Join(dir, test.path)
		actual, ok := phpDocument(root, path, test.role, test.write)
		if ok != test.ok || ok && actual != dir {
			t.Errorf("%+v: %s, %v", test, actual, ok)
		}
	}
}

func TestScopedCGILauncher(t *testing.T) {
	dir := t.TempDir()
	for _, part := range []string{"other", "bin", "sbin", ""} {
		folder := filepath.Join(dir, part)
		if err := os.MkdirAll(folder, 0700); err != nil {
			t.Fatal(err)
		}
		exe := filepath.Join(folder, "php-cgi.exe")
		if err := os.WriteFile(exe, nil, 0600); err != nil {
			t.Fatal(err)
		}
		if phpInstalled(dir, func(path string) error { return errors.New("denied") }) {
			t.Fatal("path validation ignored")
		}
		ok := phpInstalled(dir, func(path string) error {
			if path != exe {
				t.Fatal(path)
			}
			return nil
		})
		if ok != (part != "other") {
			t.Fatal(part)
		}
		if err := os.Remove(exe); err != nil {
			t.Fatal(err)
		}
	}
}

func TestSelectedCGILauncher(t *testing.T) {
	dir := t.TempDir()
	for _, prefix := range []string{"other", "other/bin", "bin/other/bin", "bin/x64", "sbin/extra/threaded", "bin", ""} {
		folder := filepath.Join(dir, filepath.FromSlash(prefix))
		if err := os.MkdirAll(folder, 0700); err != nil {
			t.Fatal(err)
		}
		exe := filepath.Join(folder, "php-cgi.exe")
		if err := os.WriteFile(exe, nil, 0600); err != nil {
			t.Fatal(err)
		}
		rel, err := filepath.Rel(dir, exe)
		if err != nil {
			t.Fatal(err)
		}
		if phpSelectedLauncher(dir, rel, func(string) error { return errors.New("blocked") }) {
			t.Fatal("path guard skipped")
		}
		allowed := func(path string) error {
			if path != exe {
				t.Fatal(path)
			}
			return nil
		}
		want := prefix != "other" && prefix != "other/bin" && prefix != "bin/other/bin"
		if phpSelectedLauncher(dir, rel, allowed) != want {
			t.Fatal(prefix)
		}
		for _, bad := range []string{exe, rel + ":x", ".." + string(filepath.Separator) + rel, "bin" + string(filepath.Separator) + ".." + string(filepath.Separator) + rel} {
			if phpSelectedLauncher(dir, bad, allowed) {
				t.Fatal(bad)
			}
		}
	}
}

func TestNativePickerFileRolesAndImageHeader(t *testing.T) {
	root := t.TempDir()
	cases := []struct {
		path        string
		text, image bool
	}{
		{"config.ini", true, false}, {"tools/a.ini", true, false}, {"../escape/config.ini", false, false}, {"Tools/preview.jpg", true, false},
		{"app/preview.JPEG", true, true}, {"app/preview.jpg:other", false, false}, {"../../a.png", false, false}, {"app/not.exe", true, false},
	}
	for _, item := range cases {
		path := filepath.Join(root, filepath.FromSlash(item.path))
		if pickedDocument(root, path, "selected-text", false) != item.text || pickedDocument(root, path, "selected-image", true) != item.image ||
			pickedDocument(root, path, "selected-text", true) || pickedDocument(root, path, "selected-image", false) {
			t.Fatal(item.path)
		}
	}
	for ext, sig := range map[string]string{"jpg": "\xff\xd8\xff", "jpeg": "\xff\xd8\xff", "png": "\x89PNG\r\n\x1a\n", "gif": "GIF89a", "avif": "xxxxftypavif", "webp": "RIFF1234WEBP", "heif": "xxxxftypmif1", "tiff": "II*\x00"} {
		data := []byte(sig + "abcdefghijkl")
		if !previewHeader("file."+ext, data) || previewHeader("file.exe", data) || previewHeader("file."+ext, []byte("wrong format")) {
			t.Fatal(ext)
		}
	}
}

func TestPreviewPublishNeverReplacesTheNewOwnerOfAPath(t *testing.T) {
	path := "C:\\应用\\预览-📷.png"
	for _, word := range []int{4, 8} {
		plan := previewRenameInfo(path, word)
		offset := word * 2
		if !bytes.Equal(plan[:offset], make([]byte, offset)) {
			t.Fatal("replacement or alternate directory enabled")
		}
		n := int(binary.LittleEndian.Uint32(plan[offset:]))
		name := plan[offset+4:]
		if len(name) != n+2 || name[n] != 0 || name[n+1] != 0 {
			t.Fatal("incorrect file rename buffer length")
		}
		units := make([]uint16, n/2)
		for i := range units {
			units[i] = binary.LittleEndian.Uint16(name[2*i:])
		}
		if string(utf16.Decode(units)) != path {
			t.Fatal("preview path changed")
		}
	}
}

func TestTomcatDocumentScope(t *testing.T) {
	root := t.TempDir()
	for _, tc := range []struct {
		rel, role   string
		write, want bool
	}{
		{"profiles/tomcat10/conf/server.xml", "tomcat-xml", true, true},
		{"profiles/tomcat8/conf/web.xml", "tomcat-xml", false, true},
		{"profiles/tomcat10/conf/server.xml.default", "tomcat-default", false, true},
		{"profiles/tomcat10/conf/web.xml.default", "tomcat-default", true, false},
		{"profiles/tomcat10/conf/server.xml.default", "tomcat-xml", true, false},
		{"profiles/tomcat10/conf/context.xml", "tomcat-xml", true, false},
		{"profiles/tomcat10/conf/server.xml:ads", "tomcat-xml", true, false},
		{"profiles/tomcat10x/conf/server.xml", "tomcat-xml", false, false},
		{"profiles/tomcat10/logs/catalina.2024-02-29.log", "tomcat-console", true, true},
		{"profiles/tomcat10/logs/catalina.2025-02-29.log", "tomcat-console", true, false},
		{"profiles/tomcat10/logs/catalina.out", "tomcat-console", false, false},
		{"site-logs/123/a-b.test-tomcat_access_log.log", "tomcat-site-log", false, true},
		{"site-logs/123/a.test-tomcat_access_log.2026-12-28.log", "tomcat-site-log", true, true},
		{"site-logs/123/a.test-tomcat_access_log.2026-12-28.log", "tomcat-console", true, false},
		{"site-logs/123/a.test-tomcat_access_log.2026-13-28.log", "tomcat-site-log", true, false},
		{"site-logs/123/a.test-tomcat_access_log.log ", "tomcat-site-log", true, false},
		{"site-logs/custom/a.test-tomcat_access_log.log", "tomcat-site-log", false, false},
		{"site-logs/123/a.test-tomcat_access_log.log.exe", "tomcat-site-log", true, false},
		{"../profiles/tomcat10/conf/server.xml", "tomcat-xml", true, false},
	} {
		file := filepath.Join(root, "tomcat", tc.rel)
		if tomcatDocument(root, file, tc.role, tc.write) != tc.want {
			t.Errorf("wrong decision for %+v", tc)
		}
		if tomcatDocument(filepath.Join(root, "other"), file, tc.role, tc.write) {
			t.Errorf("foreign root accepted for %+v", tc)
		}
	}
}
