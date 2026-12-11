# 主线集成回归 62d4bf4

macOS arm64、Rust 1.100.1。锁定依赖的工作区检查通过。完整测试复跑退出 0，227 项通过、60 项按各自前置条件跳过，覆盖 140 个测试目标。单机服务、真实镜像、包下载、签名 Helper 和其他平台均需各自证据。Clippy 全工作区和所有目标、NSH check、架构运行时与反例通过，wire 核对 39 个 DTO/枚举和 102 个模块专属方法。注册调度测试核对 64 个入口时首窗只构造、扫描和查询一个模块，隐藏运行服务每次 tick 一次请求，退出后无轮询定时器。

首次完整构建耗尽磁盘，四个链接后的测试文件不完整，第一次复跑的 `apache_service` 遇到无法执行。回收已退役的 NSH 生成缓存，删除四个体积不超过 4 KiB 且没有执行权限的中间测试文件，原命令重新编译后通过。保留旧版 A8.6 基准构建、已打包产物和用户数据。Maven SDKMAN 的正常窗口实测见对应独立命令。[SDKMAN 窗口证据](sdkman-actions.md)

```sh
cargo fmt --all -- --check
cargo check --workspace --locked --offline
cargo test --workspace --locked --offline --no-fail-fast
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
nsh check
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
python3 scripts/check-wire.py --self-test
python3 scripts/check-migration.py --self-test
node --experimental-transform-types tests/architecture/scheduling.mjs
```
