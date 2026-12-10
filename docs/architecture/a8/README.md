# Gate A8 已安装版本查询

本轮以新版版本查询任务书为准。产品验证覆盖 macOS arm64 上的 Nginx 和 opt-in Redis。后续接入模块先查[版本行为矩阵](VERSION-DISCOVERY-PARITY.md)中的专属规则，再按[查询及缓存契约](VERSION-DISCOVERY-CONTRACT.md)接入。

| 阶段 | 实现与验收入口 |
|---|---|
| [A8.0 原版调查](GATE-A8.0.md) | [原版调用链、历史修复与测试](LEGACY-ALIGNMENT.md) · [A7 同机基线](BASELINE.md) |
| [A8.1 版本发现](GATE-A8.1.md) | 来源、目录深度、PATH、别名、过滤和排序 |
| [A8.2 已安装列表缓存](GATE-A8.2.md) | 单查、批查、按需、刷新、并发发布和失效 |
| [A8.3 持久化探测缓存](GATE-A8.3.md) | 文件身份、规则、跨进程重启、恢复与退出落盘 |
| [A8.4 扫描调度](GATE-A8.4.md) | 端到端剩余期限、过期探测回收和 Homebrew 查询 |
| [A8.5 综合验收](GATE-A8.5.md) | [回归记录](REGRESSION-REPORT.md) · [性能对照](PERFORMANCE-REPORT.md) · [专项结论](FINAL-REPORT.md) |
| [A8.6 共享环境检测与目录枚举](GATE-A8.6.md) | [环境与原版对照](A8.6-ENV.md) · [目录缓存和去重](A8.6-DIRS.md) · [性能验证](A8.6-PERFORMANCE.md) |

各阶段报告均链接到对应的[原始日志与实机样本](evidence/)。
