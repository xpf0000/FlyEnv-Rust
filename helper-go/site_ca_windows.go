//go:build windows

package main

import (
	"crypto/sha256"
	"encoding/pem"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"sync"
	"syscall"
	"unsafe"

	"golang.org/x/sys/windows"
)

var siteCAMutex sync.Mutex

// Resolve LocalAppData from the verified named-pipe client token. SYSTEM's
// environment does not identify the desktop user. Recheck the SID after
// opening the process in case it exited between authentication and dispatch.
func windowsDataDirectory(pid int) (string, error) {
	if pid <= 0 || uint64(pid) > uint64(^uint32(0)) {
		return "", fmt.Errorf("invalid client PID")
	}
	process, err := windows.OpenProcess(windows.PROCESS_QUERY_LIMITED_INFORMATION, false, uint32(pid))
	if err != nil {
		return "", err
	}
	defer windows.CloseHandle(process)
	var token windows.Token
	if err = windows.OpenProcessToken(process, windows.TOKEN_QUERY|windows.TOKEN_DUPLICATE, &token); err != nil {
		return "", err
	}
	defer token.Close()
	user, err := token.GetTokenUser()
	if err != nil || user.User.Sid.String() != runtimeConfig.ExpectedUserSID {
		return "", fmt.Errorf("invalid desktop client")
	}
	local, err := token.KnownFolderPath(windows.FOLDERID_LocalAppData, 0)
	if err != nil || !filepath.IsAbs(local) || strings.HasPrefix(local, `\\`) {
		return "", fmt.Errorf("invalid user data directory")
	}
	return filepath.Join(local, "FlyEnv-Native-PoC"), nil
}

func windowsSiteDirectory(pid int) (string, error) {
	root, err := windowsDataDirectory(pid)
	if err != nil {
		return "", err
	}
	return filepath.Join(root, "hosts", "certificates", "authority"), nil
}

func windowsSiteDER(directory, fingerprint string) ([]byte, error) {
	path := filepath.Join(directory, siteCACommonName+".crt")
	p, err := windows.UTF16PtrFromString(path)
	if err != nil {
		return nil, err
	}
	h, err := windows.CreateFile(p, windows.GENERIC_READ, windows.FILE_SHARE_READ, nil, windows.OPEN_EXISTING, windows.FILE_FLAG_OPEN_REPARSE_POINT, 0)
	if err != nil {
		return nil, err
	}
	f := os.NewFile(uintptr(h), path)
	defer f.Close()
	var info windows.ByHandleFileInformation
	if err = windows.GetFileInformationByHandle(h, &info); err != nil {
		return nil, err
	}
	var final [32768]uint16
	n, err := windows.GetFinalPathNameByHandle(h, &final[0], uint32(len(final)), 0)
	if err != nil || n == 0 || n >= uint32(len(final)) || !strings.EqualFold(windows.UTF16ToString(final[:n]), `\\?\`+path) ||
		info.NumberOfLinks != 1 || info.FileAttributes&(windows.FILE_ATTRIBUTE_DIRECTORY|windows.FILE_ATTRIBUTE_REPARSE_POINT) != 0 {
		return nil, fmt.Errorf("invalid site certificate file")
	}
	const limit = 256 * 1024
	data, err := io.ReadAll(io.LimitReader(f, limit+1))
	if err != nil || len(data) > limit {
		return nil, fmt.Errorf("expected bounded public site certificate")
	}
	checked, err := checkedSiteCA(data, fingerprint)
	if err != nil {
		return nil, err
	}
	block, _ := pem.Decode(checked)
	return block.Bytes, nil
}

func windowsSiteAuthority(req TaskItem) (bool, error) {
	install := req.Function == "sslAddTrustedCert"
	name := siteCACommonName
	if install {
		name += ".crt"
	}
	if (!install && req.Function != "sslFindCertificate") || len(req.Args) != 3 || req.Args[1] != name {
		return false, fmt.Errorf("invalid site certificate request")
	}
	directory, err := windowsSiteDirectory(req.ClientPid)
	path, ok := req.Args[0].(string)
	if err != nil || !ok || !strings.EqualFold(directory, path) {
		return false, fmt.Errorf("unexpected site certificate directory")
	}
	expected, ok := req.Args[2].(string)
	if !ok || len(expected) != 64 {
		return false, fmt.Errorf("invalid certificate fingerprint")
	}
	siteCAMutex.Lock()
	defer siteCAMutex.Unlock()
	options := uint32(windows.CERT_SYSTEM_STORE_LOCAL_MACHINE | windows.CERT_STORE_OPEN_EXISTING_FLAG)
	if !install {
		options |= windows.CERT_STORE_READONLY_FLAG
	}
	rootName, _ := windows.UTF16PtrFromString("ROOT")
	store, err := windows.CertOpenStore(windows.CERT_STORE_PROV_SYSTEM_W, 0, 0, options, uintptr(unsafe.Pointer(rootName)))
	runtime.KeepAlive(rootName)
	if err != nil {
		return false, err
	}
	defer windows.CertCloseStore(store, 0)
	// No certificate file is required to query the store. A query error
	// must never be interpreted as a missing certificate.
	var current *windows.CertContext
	for {
		current, err = windows.CertEnumCertificatesInStore(store, current)
		if errors.Is(err, syscall.Errno(windows.CRYPT_E_NOT_FOUND)) {
			break
		}
		if err != nil {
			return false, err
		}
		if current == nil {
			return false, fmt.Errorf("invalid certificate store response")
		}
		encoded := unsafe.Slice(current.EncodedCert, current.Length)
		if fmt.Sprintf("%x", sha256.Sum256(encoded)) == expected {
			windows.CertFreeCertificateContext(current)
			return true, nil
		}
	}
	if !install {
		return false, nil
	}
	der, err := windowsSiteDER(directory, expected)
	if err != nil {
		return false, err
	}
	ctx, err := windows.CertCreateCertificateContext(windows.X509_ASN_ENCODING, &der[0], uint32(len(der)))
	if err != nil {
		return false, err
	}
	defer windows.CertFreeCertificateContext(ctx)
	// Import the exact validated public snapshot. Never reopen the caller's
	// path through certutil after validation or import any private material.
	if err = windows.CertAddCertificateContextToStore(store, ctx, windows.CERT_STORE_ADD_USE_EXISTING, nil); err != nil {
		return false, err
	}
	return true, nil
}
