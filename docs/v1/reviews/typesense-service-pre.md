# Typesense installed service and index pre-audit

Original FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`, Rust baseline `eb8bee5`. The Rust navigation and icon registry contain Typesense. No service provider is registered at this baseline.

## Original behavior and acceptance boundaries

| Area | Fixed code and actionable behavior |
| --- | --- |
| Product entry | `src/render/components/Typesense/{Module.ts,Index.vue,aside.vue}` registers Search Engine, position 3, service and tray, on macOS and Linux. Service, Version Manager, Config and Log share selection. The page runs checkVersion on entry, and the aside publishes group/switch state and disabled reasons. The original service table has no management dashboard or collection editor. |
| Installation discovery | `src/fork/module/Typesense/index.ts::allInstalledVersions` searches configured directories plus standard/managed candidates for typesense-server on Unix and typesense.exe on Windows. It deduplicates installations, probes the selected executable through TaskQueue, sorts versions, and carries row errors. Its `versionBinVersion(..., true)` parses both output streams even when the executable exits nonzero. The required prefix is “Typesense ” followed by a dotted version. Both tested releases return 1 for --version with no data directory and still emit their exact banner. Supplying a real data directory to make the probe succeed would start conflating discovery with service operations. Reuse the shared successful-probe cache and recheck the executable before starting. |
| Sources | VersionManager enables Static and Homebrew, hides MacPorts and links to https://typesense.org/downloads. The fork starts with typesense/tap/typesense-server and searches that tap for numbered formulas. The local tap definitions include typesense-server@30.2, independently of any Cellar installation. The online rows point to AppDir/typesense/<version>/typesense-server and cache/typesense-<version>.tar.gz on Unix. Windows maps typesense.exe and a zip. Native group registration remains macOS/Linux even though the fork contains Windows archive code. Unix installs flatten an extracted child directory. Acquisition, extraction, checksum/ownership, cancellation and uninstall need their own evidence. |
| Config, key and data | `initConfig()` creates BaseDir/typesense/typesense-server.ini and .ini.default when the live file does not exist. Its [server] section sets the shipped example key, data-dir under the module, api-port 8108, enabled CORS and wildcard CORS domains. Both files are global to the module, shared across selections. Existing live config bypasses regeneration, including missing templates. Config.vue binds the common file editor with Common disabled and initializes on first use. Startup parses the INI and selects [server].data-dir, then a top-level data-dir, then the module default. It creates a missing data directory and waits 600 ms. Keep paths with spaces intact and never replace an existing key or index as a side effect of selection. |
| Service lifecycle | The selected binary receives separate argv entries `--config=<absolute ini>` and `--log-dir=<module>/log`. The shared launcher appends full-version startup output/error, detects early exit and registers its own child PID after the grace interval. The default Unix stop signal in Base for Typesense is INT. Keep the original invocation's diagnostic, app exit cleanup and stable data. Future native startup needs the owned PID, a successful /health response and a key-protected read on the right instance. Typesense has a separate Raft peering listener, normally 8107, alongside API 8108. Preflight both endpoints before stopping a healthy process, constrain both addresses, and preserve the prior plan on late failure. |
| Log and consumers | Logs.vue selects log/typesense.log, with the shared file controls. The fork exposes that file and the two configs via getLogFiles/getConfigFiles. Actual access logging is optional and produces log/typesense-access.log. Ordinary access logging and search analytics are separate options. If an access-log view is added it needs explicit labeling, and clear confirmation needs to remain bound to the file the user saw. The original MCP includes lifecycle, query and install flags. Podman's official image catalogue includes typesense/typesense. |
| Key and network boundaries | The upstream template's demonstration key, wildcard CORS and unspecified addresses require a deliberate product decision. A private first run can generate a strong API key, restrict both listeners to loopback and keep it in the protected config. Read existing valid configs without regenerating their keys. Source checks, notifications, startup diagnostics and screenshots should avoid exporting credentials. Use a header when querying a protected route, with verified listener ownership first. A permitted /health response alone cannot demonstrate index or credential readiness. Optional external models, cluster peers and user-selected external stores require their own acceptance. |

## History and executed regression

- `c9414b56` introduced the Typesense module. `fdcd071f` switched the Windows launch to argv-based serviceStartSpawn. `4ce79270` used the shared foreground spawn path across systems, replacing the Unix shell command. `c9264299` added config/default and service-log enumeration. `89f834c4` switched the aside to the shared ServiceSwitch with a disabled tooltip.
- Shared `817241a3` added binary version probe caching. The pinned `src/fork/util/Version.ts` handles findInError and resets the regular expression between probes. Missing executables, failed probes with an unrelated banner and replacements of a previously verified binary must stay distinguishable.
- The pinned original `scripts/service-start-diagnostics-test.ts` ran on macOS and passed 8/8. It covers current stderr versus historical bytes, multibyte output, early signal/exit status, spawn failure, privileged fallback attribution and survival/PID registration. These are shared launcher cases. No Typesense-specific upstream test script was found at the fixed revision.

## Isolated real engines

Two distinct installed binaries under ~/Library/PhpWebStudy/app/typesense/29.1 and 30.2 reported their respective release both from --version and from the live /debug endpoint. No package fetch, global service, production index or native window was used.

```sh
python3 tests/parity/verify-original-typesense.py \
  --original /Users/x/Desktop/WorkSpace/GitHub/FlyEnv \
  --server ~/Library/PhpWebStudy/app/typesense/{29.1,30.2}/typesense-server
(cd /Users/x/Desktop/WorkSpace/GitHub/FlyEnv && \
  /usr/bin/sandbox-exec -p '(version 1)(allow default)(deny network-outbound)(allow network-outbound (remote ip "localhost:*"))' \
  ./node_modules/.bin/tsx scripts/service-start-diagnostics-test.ts)
```

The fixture invokes the fixed original initConfig twice, checks both returned document paths and the registered log path, and confirms that edits survive repeat initialization. It replaces the example key locally, sets explicit loopback API and peering addresses, and uses a data path containing spaces. macOS sandbox-exec denies non-loopback outbound traffic for the original configuration probe and every server invocation. Each version creates its own collection/document with the test-only key, rejects missing/wrong credentials with 401, searches the indexed title, receives SIGINT and reopens the same store. OS listener inspection checks that both endpoints belong to the same private PID. The default log appears, access logging is initially disabled, and enabling it for the second start records the fixture requests. The test checks that logs do not contain the fixture key.

| Installed release | API / peering | First and reopened PIDs | Outcome |
| --- | --- | --- | --- |
| 29.1 | 61449 / 61450 | 63421 → 63613 | Same document returned by authenticated search after restart |
| 30.2 | 61548 / 61549 | 63713 → 63764 | Same document returned by authenticated search after restart |

Both commands exited 0. After normal stop, an independent APFS copy of the 29.1 fixture opened under 30.2 (PID 63836). A separate copy freshly created by 30.2 opened under 29.1 (PID 63932). Each operation recovered the one indexed fixture document through the new process. These observations cover this small schema and these exact releases. An actual user's cross-version store, other field types, embeddings, snapshots, concurrent writers, failed migrations and a durable backup/restore policy remain unverified.
