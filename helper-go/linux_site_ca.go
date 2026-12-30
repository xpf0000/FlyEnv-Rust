//go:build linux

package main

import (
	"crypto/x509"
	"encoding/hex"
	"encoding/pem"
	"fmt"
	"os"
	"path/filepath"
)

// Same SSL operations as server/CA, with a pinned native site identity. The
// extra argument cannot select a different certificate directory or filename.
func dispatchLinuxSiteCA(info TaskItem, p unixPolicy, snapshots string) (interface{}, error) {
	if len(info.Args) != 3 || info.Args[0] != filepath.Join(p.DataRoot, "hosts", "certificates", "authority") {
		return nil, fmt.Errorf("expected the enrolled site CA directory")
	}
	fingerprint, ok := info.Args[2].(string)
	fingerprintBytes, err := hex.DecodeString(fingerprint)
	if !ok || err != nil || len(fingerprintBytes) != 32 || hex.EncodeToString(fingerprintBytes) != fingerprint {
		return nil, fmt.Errorf("expected a SHA-256 site CA fingerprint")
	}
	switch info.Function {
	case "sslFindCertificate":
		if info.Args[1] != unixCAName {
			return nil, fmt.Errorf("expected the fixed site CA name")
		}
		unixCAMutex.Lock()
		defer unixCAMutex.Unlock()
		found, err := findSelectedLinuxCA(fingerprint)
		if err != nil {
			return nil, err
		}
		name := ""
		if found {
			name = unixCAName
		}
		return map[string]string{"stdout": name, "stderr": ""}, nil
	case "sslAddTrustedCert":
		if info.Args[1] != unixCAFile {
			return nil, fmt.Errorf("expected the fixed site CA file")
		}
		err := trustSiteAuthority(info.Args[2:], p, snapshots, func(snapshot string) error {
			found, err := findSelectedLinuxCA(fingerprint)
			if err != nil || found {
				return err
			}
			dir, tool := linuxCAPaths()
			if err = checkLinuxAnchor(dir, fingerprint); err != nil {
				return err
			}
			return installLinuxCA(snapshot, dir, tool)
		})
		if err != nil {
			return nil, err
		}
		return true, nil
	}
	return nil, fmt.Errorf("unsupported site CA operation")
}

func findSelectedLinuxCA(fp string) (bool, error) {
	seen := false
	found, err := findLinuxCA(func(data []byte) bool {
		for len(data) > 0 {
			block, rest := pem.Decode(data)
			if block == nil {
				break
			}
			data = rest
			if block.Type != "CERTIFICATE" {
				continue
			}
			if digest(string(block.Bytes)) == fp {
				return true
			}
			if cert, err := x509.ParseCertificate(block.Bytes); err == nil && cert.Subject.CommonName == unixCAName {
				seen = true
			}
		}
		return false
	})
	if err == nil && !found && seen {
		return false, fmt.Errorf("another FlyEnv root is already trusted")
	}
	return found, err
}

// A previous update may have copied this exact public anchor but failed to
// rebuild the trust bundle. Such an update is retryable. Never replace another.
func checkLinuxAnchor(dir, fp string) error {
	f, err := openRegularFile(filepath.Join(dir, unixCAFile), unixCALimit)
	if os.IsNotExist(err) {
		return nil
	}
	if err != nil {
		return err
	}
	defer f.Close()
	data, err := readBoundedFile(f, unixCALimit)
	if err != nil {
		return err
	}
	_, err = checkedSiteCA(data, fp)
	return err
}
