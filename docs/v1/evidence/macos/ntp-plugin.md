# NTP Server 0.1.7 与插件服务交接 · macOS arm64

[固定原版与清单](../../modules/ntp-plugin.md) · [原版窗口](original/ntp-plugin/README.md) · [40 张 NSH 实窗](ntp-plugin/) · [独立视觉复核](../../reviews/ntp-plugin-visual.md) · [独立后审](../../reviews/ntp-plugin-post.md)

## 验证入口

```sh
cargo test --offline --locked -p flyenv-ntp-server
cargo test --offline --locked -p flyenv-ntp-server -- --exact packages::tests::official_catalog_install_cache_reinstall --ignored --nocapture
export FLYENV_TEST_NTP_ARCHIVE="$(cd ../FlyEnv && pwd)/dist/plugins-release/ntp-server-0.1.7.flyenv-plugin"
cargo test --offline --locked -p flyenv-application --lib -- --exact licensing::market_flow::approved_ntp_package_and_host_lifecycle --ignored --nocapture
node tests/architecture/plugin-replacement.cjs
python3 -B docs/v1/evidence/macos/original/ntp-plugin/verify.py
python3 -B tests/ui/verify-ntp-plugin.py --screenshots-dir "$(mktemp -d)"
python3 -B tests/ui/verify-ntp-service.py --pinned --screenshots-dir "$(mktemp -d)"
```

2026-12-16，独立临时根，未使用原版个人安装。Cargo 的 offline 仅限制 Cargo 本身，官方包测试会联网。窗口脚本分别用 --language en 和 zh 执行。

- 模块 13 项离线断言通过，覆盖根目录替换、锁文件、首次创建、冲突、并发、取消、安装和归属。独立后审的三类替换探针通过。插件集成另跑 63 项，前端撤销与迟到结果 7 组。架构 runtime 和 self-test、NSH、TypeScript 通过。wire 64 个 DTO 或枚举、496 个模块方法通过。Clippy 保留已有 ai_cli.rs:255 警告。
- GitHub 目录实取两版，官方 v0.0.3 darwin-arm64 ZIP 2501342 字节，SHA256 为 17a8e14797b84a0592b65145619cb7b74a7af0829d157d21560e63ada0b44f78。首次卸载遇 LICENSE 归属拒绝。加入许可证、说明及两份示例配置指纹后，实测下载、保留随包文件、删除、重开、缓存重装和再次删除通过。
- AppContext 通过回环市场、隔离许可、官方 0.1.7 插件和真实 GitHub 目录安装。已实测端口占用只报本次输出、重试和重复启用保持 PID、错误升级包不影响运行。UDP 实收真实时间、持续走时加七天、冻结到 2030-01-01 UTC。已验配置重启、旧代次拒绝、停用、重装、退出、重开、破坏清单后回收、卸载插件。逐次回绑端口并检查配置和软件保留。18:50 重新联网执行宿主用例，新增的 plugins.json 整体损坏时停止断言也已通过。没有修改系统时间或联系授时服务器。
- 实窗离线脚本 28 图包含单飞、初始化错误、三模式、JSON 和端口错误、保存重开、日志和额外空态。在线脚本英文首次从 Static 实装成功，服务行测试标识误用绝对路径导致超时。修正后 GitHub API 返回 403。双语均使用 --pinned 测试专用已验证摘要跳过目录请求，通过真实下载和解压预装，再由实窗启动服务，复核回环回复、IPv4 与 IPv6 说明、无效配置提示、停止、强删及配置保留，共 12 图。仅改已保存配置以测说明，进程只监听回环。未声称双语全程在线安装。
- 选择差异包括受管收据与软件目录、原生控件和编辑器渲染。共用保存重启控制器仅对 busy 自动再试，没有扩展其他模块重启策略。待验真实多版本下载并行、托盘和分组、运行中市场界面与更新失败恢复。待复跑不带 --pinned 的窗口脚本。旧版用户数据副本迁移另验。
