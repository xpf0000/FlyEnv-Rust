# Linux arm64 工作区与真实服务

2026-12-12 在本机隔离虚拟机执行。源码来自 `49fcf4bd80eb7911d31d85b59b49e6054c490a84` 的 Git 归档，并同步 `7cbc64f1419c97fb7e30fdc0bd321931fddea339` 中修改的三个 Rust 文件。包目录测试调整于完整工作区测试后单独复跑。

| 环境 | 实际值 |
| --- | --- |
| 内核 | Linux 6.15.10-200.fc42.aarch64，Fedora CoreOS Podman 虚拟机 |
| 用户空间 | Debian 12 arm64，镜像摘要 `sha256:6757e19ce30d85d3a0bcbdcbdd629812e31e1ccc6e19a996e04a30777df51a8a`，glibc 2.36 |
| Rust | 1.100.1，aarch64-unknown-linux-gnu。离线依赖副本来自原 Cargo.lock。 |
| 权限和数据 | 普通用户 UID 1000、umask 022。源码、库、临时目录、应用根、旧数据根及回环监听均在测试虚拟机。 |

### 工作区结果

从仓库根执行。原生 Linux 用户会话由系统回收孤儿进程。若放在测试容器内，使用带正常子进程回收的 init，测试进程使用普通用户。此次容器以 `sleep infinity` 常驻，正式复跑由调用 `PR_SET_CHILD_SUBREAPER` 的 Python 父进程执行 `waitpid(-1, 0)`，以回收被重新收养的进程。

```sh
export CARGO_INCREMENTAL=0
export FLYENV_POC_HOME="$(mktemp -d)"
export FLYENV_DATA_ROOT="$(mktemp -d)"
cargo check --workspace --locked
cargo test --workspace --locked --no-fail-fast -j 1
```

实跑 Cargo 命令另有 `--config /work/vendor-linux-config.toml` 及 `--offline`，对同一锁文件使用本地副本。最终工作区检查退出 0。工作区测试退出 0，212 项通过，58 项有显式 opt-in 前置条件。计数汇总 130 个顶层测试程序和 doc-test 组的最终摘要。Redis 与 platform 聚焦单元测试在 Linux 和 macOS arm64 均为 29 项通过；macOS arm64 的两 crate Clippy `--all-targets -- -D warnings` 退出 0。包目录测试的 macOS 专属导入补上平台条件后，Linux 聚焦用例另行复跑，1 项通过。

早期并行构建在 2383 MiB 来宾内存中触发内核 OOM，串行构建完成。以 root 且无 init 回收执行的首轮有 11 条失败，失败包括权限断言和已退出后代残留。采用普通用户及回收代理后，九条失败回归通过，剩余两条分别涉及文件权限和测试等待时机。

- Redis 匿名配置在 Linux `O_TMPFILE` 上实际为 `0644`、链接数 0，原单元断言失败。现在在写入任何配置前把打开的文件显式设为 `0600`，步骤失败则返回错误；Linux 与 macOS 均通过原有短写、flush 失败、模式及无目录项断言。认证与监管继续走同一条启动路径。[已有独立审查与 macOS 认证结果](../../reviews/redis-auth-post.md)
- 环境预热测试原本在 `close` 返回后立即断言后代 PID 消失。Linux 由收养者异步回收，测试现在在两秒内等待同一个 PID 返回 `ESRCH`。相邻扫描预算、运行期退出和 PTY 孤儿回归均纳入 Linux 工作区复跑。

### Redis 7.2.12 与 8.6.0

源码来自 Redis 发布归档。按发布者校验两份 SHA-256，分别为 `97c60478a7c777ac914ca9d87a7e88ba265926456107e758c62d8f971d0196bc` 和 `d7e5f65f0bb0b4753d0cf98a60f5409a7c9b430ff8ac3397d336260cf64e5a6e`。用 `make -j 2 MALLOC=libc BUILD_TLS=no OPT=-O1 redis-server` 构建两个真实 arm64 ELF，测试仅在回环连接。[Redis 发布校验表](https://github.com/redis/redis-hashes/blob/master/README)

将其中一个 `redis-server` 的目录加到测试进程 PATH，并设置 `FLYENV_TEST_REDIS_7`、`FLYENV_TEST_REDIS_8` 为两个真实二进制的绝对路径。复现入口为 `cargo test -p flyenv-redis --locked --test instance --test major -- --include-ignored --test-threads=1`。本次直接执行上述锁定工作区生成的 `instance` 与 `major` 两个测试程序，参数相同。`instance` 2 项与 `major` 6 项通过，均退出 0。第一次未把程序加到 PATH，导致 `instance` 扫描为空，补全此前提后复跑。

真实后端验证了双 major 文档与数据隔离、RDB/AOF 重开后读取、冲突端口、选中项变化中止迟到重启、私有 Unix socket 的认证就绪、匿名 PING 被拒、AUTH 后读写、保存轮换时新 PID 和旧口令失效。停止后节点监听均关闭，进程表无新的 Redis PID。工作区中原有六项认证、私有文件和其他 Redis 单元测试单独通过。

### Nginx 1.22.1

Debian arm64 包版本 `1.22.1-9+deb12u12`，APT 根据签名索引获得并仅解包。Linux 应用后端通过正式 JSON 路由扫描、检查配置、启动后返回实际 HTTP，验证日志与独立端口冲突。另一个用例杀掉隔离的应用子宿主，实际监听释放。两个测试退出 0，进程表无新 Nginx PID。早期无 init 容器遗留的 Redis 与 Nginx 各一个 `Z` 进程均属于旧轮次，随临时虚拟机删除。

```sh
cargo test --locked -p flyenv-application --test workflow \
  service_uses_its_own_process_http_logs_and_conflict_errors -- --ignored --exact --nocapture
cargo test --locked -p flyenv-application --test workflow \
  abrupt_host_exit_releases_own_listener -- --ignored --exact --nocapture
```

### 仍待验证

Linux 图形窗口、桌面集成、安装及发行包为 `NOT_RUN`。这里的 Debian 12 容器未装 GTK，且 glibc 版本低于预构建 NSH v0.8.1 的 Linux 要求。Windows 与 Linux x64 也未实测。Linux arm64 锁定工作区已列入 GitHub Actions，`ubuntu-24.04-arm` 对应 GitHub 托管 ARM64。已在本机解析工作流并检查 shell 语法，远端工作流尚未运行。Redis 权限改动的独立补审仍待进行。[NSH v0.8.1 平台要求](https://github.com/longbridge/nsh/blob/v0.8.1/website/docs/installation.md) · [GitHub 托管 Runner](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)
