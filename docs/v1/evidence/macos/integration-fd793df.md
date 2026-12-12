# 主线集成回归 fd793df

2026-12-12，macOS 15.0.1 arm64，Rust 1.100.1，普通用户，隔离数据根及单编译任务。`fd793df511a9e884d051be156983b96f72194cab` 的完整测试覆盖 140 个目标，228 项通过，60 项按各自前置条件跳过。锁定工作区检查、全目标 Clippy、NSH check、迁移清单 7 项、架构运行时及负例、wire 的 39 个 DTO/枚举和 102 个模块方法均通过。

修复前的完整测试为 226 项通过、1 项失败、60 项跳过。Cron 的私有拒绝读取用例先得到 `inUse`。追加的描述符回归稳定复现锁持有范围延长，修复后 Cron 11 项和 15 次并行复跑通过。[Cron 修复与前后行为](cron-unix-scheduler.md)

同一轮还从正式应用后端显式运行真实安装。Nginx 1.27.5 的保存后重启回归 1 项通过，检查实际 HTTP、端口占用、旧代撤销与退出。Redis 的 `instance` 2 项及 `major` 6 项通过，覆盖真实 RESP、认证、口令轮换、回环端口冲突、RDB/AOF 重开、选择变更和资源回收。这批真实服务测试发生于 `791c8ea`，之后的生产改动为 Cron 锁回收。

Redis 7.2.12 从官方源码归档构建，SHA-256 `97c60478a7c777ac914ca9d87a7e88ba265926456107e758c62d8f971d0196bc`。使用 `make -j 1 MALLOC=libc BUILD_TLS=no OPT=-O1 redis-server`，把 Git 查找边界设在私有构建目录。Redis 8.6.0 使用既有 Homebrew arm64 服务程序。测试临时实例退出后确认既有 Redis 进程仍在，Redis 源码、归档和编译副本已清理。[发布校验表](https://github.com/redis/redis-hashes/blob/master/README)

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked --no-fail-fast -j 1
cargo clippy --workspace --all-targets --locked -- -D warnings
nsh check
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
python3 scripts/check-wire.py --self-test
python3 scripts/check-migration.py --original ../FlyEnv --self-test
cargo test -p flyenv-application --locked --test config_restart -- --include-ignored --test-threads=1
FLYENV_TEST_REDIS_7=REDIS7_BIN FLYENV_TEST_REDIS_8=REDIS8_BIN \
  cargo test -p flyenv-redis --locked --test instance --test major -- --include-ignored --test-threads=1
```

上述实装从后端运行。包含此次 Cron 修复的 macOS 发行归档已重建并开窗。解锁后两次包内 Nginx 均通过真实 HTTP、配置及选择重开和正常退出。[打包与原生窗口证据](release-preflight-fd793df.md)
