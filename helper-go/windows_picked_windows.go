//go:build windows

package main

import (
	"crypto/rand"
	"encoding/base64"
	"fmt"
	"golang.org/x/sys/windows"
	"helper-go/utils"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

func checkedPickedDocument(args []interface{}, image bool, pid int) (string, error) {
	if (!image && len(args) != 3) || (image && len(args) != 4) {
		return "", fmt.Errorf("invalid selected file")
	}
	root, err := windowsDataDirectory(pid)
	if err != nil {
		return "", err
	}
	path, ok := args[0].(string)
	role, valid := args[1].(string)
	if !ok || !valid || !pickedDocument(root, path, role, image) {
		return "", fmt.Errorf("invalid selected file")
	}
	if !image {
		return checkedWindowsFile(path, role, args[2:], false)
	}
	stamp, ok := args[3].(string)
	if !ok || !strings.HasPrefix(stamp, "create.") {
		return checkedWindowsFile(path, role, args[2:], image)
	}
	encoded, ok := args[2].(string)
	data, err := base64.StdEncoding.Strict().DecodeString(encoded)
	if !ok || err != nil || base64.StdEncoding.EncodeToString(data) != encoded || !previewHeader(path, data) {
		return "", fmt.Errorf("invalid image preview")
	}
	if err = utils.ValidatePathForWrite(path); err != nil {
		return "", err
	}

	return publishPreview(path, stamp, data)
}

// Keep the checked parent open without delete sharing through publication.
// Never delete or rename by a second lookup of the temporary name.
func publishPreview(path, stamp string, data []byte) (string, error) {
	dir := filepath.Dir(path)
	folder, err := windows.UTF16PtrFromString(dir)
	if err != nil {
		return "", err
	}
	parent, err := windows.CreateFile(folder, windows.FILE_READ_ATTRIBUTES,
		windows.FILE_SHARE_READ|windows.FILE_SHARE_WRITE, nil, windows.OPEN_EXISTING,
		windows.FILE_FLAG_BACKUP_SEMANTICS|windows.FILE_FLAG_OPEN_REPARSE_POINT, 0)
	if err != nil {
		return "", err
	}
	defer windows.CloseHandle(parent)
	checkParent := func() error {
		info, err := checkedWindowsIdentity(parent, dir, true)
		if err != nil {
			return err
		}
		if fmt.Sprintf("create.%08x%08x%08x", info.VolumeSerialNumber, info.FileIndexHigh, info.FileIndexLow) != stamp {
			return fmt.Errorf("selected directory changed")
		}
		return nil
	}
	if err := checkParent(); err != nil {
		return "", err
	}
	var nonce [16]byte
	if _, err = rand.Read(nonce[:]); err != nil {
		return "", err
	}
	name := filepath.Join(dir, fmt.Sprintf(".flyenv-preview-%x", nonce))
	tmp, err := windows.UTF16PtrFromString(name)
	if err != nil {
		return "", err
	}
	handle, err := windows.CreateFile(tmp, windows.GENERIC_READ|windows.GENERIC_WRITE|windows.DELETE, 0, nil,
		windows.CREATE_NEW, windows.FILE_FLAG_OPEN_REPARSE_POINT, 0)
	if err != nil {
		return "", err
	}
	temp := os.NewFile(uintptr(handle), name)
	published := false
	defer func() {
		if !published {
			discard := [4]byte{1}
			_ = windows.SetFileInformationByHandle(handle, windows.FileDispositionInfo, &discard[0], uint32(len(discard)))
		}
		temp.Close()
	}()
	if _, err = checkedWindowsIdentity(handle, name, false); err != nil {
		return "", err
	}
	if _, err = temp.Write(data); err != nil {
		return "", err
	}
	if err = temp.Sync(); err != nil {
		return "", err
	}
	if err = checkParent(); err != nil {
		return "", err
	}
	if _, err = checkedWindowsIdentity(handle, name, false); err != nil {
		return "", err
	}
	if err = utils.ValidatePathForWrite(path); err != nil {
		return "", err
	}
	buf := previewRenameInfo(path, strconv.IntSize/8)
	if err = windows.SetFileInformationByHandle(handle, windows.FileRenameInfo, &buf[0], uint32(len(buf))); err != nil {
		return "", err
	}
	published = true
	return "changed", nil
}
