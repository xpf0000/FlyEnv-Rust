# 快捷命令 0.1.3 · macOS arm64

原版 c39c72d。见[迁移范围](../../modules/command-shortcuts.md)、[原版 36 图](original/command-shortcuts/README.md)、[独立后审](../../reviews/command-shortcuts-post.md)及[视觉核查](../../reviews/command-shortcuts-visual.md)。测试全部使用临时根，不读取旧版个人目录。

## 验证入口

```sh
python3 -B docs/v1/evidence/macos/original/command-shortcuts/verify.py
python3 -B tests/parity/command-shortcuts-window/replay.py
export FLYENV_TEST_SHORTCUTS_ARCHIVE="$(cd ../FlyEnv && pwd)/dist/plugins-release/command-shortcuts-0.1.3.flyenv-plugin"
cargo test --locked --offline -p flyenv-application --lib -- --include-ignored plugins::shortcuts licensing::market_flow::approved_shortcuts
export FLYENV_TEST_WORKER_BIN="${CARGO_TARGET_DIR:-$PWD/target}/debug/flyenv-plugin-worker"
export FLYENV_TEST_MEMORY_ARCHIVE="$(cd ../FlyEnv && pwd)/dist/plugins-release/ai-memory-0.1.5.flyenv-plugin"
cargo build --offline --locked -p flyenv-plugin-worker
cargo test --locked --offline -p flyenv-application --lib -- --include-ignored plugins:: licensing::market_flow
python3 -B tests/ui/verify-command-shortcuts.py --screenshots-dir "$(mktemp -d)"
```

- 固定原版截图校验每种语言各 18 项。直接在迁移版 controller.ts 和 avatar.ts 上回放原版 17 项，加上撤销后旧读取和路径检查、异常桥回包回归，共 19 项通过。后两项替代通知和桥，未调用系统应用。
- Rust 定向 7 项通过，含真实官方包经隔离许可和回环源安装、停用、重开、重装、篡改及卸载。覆盖损坏目录、悬空链接、非法输入、引号、多行、cd 失败禁止执行及启动器取消。插件集成共 63 项通过，含上述 7 项。没有执行包内脚本。应用 Clippy 通过，既有 tests/wire/ai_cli.rs:255 借用警告仍在。
- [原生实窗](command-shortcuts/)英文浅色 1200×800、中文深色 900×800。包含损坏读取与重试、保存失败、编辑、取消、内外滚动、两级排序、重开复核和删除。另测不存在的目录和 1、2、3 列。页面夹具预置安装元数据，真实包安装另由 Rust 工作流覆盖。

## 边界

独立新根保留 version 1 JSON，不导入真实 localForage。原版 registry 对此条目没有发布 URL，回环测试不代表线上下载。系统交接只验证输入、私有 shell 和受控子进程，未实际控制 Finder、Terminal 或改动自动化授权。仍需在隔离桌面验证真实交接、拒绝授权、目录选择和市场停用后重新启用的 UI。
