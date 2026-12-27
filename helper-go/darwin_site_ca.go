//go:build darwin

package main

import (
	"bytes"
	"crypto/x509"
	"encoding/pem"
	"fmt"
	"os"
	"path/filepath"
	"syscall"
	"time"
)

// The old SSL RPCs only know server/CA. The native site owner has a separate
// root, which may coexist with identically named certificates in the keychain.
// No path, certificate bytes or tool arguments come from the caller.
func trustSiteAuthority(args []any, policy darwinPolicy, snapshotDir string, install func(string) error) error {
	if len(args) != 1 {
		return fmt.Errorf("expected a site CA fingerprint")
	}
	expected, ok := args[0].(string)
	if !ok || len(expected) != 64 {
		return fmt.Errorf("expected a SHA-256 fingerprint")
	}
	unixCAMutex.Lock()
	defer unixCAMutex.Unlock()
	file, err := openRegularFile(filepath.Join(policy.DataRoot, "hosts", "certificates", "authority", unixCAFile), unixCALimit)
	if err != nil {
		return err
	}
	defer file.Close()
	stat, err := file.Stat()
	if err != nil || int(stat.Sys().(*syscall.Stat_t).Uid) != policy.UID {
		return fmt.Errorf("expected site CA owned by the enrolled user")
	}
	data, err := readBoundedFile(file, unixCALimit)
	if err != nil {
		return err
	}
	pemBytes, err := checkedSiteCA(data, expected)
	if err != nil {
		return err
	}
	snapshot, err := writeCASnapshot(snapshotDir, pemBytes)
	if err != nil {
		return err
	}
	defer os.Remove(snapshot)
	return install(snapshot)
}

func checkedSiteCA(data []byte, expected string) ([]byte, error) {
	data = bytes.TrimSpace(data)
	block, rest := pem.Decode(data)
	if !bytes.HasPrefix(data, []byte("-----BEGIN CERTIFICATE-----")) ||
		bytes.Count(data, []byte("-----BEGIN ")) != 1 ||
		block == nil || block.Type != "CERTIFICATE" || len(block.Headers) != 0 || len(bytes.TrimSpace(rest)) != 0 ||
		digest(string(block.Bytes)) != expected {
		return nil, fmt.Errorf("expected the selected single site CA")
	}
	cert, err := x509.ParseCertificate(block.Bytes)
	now := time.Now()
	if err != nil || !cert.IsCA || !cert.BasicConstraintsValid || cert.Subject.CommonName != unixCAName ||
		!cert.MaxPathLenZero || cert.KeyUsage&x509.KeyUsageCertSign == 0 ||
		now.Before(cert.NotBefore) || !now.Before(cert.NotAfter) ||
		!bytes.Equal(cert.RawIssuer, cert.RawSubject) || cert.CheckSignatureFrom(cert) != nil {
		return nil, fmt.Errorf("expected the current self-signed FlyEnv site CA")
	}
	// Only the validated public DER goes to security, never raw file contents.
	return pem.EncodeToMemory(&pem.Block{Type: "CERTIFICATE", Bytes: cert.Raw}), nil
}
