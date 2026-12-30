//go:build !windows

package main

import "fmt"

func windowsSiteAuthority(TaskItem) (bool, error) {
	return false, fmt.Errorf("Windows site certificates are unavailable")
}
