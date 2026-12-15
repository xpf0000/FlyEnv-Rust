# Git macOS 诊断和受管安装终端

实际 macOS arm64。生产 AppContext 以私有 HOME、ZDOTDIR、包管理器及应用数据根启动。系统中既有的 Git、Homebrew 和 MacPorts 保留。应用测试的安装命令只交给私有可执行夹具。原版、独立后审和运行中的 AppKit 状态各用自己的证据。 [原版](original/git/README.md) · [独立后审](../../reviews/git-post.md)

| 观察 | 结果 |
| --- | --- |
| 登录环境 | 只改 .zprofile，诊断读到不同 bin 及版本 1.2.3 和 4.5.6。Git Path 为实际 which 的输出，SSH 的版本来自 stderr，Git LFS 独立失败。上一代请求被拒绝。 |
| 安装命令 | Official 在私有 brew 执行 install git，显式 Homebrew 使用现有固定 Git formula 路径，MacPorts 执行 install git。运行时同键恢复原 PTY，取消有真实已结束回执。 |
| Homebrew 前置条件 | 真实解析夹具 prefix/Cellar，存在被声明在同一前缀中运行的受监管服务。Official 和显式 Homebrew 都拒绝提交，实测夹具命令日志字节不变。 |
| 分代和重连 | 独立执行转译后的当前 TSX 与 TerminalSession，重放迟到的老检查回执、终态刷新、二次安装请求及读失败。下一代结果覆盖旧检查，终态刷新完成后允许再安装。断线后从原 cursor 恢复同一 PTY 的读取。 |

```sh
cargo test --offline --locked -p flyenv-git --all-targets
cargo test --offline --locked -p flyenv-application --test git -- --nocapture
cargo clippy --offline --locked -p flyenv-git --all-targets -- -D warnings
cargo test --offline --locked -p flyenv-core --lib package_manager::homebrew::tests
python3 scripts/check-wire.py --write --self-test
python3 -B tests/ui/verify-git.py --screenshots-dir OUTPUT
python3 scripts/check-architecture.py --runtime
```

真实系统 Xcode 提示、系统安装与旧版代理设置叠加仍需对应环境。通用 MCP 消费另验。

## 正常 AppKit 窗口

英语 1200 × 800 浅色展开，中文 900 × 800 深色折叠。隔离环境只改 .zprofile，刷新从 2.91.1 变成 2.91.2。长路径 hover 显示完整提示，移开消失。切换为缺失后，Official 与显式 Homebrew 在夹具中完成。MacPorts 在回页时仍为同一会话，命令只记录一次，取消后回到安装选择。中文另验证终态「确定」。Homebrew 前置条件专项 5 项通过。

| 状态 | 英语 | 中文 |
| --- | --- | --- |
| 诊断 | [EN](git/en-diagnostics.png) | [中文](git/zh-diagnostics.png) |
| 缺失 | [EN](git/en-missing.png) | [中文](git/zh-missing.png) |
| 运行 | [EN](git/en-running.png) | [中文](git/zh-running.png) |
| 完成 | [EN](git/en-completed.png) | [中文](git/zh-completed.png) |

第一列的左边距由 Element Plus 的 table.scss 第 195 行 .cell 左侧 12 点和 General.vue 内层 span 的 24 点相加。原生终端滚动条轨道随系统显示。系统写入与原生窗口夹具的证据范围分别记录。
