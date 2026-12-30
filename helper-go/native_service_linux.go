//go:build linux

package main

import (
	"encoding/binary"
	"errors"
	"fmt"
	"io"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"syscall"
	"time"

	"golang.org/x/sys/unix"
)

// The native modules already open their output, sometimes through a redaction
// stream. Keep these descriptors and the private supervisor separate from the
// short-lived authenticated RPC. There is no caller-supplied signal or PID.
func nativeServiceFiles(transport []net.Conn, req linuxLaunch, p linuxPolicy) ([]*os.File, error) {
	if len(transport) != 1 {
		return nil, fmt.Errorf("missing service channel")
	}
	c, ok := transport[0].(*net.UnixConn)
	if !ok {
		return nil, fmt.Errorf("expected local service channel")
	}
	// Only called after peer verification, signature, freshness, policy and
	// validation of the fixed command. An old client never sees this byte.
	if _, err := c.Write([]byte{'F'}); err != nil {
		return nil, err
	}
	var frame [1]byte
	expected := 3
	if req.Service == "tomcat" || req.Service == "numa" {
		expected++
	}
	ancillary := make([]byte, unix.CmsgSpace(expected*4))
	n, oob, flags, _, err := c.ReadMsgUnix(frame[:], ancillary)
	if err != nil {
		return nil, err
	}
	msgs, err := unix.ParseSocketControlMessage(ancillary[:oob])
	if err != nil {
		return nil, err
	}
	var files []*os.File
	valid := false
	defer func() {
		if !valid {
			for _, f := range files {
				f.Close()
			}
		}
	}()
	for i := range msgs {
		fds, err := unix.ParseUnixRights(&msgs[i])
		if err != nil {
			return nil, err
		}
		for _, fd := range fds {
			unix.CloseOnExec(fd)
			files = append(files, os.NewFile(uintptr(fd), "flyenv-service"))
		}
	}
	if n != 1 || frame[0] != 'F' || flags&(unix.MSG_CTRUNC|unix.MSG_TRUNC) != 0 || len(files) != expected {
		return nil, fmt.Errorf("invalid service descriptors")
	}
	for index, file := range files[2:] {
		fd := int(file.Fd())
		kind, err := unix.GetsockoptInt(fd, unix.SOL_SOCKET, unix.SO_TYPE)
		if err != nil || kind != []int{unix.SOCK_STREAM, unix.SOCK_DGRAM}[index] {
			return nil, fmt.Errorf("invalid supervisor channel")
		}
		local, err := unix.Getsockname(fd)
		if err != nil {
			return nil, err
		}
		remote, err := unix.Getpeername(fd)
		if err != nil {
			return nil, err
		}
		for _, address := range []unix.Sockaddr{local, remote} {
			// x/sys/unix renders a leading NUL as @, including an unnamed socket.
			if addr, ok := address.(*unix.SockaddrUnix); !ok || (addr.Name != "" && addr.Name != "@") {
				return nil, fmt.Errorf("expected private socket pair")
			}
		}
		owner, err := unix.GetsockoptUcred(fd, unix.SOL_SOCKET, unix.SO_PEERCRED)
		if err != nil || int(owner.Uid) != p.UID || int(owner.Pid) != req.ClientPID {
			return nil, fmt.Errorf("unexpected supervisor owner")
		}
	}
	valid = true
	return files, nil
}

// The original Linux launcher accepts only fixed foreground arguments. Native
// modules use private generated configurations and already verified log handles.
func validateNativeService(req linuxLaunch, p linuxPolicy) error {
	a := req.Args
	invalid := fmt.Errorf("invalid native foreground options")
	if req.OutFile != "" || req.ErrFile != "" {
		return invalid
	}
	var paths []string
	switch req.Service {
	case "nginx":
		if len(a) != 8 || a[0] != "-p" || a[2] != "-e" || a[4] != "-c" || a[6] != "-g" ||
			a[7] != "pid logs/nginx.pid; error_log logs/error.log; daemon off;" ||
			a[1] != req.Cwd || a[3] != filepath.Join(a[1], "logs/error.log") {
			return invalid
		}
		paths = []string{a[1], a[3], a[5]}
	case "apache":
		if len(a) != 6 || a[0] != "-d" || a[2] != "-f" || a[4] != "-D" || a[5] != "FOREGROUND" ||
			a[1] != req.Cwd || a[3] != filepath.Join(a[1], "httpd.conf") {
			return invalid
		}
		paths = []string{a[1], a[3]}
	case "caddy", "frankenphp":
		if (len(a) != 3 && len(a) != 5) || a[0] != "run" || a[1] != "--config" || filepath.Base(a[2]) != "caddy.json" {
			return invalid
		}
		paths = []string{a[2]}
		if len(a) == 5 {
			if a[3] != "--pidfile" || a[4] != filepath.Join(filepath.Dir(a[2]), "engine.pid") {
				return invalid
			}
			paths = append(paths, a[4])
		} else if req.Service == "frankenphp" {
			return invalid
		}
	case "numa":
		if len(a) != 1 || a[0] != filepath.Join(p.DataRoot, "numa", "numa.toml") || req.Cwd != filepath.Dir(req.Bin) {
			return invalid
		}
		paths = []string{a[0]}
	case "tomcat":
		if len(a) != 1 || a[0] != "run" || req.Env["CATALINA_BASE"] != req.Cwd || req.Env["CATALINA_PID"] != "" {
			return invalid
		}
		paths = []string{req.Cwd}
	default:
		return invalid
	}
	for _, path := range paths {
		if !filepath.IsAbs(path) || filepath.Clean(path) != path || strings.ContainsAny(path, "\x00\r\n") {
			return invalid
		}
		if _, err := unixDataPath(path, p.DataRoot); err != nil {
			return err
		}
	}
	return nil
}

// This runs as the policy user, never as the system service. The supervisor
// pins its private group until it has reaped the child and retired descendants.
func superviseNativeService(req linuxLaunch, env []string) error {
	group := os.Getpid()
	session, err := unix.Getsid(0)
	if err != nil || os.Geteuid() == 0 || session != group || unix.Getpgrp() != group {
		return fmt.Errorf("invalid service group")
	}
	unix.CloseOnExec(3)
	channel := os.NewFile(3, "flyenv-owner")
	if channel == nil {
		return fmt.Errorf("missing service owner")
	}
	defer channel.Close()
	var probe *os.File
	if req.Service == "tomcat" || req.Service == "numa" {
		unix.CloseOnExec(4)
		probe = os.NewFile(4, "flyenv-loopback")
		if probe == nil {
			return fmt.Errorf("missing listener check channel")
		}
		defer probe.Close()
	}
	cmd := exec.Command(req.Bin, req.Args...)
	cmd.Stdout, cmd.Stderr, cmd.Env = os.Stdout, os.Stderr, env
	if err := cmd.Start(); err != nil {
		return err
	}
	// This process remains the session leader. Never address a caller's group.
	retire := func() { _ = unix.Kill(-group, unix.SIGKILL) }
	defer retire()
	var frame [4]byte
	binary.BigEndian.PutUint32(frame[:], uint32(cmd.Process.Pid))
	if _, err := channel.Write(frame[:]); err != nil {
		return err
	}
	if probe != nil {
		go checkNativeService(probe, cmd.Process.Pid, req)
	}
	done := make(chan error, 1)
	go func() { done <- cmd.Wait() }()
	go func() {
		var request [1]byte
	monitor:
		for {
			if _, err := io.ReadFull(channel, request[:]); err != nil {
				break
			}
			switch request[0] {
			case 'I':
				_ = cmd.Process.Signal(syscall.SIGINT)
			case 'T':
				_ = cmd.Process.Signal(syscall.SIGTERM)
			case 'Q':
				if req.Service != "nginx" {
					break monitor
				}
				_ = cmd.Process.Signal(syscall.SIGQUIT)
			default:
				break monitor
			}
		}
		stop := syscall.SIGTERM
		if req.Service == "nginx" {
			stop = syscall.SIGQUIT
		}
		_ = cmd.Process.Signal(stop)
		time.Sleep(2 * time.Second)
		retire()
	}()
	var exit *exec.ExitError
	if err := <-done; err != nil && !errors.As(err, &exit) {
		return err
	}
	binary.BigEndian.PutUint32(frame[:], uint32(cmd.ProcessState.Sys().(syscall.WaitStatus)))
	_, err = channel.Write(frame[:])
	return err
}

// Same-credential check for the one foreground JVM. A normal desktop lsof
// cannot see descriptors of an executable retaining CAP_NET_BIND_SERVICE.
// Never treat an unrelated listener, a wildcard or an outbound TCP socket as ready.
// Numa has a single, fixed config argument. Only attest this session's child.
func checkNativeService(channel *os.File, pid int, req linuxLaunch) {
	var request [11]byte
	for {
		if n, err := channel.Read(request[:]); err != nil || n != 10 {
			return
		}
		port := binary.BigEndian.Uint16(request[:])
		request[10] = 0
		if req.Service == "numa" && port == 0 && ownsLinuxCommand(pid, req) ||
			req.Service == "tomcat" && port != 0 && ownsLinuxLoopback(pid, port) {
			request[10] = 1
		}
		if _, err := channel.Write(request[:]); err != nil {
			return
		}
	}
}

func ownsLinuxCommand(pid int, req linuxLaunch) bool {
	root := fmt.Sprintf("/proc/%d", pid)
	path, err := os.Readlink(filepath.Join(root, "exe"))
	if err != nil || path != req.Bin || len(req.Args) != 1 {
		return false
	}
	expected := req.Bin + "\x00" + req.Args[0] + "\x00"
	f, err := os.Open(filepath.Join(root, "cmdline"))
	if err != nil {
		return false
	}
	defer f.Close()
	data, err := io.ReadAll(io.LimitReader(f, int64(len(expected)+1)))
	return err == nil && string(data) == expected
}

func ownsLinuxLoopback(pid int, port uint16) bool {
	root := fmt.Sprintf("/proc/%d/fd", pid)
	entries, err := os.ReadDir(root)
	if err != nil {
		return false
	}
	sockets := map[string]bool{}
	for _, entry := range entries {
		target, err := os.Readlink(filepath.Join(root, entry.Name()))
		if err == nil && strings.HasPrefix(target, "socket:[") {
			sockets[target] = true
		}
	}
	table, err := os.ReadFile("/proc/net/tcp")
	if err != nil {
		return false
	}
	expected := fmt.Sprintf("0100007F:%04X", port)
	for _, line := range strings.Split(string(table), "\n") {
		fields := strings.Fields(line)
		if len(fields) > 9 && fields[1] == expected && fields[3] == "0A" && sockets["socket:["+fields[9]+"]"] {
			return true
		}
	}
	return false
}
