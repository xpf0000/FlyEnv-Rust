# 工程架构

本目录记录从 PoC 到可复用模块底座的改动。第一轮选型结论及其历史证据保存在上一级目录。本轮以隔离的 Nginx 真实业务链作为兼容标准，以 Redis 验证第二模块是否需要改通用框架。

- [旧实现的源码与所有者](ARCHITECTURE-AUDIT.md)
- [原版 FlyEnv 业务链与设计来源](LEGACY-MAPPING.md)
- [依赖方向、操作契约与迁移顺序](TARGET-ARCHITECTURE.md)
- [重构前性能与测试条件](BASELINE.md)、[Rust 基线](BASELINE-RUST.md)、[AppKit 基线](BASELINE-UI.md)
- [Gate A0 审计与回归基线](GATE-A0.md)

每份 Gate 文档中的起点为父提交。终点可用文中给出的唯一提交主题在本地 Git 查找；对应报告与代码、证据在同一提交，避免在文档内嵌自身哈希。
