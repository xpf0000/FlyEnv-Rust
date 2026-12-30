//go:build darwin || linux

package main

import (
	"bytes"
	"crypto/ed25519"
	"crypto/rand"
	"crypto/x509"
	"crypto/x509/pkix"
	"encoding/pem"
	"errors"
	"math/big"
	"os"
	"path/filepath"
	"testing"
	"time"
)

func makeSiteCA(t *testing.T, change func(*x509.Certificate)) ([]byte, string) {
	t.Helper()
	pub, priv, err := ed25519.GenerateKey(rand.Reader)
	if err != nil {
		t.Fatal(err)
	}
	now := time.Now()
	ca := &x509.Certificate{Subject: pkix.Name{CommonName: unixCAName}, SerialNumber: big.NewInt(5), NotBefore: now.Add(-time.Hour), NotAfter: now.Add(time.Hour),
		IsCA: true, BasicConstraintsValid: true, MaxPathLenZero: true, KeyUsage: x509.KeyUsageCertSign | x509.KeyUsageCRLSign}
	if change != nil {
		change(ca)
	}
	der, err := x509.CreateCertificate(rand.Reader, ca, ca, pub, priv)
	if err != nil {
		t.Fatal(err)
	}
	return pem.EncodeToMemory(&pem.Block{Type: "CERTIFICATE", Bytes: der}), digest(string(der))
}

func TestSiteCAOnlyImportsBoundSnapshot(t *testing.T) {
	p := unixPolicy{Version: Helper_Version, UID: os.Getuid(), DataRoot: canonicalTempDir(t)}
	dir := canonicalTempDir(t)
	file := filepath.Join(p.DataRoot, "hosts", "certificates", "authority", unixCAFile)
	if err := os.MkdirAll(filepath.Dir(file), 0700); err != nil {
		t.Fatal(err)
	}
	write := func(data []byte) {
		t.Helper()
		if err := os.WriteFile(file, data, 0644); err != nil {
			t.Fatal(err)
		}
	}
	cert, fp := makeSiteCA(t, nil)
	other, _ := makeSiteCA(t, nil)
	write(cert)
	var snapshot string
	calls := 0
	tool := func(path string) error {
		calls++
		snapshot = path
		write(other)
		data, err := os.ReadFile(path)
		if err != nil || !bytes.Equal(data, cert) || filepath.Dir(path) != dir {
			t.Fatal("system tool read the wrong snapshot")
		}
		return nil
	}
	if err := trustSiteAuthority([]any{fp}, p, dir, tool); err != nil {
		t.Fatal(err)
	}
	if _, err := os.Stat(snapshot); !os.IsNotExist(err) {
		t.Fatal("snapshot leaked")
	}
	reject := func(args ...any) {
		t.Helper()
		if err := trustSiteAuthority(args, p, dir, tool); err == nil || calls != 1 {
			t.Fatal("accepted invalid input")
		}
	}
	reject(fp) // another same-name root
	write(cert)
	reject()
	reject(file)
	reject(fp, file)
	reject(1)
	reject("not a fingerprint")
	p.UID++
	reject(fp)
	p.UID--
	for _, data := range [][]byte{nil, append(bytes.Clone(cert), other...), append(bytes.Clone(cert), []byte("PRIVATE KEY")...), append([]byte("prefix\n"), cert...), bytes.Repeat([]byte("a"), unixCALimit+1)} {
		write(data)
		reject(fp)
	}
	for _, change := range []func(*x509.Certificate){
		func(c *x509.Certificate) { c.Subject.CommonName = "Another CA" },
		func(c *x509.Certificate) { c.NotAfter = time.Now().Add(-time.Minute) },
		func(c *x509.Certificate) { c.NotBefore = time.Now().Add(time.Minute) },
		func(c *x509.Certificate) { c.KeyUsage = x509.KeyUsageDigitalSignature },
		func(c *x509.Certificate) { c.MaxPathLenZero = false; c.IsCA = false },
	} {
		data, bad := makeSiteCA(t, change)
		write(data)
		reject(bad)
	}
	write(cert)
	backup := file + ".original"
	if err := os.Rename(file, backup); err != nil {
		t.Fatal(err)
	}
	reject(fp)
	for _, link := range []func(string, string) error{os.Link, os.Symlink} {
		if err := link(backup, file); err != nil {
			t.Fatal(err)
		}
		reject(fp)
		if err := os.Remove(file); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.Rename(backup, file); err != nil {
		t.Fatal(err)
	}
	failure := errors.New("trust declined")
	err := trustSiteAuthority([]any{fp}, p, dir, func(path string) error { snapshot = path; return failure })
	if !errors.Is(err, failure) {
		t.Fatal("lost tool error")
	}
	if _, err := os.Stat(snapshot); !os.IsNotExist(err) {
		t.Fatal("failed snapshot leaked")
	}
}
