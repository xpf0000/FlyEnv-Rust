//go:build linux

package main

import (
	"path/filepath"
	"testing"
)

func TestNativeLinuxServiceOptions(t *testing.T) {
	root := canonicalTempDir(t)
	policy := linuxPolicy{DataRoot: root}
	dir := filepath.Join(root, "private run")
	for _, sample := range []linuxLaunch{
		{Service: "numa", Bin: filepath.Join(dir, "numa"), Args: []string{filepath.Join(root, "numa", "numa.toml")}},
		{Service: "nginx", Bin: "/usr/sbin/nginx", Args: []string{"-p", dir, "-e", dir + "/logs/error.log", "-c", dir + "/conf/nginx.conf", "-g", "pid logs/nginx.pid; error_log logs/error.log; daemon off;"}},
		{Service: "apache", Bin: "/usr/sbin/apache2", Args: []string{"-d", dir, "-f", dir + "/httpd.conf", "-D", "FOREGROUND"}},
		{Service: "caddy", Bin: "/usr/bin/caddy", Args: []string{"run", "--config", dir + "/caddy.json"}},
		{Service: "frankenphp", Bin: "/usr/bin/frankenphp", Args: []string{"run", "--config", dir + "/caddy.json", "--pidfile", dir + "/engine.pid"}},
		{Service: "tomcat", Bin: "/opt/tomcat/bin/catalina.sh", Args: []string{"run"}, Env: map[string]string{"CATALINA_BASE": dir}},
	} {
		sample.Native = true
		sample.Cwd = dir
		if err := validateLinuxServiceRequest(sample, policy); err != nil {
			t.Fatalf("%s: %v", sample.Service, err)
		}
		for _, invalid := range []func(*linuxLaunch){
			func(r *linuxLaunch) { r.Args = append(r.Args, "extra") },
			func(r *linuxLaunch) { r.Bin = "/bin/false" },
			func(r *linuxLaunch) { r.OutFile = dir + "/out" },
			func(r *linuxLaunch) { r.ErrFile = dir + "/err" },
			func(r *linuxLaunch) { r.Service = "unknown" },
			func(r *linuxLaunch) { r.Args = nil },
		} {
			req := sample
			invalid(&req)
			if validateLinuxServiceRequest(req, policy) == nil {
				t.Fatalf("accepted invalid %s request", sample.Service)
			}
		}
		if validateLinuxServiceRequest(sample, linuxPolicy{DataRoot: filepath.Join(root, "other")}) == nil {
			t.Fatal("accepted outside configuration")
		}
		if _, err := nativeServiceFiles(nil, sample, policy); err == nil {
			t.Fatal("accepted absent descriptors")
		}
	}
}
