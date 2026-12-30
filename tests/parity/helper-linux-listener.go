//go:build ignore

// Linux guest fixture for the four foreground command shapes other than
// Nginx. Run only as the unprivileged fixture account in the offline test VM.
package main

import (
	"fmt"
	"net"
	"os"
	"path/filepath"
)

func main() {
	marker, err := os.ReadFile("/run/flyenv-isolated")
	if err != nil || string(marker) != "VIRTUAL_ONLY\n" || os.Geteuid() != 1000 {
		os.Exit(2)
	}
	listener, err := net.Listen("tcp4", "127.0.0.1:82")
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		if filepath.Base(os.Args[0]) == "frankenphp" {
			return
		}
		os.Exit(1)
	}
	fmt.Fprintln(os.Stdout, "listener ready")
	fmt.Fprintln(os.Stderr, "listener diagnostic")
	for {
		conn, err := listener.Accept()
		if err != nil {
			fmt.Fprintln(os.Stderr, err)
			if filepath.Base(os.Args[0]) == "frankenphp" {
				return
			}
			os.Exit(1)
		}
		fmt.Fprint(conn, "ok\n")
		conn.Close()
	}
}
