# 工程架构

本目录记录从 PoC 到可复用模块底座的改动。第一轮选型结论及其历史证据保存在上一级目录。本轮以隔离的 Nginx 真实业务链作为兼容标准，以 Redis 验证第二模块是否需要改通用框架。

- [旧实现的源码与所有者](ARCHITECTURE-AUDIT.md)
- [原版 FlyEnv 业务链与设计来源](LEGACY-MAPPING.md)
- [依赖方向、操作契约与迁移顺序](TARGET-ARCHITECTURE.md)
- [重构前性能与测试条件](BASELINE.md)、[Rust 基线](BASELINE-RUST.md)、[AppKit 基线](BASELINE-UI.md)
- [Gate A0 审计与回归基线](GATE-A0.md)

- [新增模块手册](ADDING-A-MODULE.md) · [工程 Skill](../../.agents/skills/flyenv-module-boundaries/SKILL.md) · [Codex 仓库级发现记录](evidence/A6/guide/skill-discovery.json)
- [Gate A1 应用组装](GATE-A1.md) · [Gate A2 公共组件](GATE-A2.md) · [Gate A3 领域与任务](GATE-A3.md)
- [Gate A4 Rust 公共能力](GATE-A4.md) · [Gate A5 应用与模块契约](GATE-A5.md)

- [Gate A6 架构验收](GATE-A6.md) · [架构报告与源码映射](ARCHITECTURE-REPORT.md) · [回归与性能](REGRESSION-REPORT.md) · [第二模块 Redis](SECOND-MODULE-VALIDATION.md)

每份 Gate 文档中的起点为父提交。终点可用文中给出的唯一提交主题在本地 Git 查找；对应报告与代码、证据在同一提交，避免在文档内嵌自身哈希。

[A7 原版架构对齐与加固](a7/README.md)
