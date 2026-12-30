package main

import (
	"bytes"
	"crypto/sha256"
	"crypto/x509"
	"encoding/pem"
	"fmt"
	"time"
)

const siteCACommonName = "FlyEnv-Root-CA"

// Native site trust is bound to one expiring self-signed root, not a
// caller-selected path. All platforms validate identical public bytes.
func checkedSiteCA(data []byte, expected string) ([]byte, error) {
	data = bytes.TrimSpace(data)
	block, rest := pem.Decode(data)
	if !bytes.HasPrefix(data, []byte("-----BEGIN CERTIFICATE-----")) ||
		bytes.Count(data, []byte("-----BEGIN ")) != 1 ||
		block == nil || block.Type != "CERTIFICATE" || len(block.Headers) != 0 || len(bytes.TrimSpace(rest)) != 0 ||
		fmt.Sprintf("%x", sha256.Sum256(block.Bytes)) != expected {
		return nil, fmt.Errorf("expected the selected single site CA")
	}
	cert, err := x509.ParseCertificate(block.Bytes)
	now := time.Now()
	if err != nil || !cert.IsCA || !cert.BasicConstraintsValid || cert.Subject.CommonName != siteCACommonName ||
		!cert.MaxPathLenZero || cert.KeyUsage&x509.KeyUsageCertSign == 0 ||
		now.Before(cert.NotBefore) || !now.Before(cert.NotAfter) ||
		!bytes.Equal(cert.RawIssuer, cert.RawSubject) || cert.CheckSignatureFrom(cert) != nil {
		return nil, fmt.Errorf("expected the current self-signed FlyEnv site CA")
	}
	// Only the validated public DER goes to the system trust tool, never raw file contents.
	return pem.EncodeToMemory(&pem.Block{Type: "CERTIFICATE", Bytes: cert.Raw}), nil
}
