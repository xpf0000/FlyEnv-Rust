//go:build windows

package main

import (
	"bytes"
	"crypto/sha256"
	"encoding/base64"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"strings"
	"unicode/utf8"

	"golang.org/x/sys/windows"
	"helper-go/utils"
)

// Windows retains its original tools.readFileByRoot and writeFileByRoot
// methods. The two/three-argument hosts variants have a fixed path. Compare
// the identity and digest while holding the same deny-write/delete handle.
func checkedWindowsHosts(args []interface{}, write bool) (string, error) {
	directory, err := windows.GetSystemDirectory()
	if err != nil {
		return "", err
	}
	path := filepath.Join(directory, "drivers", "etc", "hosts")
	if len(args) != 2 && !write || len(args) != 3 && write || args[0] != path {
		return "", fmt.Errorf("invalid Windows hosts target")
	}
	if !write && args[1] != "hosts-v1" {
		return "", fmt.Errorf("invalid Windows hosts read")
	}
	return checkedWindowsFile(path, "hosts", args[1:], write)
}

func checkedWindowsDocument(args []interface{}, write bool, pid int) (string, error) {
	count := 3
	if write {
		count++
	}
	if len(args) != count && len(args) != count+1 {
		return "", fmt.Errorf("invalid document request")
	}
	root, err := windowsDataDirectory(pid)
	if err != nil {
		return "", err
	}
	path, ok := args[0].(string)
	role, valid := args[1].(string)
	if ok && valid && strings.HasPrefix(role, "tomcat-") {
		if len(args) != count || !tomcatDocument(root, path, role, write) || (!write && args[2] != "tomcat-v1") {
			return "", fmt.Errorf("invalid Tomcat file request")
		}
		return checkedWindowsFile(path, role, args[2:], write)
	}
	dir, permitted := phpDocument(root, path, role, write)
	if !ok || !valid || !permitted || (!write && args[2] != "php-v1") {
		return "", fmt.Errorf("invalid PHP file request")
	}
	if len(args) == count+1 {
		selected, ok := args[count].(string)
		if !ok || !phpSelectedLauncher(dir, selected, utils.ValidatePathForRead) {
			return "", fmt.Errorf("invalid selected PHP program")
		}
		args = args[:count]
	} else if !phpInstalled(dir, utils.ValidatePathForRead) {
		return "", fmt.Errorf("missing verified PHP installation")
	}
	return checkedWindowsFile(path, role, args[2:], write)
}

func checkedWindowsFile(path, role string, args []interface{}, write bool) (string, error) {
	access := uint32(windows.GENERIC_READ)
	if write {
		if err := utils.ValidatePathForWrite(path); err != nil {
			return "", err
		}
		access |= windows.GENERIC_WRITE
	} else if err := utils.ValidatePathForRead(path); err != nil {
		return "", err
	}
	target, err := windows.UTF16PtrFromString(path)
	if err != nil {
		return "", err
	}
	handle, err := windows.CreateFile(target, access, windows.FILE_SHARE_READ, nil, windows.OPEN_EXISTING, windows.FILE_FLAG_OPEN_REPARSE_POINT, 0)
	if err != nil {
		return "", err
	}
	f := os.NewFile(uintptr(handle), path)
	defer f.Close()
	info, err := checkedWindowsIdentity(handle, path, false)
	if err != nil {
		return "", err
	}
	limit := 1024 * 1024
	if role == "selected-text" {
		limit = 5 * 1024 * 1024
	}
	if role == "selected-image" {
		limit = 6 * 1024 * 1024
	}
	selected := role == "selected-text" || role == "selected-image"
	id := fmt.Sprintf("%08x%08x%08x", info.VolumeSerialNumber, info.FileIndexHigh, info.FileIndexLow)
	if selected {
		stamp := fmt.Sprintf("%s.%08x%08x%08x%08x", id, info.LastWriteTime.HighDateTime, info.LastWriteTime.LowDateTime, info.FileSizeHigh, info.FileSizeLow)
		if args[len(args)-1] != stamp {
			return "", fmt.Errorf("selected file changed")
		}
	}
	valid := func(b []byte) bool {
		return len(b) <= limit && (role != "hosts" || (utf8.Valid(b) && bytes.IndexByte(b, 0) < 0))
	}
	original, err := io.ReadAll(io.LimitReader(f, int64(limit+1)))
	if err != nil || !valid(original) {
		return "", fmt.Errorf("invalid Windows file snapshot")
	}
	if !write {
		return id + "." + base64.StdEncoding.EncodeToString(original), nil
	}
	next, ok := args[0].(string)
	if role != "hosts" {
		data, e := base64.StdEncoding.Strict().DecodeString(next)
		if e != nil || base64.StdEncoding.EncodeToString(data) != next || (role == "php-error" || role == "tomcat-console" || role == "tomcat-site-log") && len(data) > 0 {
			return "", fmt.Errorf("invalid managed file content")
		}
		next = string(data)
	}
	if !ok || !valid([]byte(next)) || (!selected && args[1] != fmt.Sprintf("%s.%x", id, sha256.Sum256(original))) || (role == "selected-image" && !previewHeader(path, []byte(next))) {
		return "", fmt.Errorf("Windows file changed since preview")
	}
	if next == string(original) {
		return "unchanged", nil
	}
	apply := func(data []byte) error {
		if _, e := f.Seek(0, io.SeekStart); e != nil {
			return e
		}
		if _, e := f.Write(data); e != nil {
			return e
		}
		if e := f.Truncate(int64(len(data))); e != nil {
			return e
		}
		return f.Sync()
	}
	if err = apply([]byte(next)); err != nil {
		if restore := apply(original); restore != nil {
			return "", fmt.Errorf("Windows file write and restore failed: %v, %v", err, restore)
		}
		return "", err
	}
	return "changed", nil
}

// Compare the final name and type on the very handle that will be used.
func checkedWindowsIdentity(handle windows.Handle, path string, directory bool) (windows.ByHandleFileInformation, error) {
	var info windows.ByHandleFileInformation
	if err := windows.GetFileInformationByHandle(handle, &info); err != nil {
		return info, err
	}
	var final [32768]uint16
	n, err := windows.GetFinalPathNameByHandle(handle, &final[0], uint32(len(final)), 0)
	if err != nil || n == 0 || n >= uint32(len(final)) || !strings.EqualFold(windows.UTF16ToString(final[:n]), `\\?\`+path) || info.FileAttributes&windows.FILE_ATTRIBUTE_REPARSE_POINT != 0 || (info.FileAttributes&windows.FILE_ATTRIBUTE_DIRECTORY != 0) != directory || (!directory && info.NumberOfLinks != 1) {
		return info, fmt.Errorf("Windows file is redirected or linked")
	}
	return info, nil
}
