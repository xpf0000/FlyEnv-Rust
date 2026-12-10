# IN_PROGRESS

固定原版 c39c72d，开发起点 A8.6。注册清单核对 174 个入口（含 71 个内置模块、38 个工具和 14 条插件目录记录），逐项行为仍在展开。W1 正在进行，未构建 V1 发行候选。Release 硬条件见 RELEASE-CHECKLIST.md。

| 可恢复的工作 | 真实结果与待办 |
| --- | --- |
| 常用配置 | 九项与源码共享草稿。隔离文件逐字比对，仅目标指令改变。已实跑默认/导入等操作相关的 AppKit fixture、实际重开恢复模式及默认模板，已拍四列、两列与中文深色。剩余系统选择器、Finder、服务自动重启及原版完整双窗比对见评审。 |
| 静态版本 | 默认 Nginx 入口安装 1.28.0 与 1.27.4，确认 SHA 和两个实际可执行版本；取消/重试、重启、取消与确认卸载均已跑通。单一静态表工作包通过，其他安装来源、软件和平台需独立验收。 |
| 日志 | 两种实际文件、原生阅读器、轮转、缺失/空文件、清空确认及失败身份已核实。完整 Nginx 流程首次找不到收起后的路径，恢复次级路径展示后复测，HTTP 200、配置、日志、服务停止与重启偏好通过。Finder 实际选中项及 Windows/Linux 待验。 |
| 壳层及服务表 | 壳层首段在两类选中状态与 959/960/961 点宽度上通过 AppKit 验证，独立前后审见 reviews/shell-post.md。系统拖动、托盘、启动组及显隐持久化仍待验。安装表首段前审通过，正在接入真实路径操作。 |
| 后续产品 | 正式 Redis 前置调查见 reviews/redis-pre.md。当前仍是 harness。其余 W2–W9、Helper 和旧数据副本验证、全量性能与发行均待完成。 |

本轮集成实测 fmt、locked workspace check/test、Clippy、NSH、架构运行时和负例、wire、调度及完整性检查通过。ohmyrust strict 退出 2，42 条警告均来自生成的 .nsh runner；其 fmt、Clippy、test、deny 和 machete 分项通过。修改后的提交应重新验证。

从当前 Git 状态和 MIGRATION-TRACKER.json 恢复。先按 README 将 rustup 放在 PATH 前部。本机系统 rustc 1.86 无法构建 NSH，rustup stable 为 1.100.1。运行 `python3 scripts/check-migration.py --self-test`，按各条 purpose 读原版、评审、证据与最近失败。离线配置复测用 `python3 scripts/verify-workflow.py --common-fields-only --screenshots-dir /tmp/flyenv-v1-conf-images`。Nginx 完整流程去掉 --common-fields-only，使用本机既有网络代理及回环 NO_PROXY。所有脚本均使用隔离数据目录。
