---
name: flyenv-migration
description: Use for any FlyEnv-Rust business migration, common capability, architecture change, performance optimization, bug fix, module integration or plugin design. Trace the original FlyEnv source, history, consumers and regression tests before choosing the native implementation.
---

# FlyEnv 迁移工作流

**Behavior Parity First。** 先用原版正常路径、历史失败输入和已有性能数据确定纳入迁移的行为；验证新版正常入口继承这些语义和优化后，再进行额外优化。对本轮明确延期的能力，记录后续责任。

从一个用户动作和一个能分辨成败的断言开始。在改变现有实现之前完成以下调查，把决定随对应 Gate 或改动记录。

1. 运行两个仓库的 `git status --short --branch` 和 `git rev-parse HEAD`，记录实际版本。优先只读使用相邻的 `../FlyEnv`。按[源码索引](references/source-mapping.md)进入调用链；用 `rg` 找到调用者、同层第二种模块、真实系统效果、收取结果与处理失败的位置。
2. 对异常、时序或性能规则，运行 `git log -- <path>`、`git log -S '<symbol>' --all -- <path>`，读引入修复的 diff 和断言。HEAD 删除过的用例应记录最后含该用例的提交。区分读过的测试和本机实际运行过的测试。
3. 在当前实现建立等价失败场景。记录 owner、实际资源身份、复现输入、步骤依赖、已发生副作用和独立后续动作。按[决策与回归](references/migration-workflow.md)选 REUSE、ADAPT、REDESIGN、ALREADY-FIXED 或 DEFERRED，并解释原因。
4. 优先延用现有模块、公共组件和验证入口。对能力、桥、文件或进程的实现应用 [flyenv-module-boundaries](../flyenv-module-boundaries/SKILL.md)。TSX 依据项目 NSH Skills 的 signals、稳定身份与 cleanup；Rust 依 ohmyrust 做锁、生命周期及真实取消检查。
5. 用同一断言验证变更前后。分别记录源码、测试、真实 OS 结果及尚未覆盖的平台。提交保留原版 SHA、调用链和可复现命令。原版不可访问时记录搜索范围和阻塞，先完成独立工作，恢复访问后补核；对旧实现的缺陷写出触发条件和有证据的适配方案。
