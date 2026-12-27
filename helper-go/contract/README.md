# FlyEnv Helper Contract

`helper-contract.json` is the machine-readable contract for the Go helper API.

The original Electron contract is kept here with three macOS v51 extensions.
The Rust client lives in `crates/platform/src/helper.rs`. See [the local build
and test guide](../README.md) for the site operations. Run the Go tests
from `helper-go`, and `python3 scripts/check-wire.py --write --self-test`
from the repository root for the application bridge.

On macOS, `helper.health` reports `siteNetworkRevision = 2` for the network
operations and `siteCARevision = 1` for `host.trustSiteAuthority`. The latter takes
one lowercase SHA-256 digest of public DER. The enrolled root determines
`hosts/certificates/authority/FlyEnv-Root-CA.crt`. The caller cannot supply a
path or key. The app checks actual trust separately because the system can
require an interactive authorization after importing the certificate.

Darwin root dispatch is closed: only helper version/health, fixed hosts/CA/DNS/PID and the fixed FTP launchd lifecycle are accepted. Unix `sslFindCertificate` queries the fixed FlyEnv-Root-CA name, and `sslAddTrustedCert` imports only server/CA/FlyEnv-Root-CA.crt under the installed data root. Neither operation is part of Helper installation or health checks. Methods marked `legacy-disabled` remain documented for migration/source checking but are not callable by macOS; `windows` methods cannot enter the Darwin dispatcher. Linux-only low-port launching remains separate.

Darwin helper builds require `CGO_ENABLED=1` for native UID ACL verification and hosts ACL preservation; non-cgo builds fail closed. Policy/key live in `/Library/Application Support/FlyEnv/Helper/`, with a socket parent at `/private/var/run/flyenv-helper/`. Unix directory ownership, modes and ACLs are user-managed and do not gate helper installation, startup, FTP or health. Actual path/file access failures still propagate; policy/key file integrity and authenticated clients remain checked. New protected files normalize inherited ACLs without changing the existing directory ACL. CA imports use a temporary private snapshot that is removed after the operation. Native launchd, Keychain, ACL and release installer validation must be performed on supported macOS systems in addition to Go tests.

Since protocol v45, Unix FTP `start` takes `{ bin, config, users }`, and `refreshUsers` takes `{ users }`. The ordinary fork reads the fixed `pure-ftpd.conf` and `pureftpd.passwd` inputs with normal account permissions and sends bounded content snapshots. Helper parses the closed FTP configuration/account format, runs fixed `pure-pw mkdb` as the installed ordinary account with its system supplementary groups, and atomically publishes the database to its fixed private runtime directory. It does not read these user input files as root. Linux low-port children use the same account credential builder; root PID repair remains restricted to the fixed directory without following links.

Since protocol v47, Linux also accepts the fixed read-only `tools.getPortPids(port)` query.
It invokes `/usr/bin/lsof` with validated numeric port arguments because ordinary users cannot
inspect capability-bearing services' socket descriptors, even with the same UID. No executable,
environment, path, signal or extra option can be supplied. The contract's privileged flag reflects
Linux's root ownership query; Windows retains its existing ordinary query routing. Linux process
termination continues to use ordinary account signals, and generic root kill RPCs remain denied.
