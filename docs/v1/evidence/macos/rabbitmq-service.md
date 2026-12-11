# RabbitMQ installed service on macOS arm64

The implementation starts at `c53da86`. The original pre-audit is [rabbitmq-service-pre.md](../../reviews/rabbitmq-service-pre.md). The installed distribution is Homebrew RabbitMQ 4.3.5 with Erlang/OTP 28.5.0.6. All launches used temporary app roots and four private loopback endpoints. No software or plugin was installed into the system distribution.

## Product and storage behavior

The native page provides Service, Version, Config and Log. The version table reads the module's declared package sources. Brew uses rabbitmq, MacPorts uses rabbitmq-server and its numbered family. Row modification commands can be copied. This provider exposes read-only catalog operations. The ordinary selected service has a management button while running. The backend resolves its URL after checking the actual selected process and listeners.

The module owns a private launcher environment, EPMD and the foreground BEAM process. Its four default ports are 14369 for private EPMD, 25672 for distribution, 5672 for AMQP and 15672 for management. Each can be moved to a distinct unprivileged loopback port in the major-version config. The original launcher assignment file and template remain editable and readable under the managed root. The owner interprets supported keys, generates its own broker settings and starts with an empty environment file. Paths to the selected plugin installation, private plugin declaration, major Mnesia base and log directory are verified. Unsupported shell syntax or foreign paths fail validation.

The initialized major data directory records both release and nodename, including after app exit. A change to either against existing data returns a data-version error. Reusing a store with an unverified release or migrating an existing external database requires separate evidence. Logs preserve the original broker → startup-error → startup-output preference at page entry. Management, broker PID and group identity are checked independently from EPMD. Normal stop sends TERM to the verified BEAM member and waits for it to flush and exit before retiring and reaping its private EPMD. On early start failure, diagnostics remain in the returned error even when same-version rollback refreshes startup log files.

## Recorded commands

```sh
FLYENV_RABBITMQ_SERVER=/opt/homebrew/opt/rabbitmq/sbin/rabbitmq-server cargo test --offline -p flyenv-application --test rabbitmq_service -- --ignored --nocapture
cargo test --offline -p flyenv-core macports_override_uses_the_port_name_for_search_and_rows
cargo clippy --offline -p flyenv-rabbitmq --all-targets -- -D warnings
python3 scripts/check-wire.py --self-test
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
tsc --noEmit -p tsconfig.json
/opt/local/bin/port search --name --line --regex '^rabbitmq-server[0-9]*$'
/opt/local/bin/port installed rabbitmq-server
```

Each exited 0. The wire check matched 38 DTOs/enums and 65 module methods. The private AppContext scan queried sibling rabbitmqctl using an owned short-lived EPMD. This was necessary on this installation even for the version command. Successful scans use the shared version cache and revalidate both the server and its control/runtime dependencies.

The real broker test reported node rabbit@localhost, ports 54984/54985/54986/54987 for EPMD/AMQP/distribution/management, and broker PIDs 40464 → 40636 → 40796. It independently occupied each proposed port in turn. Each early restart returned a listen error and retained the live PID. A deliberately failing alternative launcher passed its sibling's genuine 4.3.5 version probe, exited 47 during launch, and returned the captured failure and restored PID. The application retrieved a durable queue and its persistent message through the real management API after closing and reopening its data root. Targeted stop and application shutdown both released all four ports. The pre-existing EPMD kept PID 50936 and its port 4369 throughout.

The local MacPorts index returned rabbitmq-server 3.11.15 and reported no installed version. This catalog row does not provide a second runnable server on this host. Windows detached process identity, Linux normal windows, system EPMD adoption, live upgrades and downgrades, static downloads, package-manager mutation, custom plugin execution, Podman and MCP have separate acceptance requirements.

## Native window

```sh
python3 tests/ui/verify-rabbitmq.py --rabbitmq /opt/homebrew/opt/rabbitmq/sbin/rabbitmq-server --screenshots-dir /tmp/flyenv-rabbitmq-native-images
```

One background production App.tsx window ran four attached AppKit test steps, all passed. The window selected the actual 4.3.5 row, saved and displayed an edited launcher environment, started the node, exposed its management button and displayed native broker logs. The Version tab exposed Homebrew. The broker served a durable queue on AMQP 55186 and management HTTP 55188, with EPMD on 55185 and distribution on 55187. A UI stop and subsequent start changed the broker PID from 43965 to 44376 and preserved the real message. All four ports closed at the end, while system EPMD PID 50936 remained. The verifier queried the management API directly over loopback and did not open a personal browser.

[Service](rabbitmq-service.png) · [Configuration](rabbitmq-config.png) · [Broker log](rabbitmq-log.png)

## Independent failure cases

The follow-up actual AppContext regression on the integrated code ran the following command on macOS arm64.

```sh
FLYENV_RABBITMQ_SERVER=/opt/homebrew/opt/rabbitmq/sbin/rabbitmq-server cargo test --locked -p flyenv-application --test rabbitmq_service -- --ignored --test-threads=1 --nocapture
```

Both tests passed in 17.56 seconds. The fixture located the private EPMD receipt by the current BEAM PID, checked the process owning a connected socket on the assigned private port, and terminated that EPMD. EPMD PID 52458 and BEAM 52465 exited. Repeated status requests retained generation 4 and the original EPMD failure after the PID cleared. All four private ports (57787–57790) were free. A new start returned a fresh generation, PID 52629, a responding management endpoint and a cleared error. The pre-existing EPMD on port 4369 kept PID 50936. The original persistence and rollback test also passed with broker PIDs 52846 → 53008 → 53169.

The test displayed the broker log, renamed it and created a replacement at the same path. Submitting the first cursor to the real clear route returned conflict and preserved both files. Confirming the replacement's current cursor cleared only the replacement. RabbitMQ passes the cursor captured when confirmation opened. VersionDocuments owners that use the older operation retain their prior behavior.

The fixture separately changed its existing cookie to mode 0644 and then restored its mode and made the private home writable by others. Both configuration check and restart rejected each case with the cookie error before stopping the live broker. The original PID continued serving its real management API, and both the cookie bytes and the file modes chosen by the fixture were preserved. Modes 0400 and 0600 passed the same check. The implementation verifies the effective owner and the metadata of the opened private file and directory. No credential was recorded.
