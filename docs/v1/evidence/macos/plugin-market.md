# 插件市场和安装事务

macOS arm64，FlyEnv c39c72d。使用临时 HOME、合成许可与回环目录。[原版 54 张](original/plugin-market/README.md) 与 [AppKit 20 张及校验和](plugin-market/sha256.txt)。[独立后审](../../reviews/plugin-market-post.md)与[视觉审查](../../reviews/plugin-market-visual.md)。

| 实际执行命令 | 验证范围 |
| --- | --- |
| cargo test --locked --offline -p flyenv-application --lib -- plugins:: licensing::market_flow | 32 项通过。隔离进程经 AppContext、回环 HTTP、系统 7zip 归档与受管目录，覆盖许可拒绝零请求、单源失败、卡片地址或摘要或 API 变化零包请求、坏包、同版回滚和重装、升级、停用重开、卸载保留数据。并发合并、失效目录、保留目录再装、对象作者、清单和回执写失败分别断言。 |
| cargo test --locked --offline -p flyenv-application --test plugin_catalog | 3 项通过，原版清单另跑。 |
| python3 -B tests/parity/verify-original-plugin-catalog.py ../FlyEnv | 13 个原版清单通过。未执行任何插件入口。 |
| node tests/ui/verify-plugin-market-controller.mjs | 45 次模拟请求。分项互斥、过期回复、错误恢复、首次信任、卡片确认参数与同步失败。 |
| python3 -B tests/ui/verify-plugin-market.py --screenshots-dir "$OUT" | 英文 1200×800 浅色、中文 900×800 深色各 13 次回环目录读取，无包请求。实际设置导航、许可对话框取消与确认、空态、来源按钮及回车提交、开关、卸载取消及确认均通过。未激活许可下不下载。 |
| python3 -B tests/ui/verify-settings-local.py --screenshots-dir "$OUT" | 诊断展开、损坏恢复、无效许可拒绝。 |
| python3 scripts/check-wire.py --write --self-test | 64 个类型与 494 个模块方法，负例拒绝。 |
| python3 scripts/check-architecture.py --runtime 及 --self-test | 模块约束与负例通过。 |
| node ../FlyEnv/node_modules/typescript/bin/tsc --noEmit 与 nsh check | 类型与原生构建通过。 |

PH01–14 为已测子集。当前安装成功只写受管文件和状态，启用偏好不代表执行。真实运行、路由、热同步与重启、代理选择、旧安装密钥恢复、开发来源、待删重试、完整 JSON Schema 执行、授权安装的双语窗口仍待验。PH15–25 未据此标记通过。

补充验证：`env PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH" RUSTUP_TOOLCHAIN=stable CARGO_TARGET_DIR=/private/tmp/flyenv-market-cargo CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=3 cargo test --locked -p flyenv-application licensing::market_flow::marketplace_install_reinstall_upgrade_and_uninstall -- --nocapture` 在 macOS arm64 通过。生产路由完成隔离回环下载、摘要校验、坏包回滚、升级、重启和卸载清理。`python3 tests/probes/plugin-loading/run.py` 本轮已构建并打包隔离 Probe.app，但在文件窗口可访问性等待前因当前桌面会话前台为 `com.apple.loginwindow` 退出，未计为 UI 生命周期通过。
