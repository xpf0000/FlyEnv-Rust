# IN_PROGRESS

固定原版 c39c72d，开发起点 A8.6。注册清单核对 174 个入口（含 71 个内置模块、38 个工具和 14 条插件目录记录），逐项行为仍在展开。W1 公共界面和 W2 正式 Redis 正在集成，未构建 V1 发行候选。Release 硬条件见 RELEASE-CHECKLIST.md。

| 可恢复的工作 | 真实结果与待办 |
| --- | --- |
| 常用配置 | 九项与源码共享草稿。隔离文件逐字比对，仅目标指令改变。已实跑默认/导入等操作相关的 AppKit fixture、实际重开恢复模式及默认模板，已拍四列、两列与中文深色。选择器与 Finder 在锁屏下仍待验。配置写后重启已集成到 main（6f6e71d）。实测 Nginx 新 PID 返回更新后的 HTTP 内容，Redis 新 PID 返回新的 timeout；关闭或手动停止可以撤销在途重启，见 [独立后审](reviews/conf-restart-post.md)；原版真实组件和新版的同数据对照见 evidence/macos/original/README.md。 |
| 静态版本 | 默认 Nginx 入口安装 1.28.0 与 1.27.4，确认 SHA 和两个实际可执行版本；取消/重试、重启、取消与确认卸载均已跑通。Homebrew/MacPorts 只读目录已合入 main（22001fa），Nginx/Redis 各两种来源在真实 macOS 窗口与系统剪贴板核对。失效回退、Homebrew 别名及环境复用均已修复。四次跨模块选择新增子进程 0 个，见[平台来源后审](reviews/version-sources-post.md)。 |
| 日志 | 两种实际文件、原生阅读器、轮转、缺失/空文件、清空确认及失败身份已核实。Nginx 完整实测 HTTP 200、配置、日志与偏好重开；与 Redis 双进程实测 RESP PONG、CONFIG GET、独立停止与三 PTY。缺失、零字节及非空的颜色、字号、行高已按原版实际 Monaco 回归，见 [视觉后审](reviews/log-parity-post.md)。Finder 实际选中项及 Windows/Linux 待验。 |
| 壳层及服务表 | 壳层首段在两类选中状态与 959/960/961 点宽度上通过 AppKit 验证，独立前后审见 reviews/shell-post.md。新增的 Settings→Module 已验证真实窗口、磁盘锁失败和重开。普通 Nginx 隐藏前后仍响应 HTTP，退出确认后原 PID 及端口回收。后审发现并修正初次加载可能提前构造隐藏模块，独立复验冷启动无 Nginx 页面或数据目录。首启八组预设、落盘失败重试及重开已在 AppKit 实测。修复读错重试的导航后，独立审查验证九个正常窗口，Apply/All 返回业务页，Custom 打开模块设置，见[首启后审](reviews/onboarding-post.md)。系统拖动、托盘及真实启动组待验。安装表已接入模块目录操作及失败行，两个同版本独立路径的选择、备注、移除扫描目录和重开通过。独立后审后保留 Finder 最终打开位置与选择器待验。 |
| 后续产品 | 正式 Redis 前置调查见 reviews/redis-pre.md。正式入口已使用逐主版本文档及数据目录，保留原 harness 单独运行。真实 7.2.1、8.6.0 的 Rust 回归与 RDB/AOF 恢复通过，正式 App.tsx 已完成两版本配置填写、日志读取、启动/停机、RDB 恢复、未选行启动及重开，见[运行证据](evidence/macos/redis-product.md)。已有口令及轮换在两个主版本均通过真实 AUTH 与受管重启复查，见[认证实测](evidence/macos/redis-auth.md)。Commander 正在接入。显式选择已接入 Redis 私有偏好，新数据根、选择、重开及使用前再次校验见 [运行证据](evidence/macos/redis-selection.md)。Node 首段在正常应用实测两份 22.x、坏程序、目录与备注、跨页和重开，[安装表记录](evidence/macos/node-installed.md)。项目登记与 package.json 抽屉已在正常窗口实测，见[项目登记](evidence/macos/node-projects.md)及[依赖和脚本列表](evidence/macos/node-package.md)。Node 普通前台监管通过两套运行时的真实 HTTP 并发测试，组控与修改运行中项目的核验继续。其余 W2–W9、Helper 和旧数据副本验证、全量性能与发行均待完成。 |

上一集成点实测 fmt、locked workspace check/test、Clippy、NSH、架构运行时和负例、wire、调度及完整性检查通过。ohmyrust strict 退出 2，42 条警告均来自生成的 .nsh runner；其 fmt、Clippy、test、deny 和 machete 分项通过。新增的目录探测计数回归已通过。首启引导的落盘、竞争提交与旧数据兼容已通过公开路由测试；首启显式释放文件锁后连续 100 轮 onboarding 路由测试通过，独立复跑 30 轮通过。正式 Redis 集成后 workspace test、Clippy、架构与 wire 门禁通过。

从当前 Git 状态和 MIGRATION-TRACKER.json 恢复。先按 README 将 rustup 放在 PATH 前部。本机系统 rustc 1.86 无法构建 NSH，rustup stable 为 1.100.1。运行 `python3 scripts/check-migration.py --self-test`，按各条 purpose 读原版、评审、证据与最近失败。离线配置复测用 `python3 scripts/verify-workflow.py --common-fields-only --screenshots-dir /tmp/flyenv-v1-conf-images`。Nginx 完整流程去掉 --common-fields-only，使用本机既有网络代理及回环 NO_PROXY。所有脚本均使用隔离数据目录。
