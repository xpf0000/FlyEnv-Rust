# Consul 预编译版本的 macOS 验证

对应 [CS1–4 前审](../../reviews/consul-sources-pre.md)。基线 FlyEnv-Rust `0829411457f6419477eb7b6955d0de9905caff2d`，原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。本工作区和原版起始均干净。对照原版 `Consul/Index.vue`、`VersionManager/static`、`src/fork/module/{Consul,ETCD}/index.ts` 的 `_fetchOnlineVersion` 与静态 ZIP，已读 `a9fe07d5` 安装状态修复及 `63e1377a` 的删除断言，未在原版运行测试。

- **REUSE**。模块实例持有 Transfer、版本目录、跨页进度和运行服务，复用进程监管和版本探测缓存。按原版 POST 查询，架构隔离、非空缓存一小时。版本和官方 URL 必须匹配本机 macOS 发行包。只安装 HashiCorp 预编译 ZIP。
- **ADAPT**。以 `consul/packages/consul-<version>/consul` 标识本版安装，`consul/cache/consul-<version>.zip` 存归档。安装任务捕获目录身份、模块租约和版本。重复与并发提交拒绝，缓存须通过发布方 SHA256SUMS，坏缓存重取。只有版本探测成功、收据落盘且未取消才发布。失败回收暂存，离页继续，退出取消及等待任务回收。完成后刷新已装列表及来源，刷新失败不重做安装。
- **ADAPT**。删除与模块操作及下载互斥。运行实例仅可在确认身份不变且 bin 一致时由原有监管路径停服。重验根目录、目标目录、bin 与收据，提交后清理失败报告残留路径。外部安装、归档、配置和数据目录独立保留。
- **验证入口**。`cargo test --locked -p flyenv-consul --test static_packages` 在接入前按预期失败，原因为缺少 Static provider。

## macOS 15.0.1 arm64 实测

在独立数据根和 Cargo 目标目录执行，调试符号、增量编译均关闭。未安装系统包，未写用户环境，未编译 Consul，未使用特权。

1. `cargo test --locked -p flyenv-consul --test static_packages official_release -- --ignored --nocapture` 在原版 API 得到 7 行，实际下载 [Consul 2.1.1](https://releases.hashicorp.com/consul/2.1.1/consul_2.1.1_darwin_arm64.zip) 74,527,196 字节，损坏缓存重取成功。核对 [SHA256SUMS](https://releases.hashicorp.com/consul/2.1.1/consul_2.1.1_SHA256SUMS) 与本地 `LC_ALL=C shasum -a 256` 均为 `f8ab4b38edbabb4fe789491e007711122d47a4ef3c60f81cf1d82f3ce071bad2`。包内 `consul` 和 `LICENSE.txt`。扫描确认版本、bin、安装目录与 PoC 来源，卸载后重新打开模块，复验摘要、ZIP 下载量 0 字节，第二轮安装和删除成功，拒绝重复删除。两轮合计 161.11 秒。可指定 `FLYENV_TEST_CONSUL_VERSION`，设置 `FLYENV_TEST_CONSUL_KEEP_ZIP` 为临时目录可保留一份已验证 ZIP 做下一项测试。
2. `FLYENV_TEST_CONSUL_ZIP=<临时目录>/consul-2.1.1.zip cargo test --locked -p flyenv-consul --test static_packages replacing_the_receipt -- --ignored --nocapture` 使用上项预置归档和发布方在线摘要，5 个动态回环端口启动真实 Consul。PID 32638，补充未知内容保护后复测 PID 34959。未确认直接删除、只换收据再沿用旧确认及刷新目录后沿用旧确认均拒绝，原 PID 和 bin 保留。以新身份确认后按 bin 停服再删除，保留配置、数据中的 node-id 和 ZIP。未用 GUI。
3. `cargo test --locked -p flyenv-consul -p flyenv-core -p flyenv-etcd` 常规测试 47 项通过，6 项默认忽略，其中本次两项新增真实测试已单独执行。覆盖无效版本、错误架构、摘要缺失与冲突、链接、未知内容、旧确认、缺 bin、取消回收。原 Etcd 回归覆盖换根、换目录、权限错误、提交后清理失败。保留原 Etcd 目录布局、收据格式和发布策略。未重跑 Etcd 网络下载。
4. 三个 crate 的 `cargo fmt --check` 和 `cargo clippy --locked --all-targets -- -D warnings` 通过。`python3 scripts/check-migration.py --original <原版仓库> --self-test` 7 项通过。架构自测通过。此独立分支的 `python3 scripts/check-architecture.py` 仅缺 Consul 配套 TSX 注册，合并应用与界面后仍需复跑。
5. `ohmyrust doctor` 无阻断，部分可选工具缺失。分目录 audit 中 Etcd 与 core 的 download 子目录各 100，Consul 95，Drop 输出 shutdown 失败诊断有一条 PRINTLN_IN_LIB 警告。全 core audit 仍在未改动的 `tests/log_rotation.rs`、`src/package_manager/catalog/tests.rs`、`src/service.rs` 报 5 个错误，未宣称整体通过。

当前验证限 arm64，未实测 Intel Mac、跨页 GUI、双版本选择回退或应用代理设置。使用共享 HTTP client，目录和 ZIP 缓存不等于可完全离线重装。发布方摘要仅在同一模块实例中按完整 URL 保留一小时，重启后即使 ZIP 仍在也需访问 HashiCorp 核实 SHA256SUMS。首次目录请求返回空时不写缓存。
