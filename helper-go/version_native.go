//go:build !darwin

package main

// A v51 Linux/Windows instance lacks the native protected requests. A
// maintenance precheck must not report it as an up-to-date installation.
const platformHelperVersion = 52
