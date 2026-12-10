# A7 回归与性能

2026-12-10，Apple M1、macOS 15.0.1、Rust stable 1.100.1、NSH 0.8.1、ohmyrust 0.2.1。A6 基线为 6c97109。所有服务使用独立数据根、配置、PID 与回环端口。表中将真实外部程序与 fixture 分列。[命令、耗时及退出码](evidence/A7.7/commands.tsv) · [复现方法](evidence/A7.7/README.md)

| 范围 | 实际验证与结果 |
|---|---|
| Nginx | 7 个 workflow 测试通过。扫描现有二进制；真实下载 16,384 字节后取消，重试收齐 1,825,696 字节并匹配 GitHub 的 SHA-256。安全发布、HTTP、启停重启、端口冲突、检查失败、revision、轮转/截断/UTF-8、卸载和异常宿主退出均有断言。AppKit 完成实际下载、编辑、保存、检查、HTTP 200、日志、外观以及同目录重启。[Rust](evidence/A7.7/cargo-test--p-flyenv-application---locked---test-workflow------include-ignored---nocapture---test-th-run3.log) · [AppKit](evidence/A7.7/python3-scripts-verify-workflow.py---screenshots-dir-docs-architecture-a7-evidence-A7.7-ui-run2.log) |
| Redis 与 Nginx | opt-in AppKit 同时获得 RESP PONG 与 HTTP 200。Redis 配置 timeout=23 可重读，日志和端口独立，停止 Nginx 后 Redis 仍响应，最后两个端口均关闭。Rust 还验证占用端口、真实重启 PID 改变和托管目录保护。[原生双模块](evidence/A7.7/python3-scripts-verify-redis.py---screenshots-dir-docs-architecture-a7-evidence-A7.7-redis.log) |
| 能力与调度 | scan-only、项目状态与非服务工具使用测试注册表；实际 AppKit 读取注册信息和 Nginx 两项专有操作。64 个模块的确定性调度、并发首次激活、失败重试、隐藏后跟踪和释放已复测。8 个并发读取同一指纹仅运行一次 loader，更换二进制、额外解析规则、执行中修改、删除和重试有独立断言。[A7.2](GATE-A7.2.md) · [调度计数](evidence/A7.7/node---experimental-transform-types-tests-architecture-scheduling.mjs.log) |
| 终端与包任务 | 同一业务 key 在 Nginx、Redis、全局 Shell 之间保持三条会话。分别写入标记、跨页恢复、关闭一个、在另一个继续执行，退出码为 7、3、11。Rust 验证 TTY、resize、Ctrl+C、输出边界及结束顽固前台作业，真实 brew 版本查询通过。原生拖选前后，指定行区域两版均有 4,642 个像素发生变化；headless Unicode 粘贴驱动真实 shell 输出「已粘贴0039」。[身份与重试](GATE-A7.4.md) · [拖选区域](evidence/A7.7/terminal/selection.tsv) · [粘贴日志](evidence/A7.7/python3-tmp-flyenv-a7-guided.py-paste.log) |
| 关闭与资源回收 | 真实挂起探测取消、宿主异常结束、同组后代消失、无关进程仍存活；正常探测保留 stdout、stderr 和原退出码。测试验证拒绝迟到启动、未知结果、重复退出、失败重试及未保存文档取消退出。[A7.5](GATE-A7.5.md) · [最终平台回归](evidence/A7.7/cargo-test--p-flyenv-platform---locked------nocapture.log) |
| UI 及偏好 | 16 个 macOS NSH 测试文件共通过 17 项。独立原生工作流还检查配置、深色模式、主题色及中文重启。沿用 A6 的十幅视图及尺寸对比，变化像素比例为 0.1628%–0.4107%；包括动态内容及测试路径。五轮 AppKit 驱动测得切到服务/配置的中位数 187/216 ms，A6 为 209/224 ms。[截图统计](evidence/A7.7/ui/pixel-diff.tsv) · [驱动日志](evidence/A7.7/python3-tmp-flyenv-a7-guided.py-shell.log) |
| 工程与发行 | workspace 52 passed、5 ignored；5 个有条件用例均另行显式运行通过。fmt、check、Clippy、NSH check、协议样本、动态边界负例和 actionlint 均通过；Release 重新解压、严格验签通过。Hosted CI 待该提交实际进入远端。[发行摘要](evidence/A7.7/release.txt) · [协议与 CI](GATE-A7.6.md) |
| ohmyrust | doctor、audit、deps 均退出 0；deps 报告 15 组重复依赖。手写范围扫描 57 个 Rust 文件，零 findings。全树 strict 退出 2，最终运行中的 42 项警告都来自 NSH 生成 runner；fmt、Clippy、test、deny、machete 各自通过。首次 deny 的网络错误和修复过程保留在命令收据。 |

## 性能样本

同一设备、两个本地 Release 包、独立的数据根。启动记录从创建进程到出现窗口，每组取三次的中位数。服务页每轮五个样本。两种顺序的 before 均指 A6，after 均指 A7。[正序原始数据](evidence/A7.7/performance/service-only/) · [逆序原始数据](evidence/A7.7/performance/reverse-service/)

| 中位数 | A6 → A7 顺序（A6 / A7） | A7 → A6 顺序（A6 / A7） |
|---|---:|---:|
| 首窗 ms | 224.8 / 211.0 | 216.0 / 217.1 |
| 空闲服务页 RSS KiB | 84,800 / 83,904 | 85,248 / 84,480 |
| 空闲 CPU % | 0.3 / 0.0 | 0.3 / 0.0 |

交换顺序后首窗差异改变方向。单独按 A7、A6、A6、A7 启动四次，服务宿主 RSS 为 80,016、84,656、84,592、83,808 KiB，physical footprint 为 31,810、32,114、32,066、32,210 KiB。A6 历史曾在两种 Release 包都测到约 83,000 或 296,000 KiB 的 RSS 档位。本轮四次均在低档附近，高档触发条件仍未知。[本轮 footprint 及 RSS](evidence/A7.7/performance/memory-check/summary.tsv) · [A6 原始复查](../evidence/A6/performance/memory-check/README.md)

| AppKit dev 宿主与子 shell 合计（MiB） | 0 会话 | 1 会话 | 5 会话 |
|---|---:|---:|---:|
| A6 footprint / RSS | 17.91 / 64.61 | 23.16 / 68.95 | 35.83 / 84.36 |
| A7 footprint / RSS | 19.06 / 73.69 | 24.17 / 75.08 | 36.64 / 87.33 |

终端对照使用相同尺寸 dev harness，每档五次，逐次断言实际子进程数，关闭后为零。5 个会话相对各自空宿主的 footprint 增量为 A6 17.92 MiB、A7 17.58 MiB。两版各一次宿主启动，不能从绝对 RSS 的变化推断原因。[本轮样本](evidence/A7.7/terminal/memory.csv) · [A6 样本](../evidence/A6/terminal/memory.csv)

真实 128 MiB 日志，读取有界的 64 KiB JSON 尾部，31 次 warm Rust 样本在 A6 基线的 median/p95 为 1,675/1,969 µs，A7 为 1,723/1,943 µs。托管日志完整渲染、轮转和增量功能另外通过。桌面锁定期间 Release 导航无法取得配置与日志控件，缺这两个页面的同模式 CPU、RSS 及端到端日志渲染时长。[A6 后端样本](evidence/A7.0/cargo-test--p-flyenv-application---locked---test-workflow------include-ignored---nocapture---test-th.log) · [A7 后端样本](evidence/A7.7/cargo-test--p-flyenv-application---locked---test-workflow------include-ignored---nocapture---test-th-run3.log)

## 未验与责任边界

- 屏幕锁定时，物理拼音按键守卫无法取得目标窗口焦点。A7 本次原生 IME 复验未完成；A6 曾在真实输入法和 PTY 中断言两行「你好」。解锁的 macOS 测试桌面需要补做物理 IME、候选窗定位与系统剪贴板往返，并重跑完整 Release 页面性能脚本。[A7 守卫记录](evidence/A7.7/python3-tmp-flyenv-a7-ime.py-run3.log) · [A6 实测范围](../evidence/A6/terminal/README.md)
- Windows、Linux 本轮均未构建、未运行平台测试、未运行 GUI。Windows Job Object、Linux 进程树与桌面集成、Helper 授权、第三方插件装卸及签名公证都需要对应环境。系统级 Homebrew 安装/卸载未执行。内置模块继续通过受信任注册表接入。
