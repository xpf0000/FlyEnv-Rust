//go:build !windows

package main

import "fmt"

func checkedWindowsHosts([]interface{}, bool) (string, error) {
	return "", fmt.Errorf("Windows hosts operations are unavailable")
}

func checkedWindowsDocument([]interface{}, bool, int) (string, error) {
	return "", fmt.Errorf("Windows document operations are unavailable")
}

func checkedPickedDocument([]interface{}, bool, int) (string, error) {
	return "", fmt.Errorf("Windows picker operations are unavailable")
}
