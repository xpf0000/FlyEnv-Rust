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

## 独立插件包

2026-12-17，macOS 15.0.1 arm64，NSH 0.8.1。从[快捷命令源码](../../../../plugins/command-shortcuts/)构建两个本地实验版本 1.0.0 和 2.0.0。它们共用迁移自官方 0.1.3 的业务代码，通过前端与 Rust 进程的构建标识核对版本。两个版本均未发布。

在仓库根执行 `python3 -B tests/probes/plugin-loading/run.py command-shortcuts`。如需保存窗口图，可将环境变量 `FLYENV_PROBE_SHOTS` 指向空目录。实验窗口上方为测试工具栏。

| 步骤 | 本次结果 |
| --- | --- |
| 构建 | 先运行宿主，再编译 TSX 分块、内联图标、编译 Rust 并打包为 7z。两个包分别为 624502、624524 字节。 |
| 下载和使用 | PID 88153 通过回环 HTTP 安装，创建含空格和单引号的路径，保存两行命令。后端文件为 fork/command-shortcuts.plugin，两版均通过 codesign 校验，签名为 ad-hoc。 |
| 拒绝错误更新 | 截断的下载被摘要校验拒绝。摘要正确且默认导出无效的前端被撤销。旧版页面与原始存储均保留。 |
| 更新 | 同进程装入第二版，只有新版目录和分块保留。打开旧命令，将说明从 Print directory 改为 Updated directory。ID 和多行原文保持一致。 |
| 重启、卸载、重装 | PID 88348 读回修改并卸载。目录、分块和注册文件均消失。PID 88367 重启没有入口，重新安装第一版后恢复编辑过的数据，再次卸载通过。 |
| 宿主 | 可执行文件、主界面包和管理程序的联合摘要保持为 `0ba875fc2d9ab23915d619838273a4e795fb28b475746a365424eba9c7876bd0`。 |

独立前审强调不得放宽正式包身份检查。后审确认宿主仍保留原有静态入口、权限及锁。独立视觉审查核对了[空态](command-shortcuts/standalone-empty.png)、[目录和操作图标](command-shortcuts/standalone-catalog.png)、[多行命令编辑](command-shortcuts/standalone-edit.png)，1200×800 下控件完整可见。实验宿主使用 NSH 预编译 runner，需显式引用 Dialog、Input、Tooltip 以防打包时裁剪。两条 worker 路径已预授权。未运行预设命令，未验证正式宿主动态加载、公网分发、第三方隔离或进程中断恢复。

回归通过 19 项前端测试、7 项 Rust 测试（含固定原版归档）、插件替换回归、TypeScript 和迁移清单检查。提交内容在隔离检出中通过全仓架构检查及架构自测。本地工作树另有进行中的 flyenv-llama-cpp，其模块清单待补。ohmyrust 全仓扫描有 350 个错误，本次插件和实验目录未被报告。

在当前工作树执行 `nsh build --release` 成功，Rust 扩展 flyenv-native 与 App.tsx 均完成构建。NSH 跳过不支持的 @font-face，未生成发行安装包。

### 2026-12-19 复跑

在当前工作树再次执行 `python3 -B tests/probes/plugin-loading/run.py command-shortcuts`，macOS arm64 通过。此次构建生成 626734 字节和 626941 字节的本地 7z 包，回环 HTTP 共收到四次请求。安装 1.0.0、摘要错误更新、无效页面更新、成功切换到 2.0.0、重启读回、卸载、重装 1.0.0 和再次卸载全部通过。实验仍使用预编译 NSH runner，两个 Rust worker 通过 `codesign --verify`，签名为 ad-hoc。该结果补充了 2026-12-17 的同一流程证据，不改变正式宿主动态加载、公网分发、第三方隔离和中断恢复仍待验的结论。
