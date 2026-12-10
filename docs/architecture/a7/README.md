# Gate A7 · 原版架构对齐

从[调查基线](BASELINE.md)与[原版迁移决策](LEGACY-ALIGNMENT.md)定位问题、源码和测试。已有 Nginx 切片与 opt-in Redis 的历史证据保存在[A0–A6 工程索引](../README.md)。

- [A7.0 原版调查与回归基线](GATE-A7.0.md)
- [A7.1 永久迁移 Skill](GATE-A7.1.md)
- [A7.2 模块能力与专属操作](GATE-A7.2.md)
- [A7.3 模块激活、扫描与缓存](GATE-A7.3.md)
- [A7.4 终端身份与包操作](GATE-A7.4.md)
- [A7.5 关闭准入与进程回收](GATE-A7.5.md)
- [A7.6 协议、架构门禁与基础 CI](GATE-A7.6.md)
- [A7.7 完整回归与发行包](GATE-A7.7.md)

下一模块的接入条件见[最终架构报告](FINAL-REPORT.md)。复验同 key 终端、退出、下载或性能时，使用[回归矩阵与原始样本](REGRESSION-REPORT.md)。
