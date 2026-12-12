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

## 完整性闭环

- 调查从固定提交的所有消费者双向追踪至系统效果。给每个独立行为稳定 ID，写入 docs/v1/MIGRATION-TRACKER.json，链接适用源码、验收输入、成功和失败效果、owner、资源及平台。注明选择的策略、历史缺陷、已删除用例和 UI 对照依据。
- 对初始化、缓存键与失效、并发代次、任务取消/迟到结果、跨页重开、持久化、部分失败、权限、平台/版本差异、键鼠/焦点/输入法、语言和主题逐项核对。记录适用边界以及不适用原因。
- 界面先看原版再实现。先查 ui-reference 对应样图和固定原版实跑的同状态截图，结合页面模板、共享样式与事件链核对容器、列宽、状态、交互和断点。已有公共组件也要逐项核对后再复用。缺图时先用隔离数据运行原版补图，保留可复拍入口和度量。原版暂时无法运行的状态写明缺口，继续能核对的独立项。后审用同一组输入复测。
- macOS 主窗按原版有效最小宽度及以上测试和适配。常规下限 800，小工作区按原版 PageOptions 缩放，参见 docs/v1/UI-BASELINE.md。主窗约束不套到弹窗、托盘和右侧内容区域。
- 独立前置 reviewer 只接收范围、原版 SHA、约束与参考，先独立调查再交换清单。保存独立发现、差异处置及 reviewer 核实。关键遗漏未关闭时继续调查或制作测试探针。通过后才修改生产路径。
- 独立后置 reviewer 核对原版、已审清单、实际 diff、真实入口、失败回归与 OS 证据。用户可见改动另核同数据、尺寸、主题和语言下的交互及截图。保留失败及复测，结论逐项回填。缺独立上下文时登记阻塞，继续可独立完成的任务。
- 技术实现与平台验收单独记录。延期附用户批准来源；记录一致性通过后仍须独立检查遗漏。纯机械或纯文档变更可简化；缓存、权限、并发、服务、持久化与用户可见行为必须走完整闭环。
