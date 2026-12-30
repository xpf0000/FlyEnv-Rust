package main

import (
	"path/filepath"
	"regexp"
	"strings"
	"time"
)

var (
	tomcatMajor  = regexp.MustCompile(`^tomcat[0-9]+$`)
	tomcatSiteID = regexp.MustCompile(`^[0-9]+$`)
	tomcatLog    = regexp.MustCompile(`^([a-zA-Z0-9.-]+)-tomcat_access_log(?:\.([0-9]{4}-[0-9]{2}-[0-9]{2}))?\.log$`)
)

func catalinaDate(s string) bool {
	d, err := time.Parse("2006-01-02", s)
	return err == nil && d.Year() > 0
}

// The unprivileged registry chooses a site or a verified Tomcat profile.
// The service independently confines both to the peer's existing private
// files. No installation path, custom base, script or new file is eligible.
func tomcatDocument(root, path, role string, write bool) bool {
	if !filepath.IsAbs(root) || !filepath.IsAbs(path) || filepath.Clean(path) != path {
		return false
	}
	rel, err := filepath.Rel(filepath.Join(root, "tomcat"), path)
	if err != nil || !filepath.IsLocal(rel) {
		return false
	}
	parts := strings.Split(rel, string(filepath.Separator))
	switch role {
	case "tomcat-site-log":
		if len(parts) != 3 || parts[0] != "site-logs" || !tomcatSiteID.MatchString(parts[1]) {
			return false
		}
		m := tomcatLog.FindStringSubmatch(parts[2])
		return m != nil && !strings.HasPrefix(m[1], ".") && !strings.HasSuffix(m[1], ".") && !strings.Contains(m[1], "..") && (m[2] == "" || catalinaDate(m[2]))
	case "tomcat-xml", "tomcat-default", "tomcat-console":
		if len(parts) != 4 || parts[0] != "profiles" || !tomcatMajor.MatchString(parts[1]) {
			return false
		}
		name := parts[3]
		if role == "tomcat-console" {
			return parts[2] == "logs" && len(name) == len("catalina.2006-01-02.log") && strings.HasPrefix(name, "catalina.") && strings.HasSuffix(name, ".log") && catalinaDate(name[9:19])
		}
		if parts[2] != "conf" {
			return false
		}
		if role == "tomcat-default" {
			return !write && (name == "server.xml.default" || name == "web.xml.default")
		}
		return name == "server.xml" || name == "web.xml"
	}
	return false
}
