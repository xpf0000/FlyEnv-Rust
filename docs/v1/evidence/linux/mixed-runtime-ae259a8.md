# Linux arm64 Cron 与并行进程复测

2026-12-12 从干净 `ae259a89e85475628da8d87248b5fdebb949d859` Git 归档完成一次定向复测，源码包含 `fd793df` 的 Cron 账户锁修复。环境为隔离的 Fedora CoreOS arm64 虚拟机与 Debian 12 arm64 容器，容器 PID 1 是 `podman-init`，以 UID 1000 执行测试。Rust 1.100.1 与锁定依赖副本构建，`Cargo.lock` SHA-256 为 `42af9942c0cb9dc69f401e38c9a83d50b6d34bcc7a33846ab04138e4f4a1ce0b`，与提交逐字一致。

Cron `--lib` 的 11 项全部通过，包括在保留旧文件描述符副本时，释放账户锁并重入的回归。测试使用私有 crontab 命令和资料根。Nginx 1.22.1（签名 APT 的 `1.22.1-9+deb12u12`）与 Redis 8.6.0（校验官方源码并构建）同时运行，真实 HTTP 和 RESP 通过。两个原生 PTY 独立读写，关闭其中一个后另一个保持原 PID 和会话 ID。最终停止应用后，测试断言服务 PID、端口和终端回收。容器的进程表只剩 init、常驻 sleep 和查看进程的 `ps`。[macOS 同一用例](../macos/mixed-runtime.md)

```sh
cargo test -p flyenv-cron --locked --lib
SHELL=/bin/sh FLYENV_TEST_NGINX=NGINX_BIN FLYENV_TEST_REDIS_8=REDIS_BIN \
  cargo test -p flyenv-application --locked --test workflow \
  services_and_terminal_sessions_stay_independent_and_close_on_shutdown \
  -- --include-ignored --test-threads=1
```

测试用的 Podman rootless 虚拟机使用 3584 MiB、3 CPU 和串行 Rust 构建。初次启动结束时没有持续运行，下一次启动在 CoreOS 初始化用户组文件锁时报错。用已下载的同一镜像重新创建临时实例，文件通过 SSH 复制到独立来宾目录，在同一持续运行的会话内执行测试。源码、镜像、容器、编译产物及资料副本已清理。完整 Linux 工作区和 GTK 发行证据仍按各自源码基准记录。[Linux 工作区](arm64-workspace.md) · [Linux 原生预检](release-preflight-e89b50c.md)
