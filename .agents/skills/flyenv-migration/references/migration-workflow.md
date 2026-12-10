# 决策与回归记录

为每项问题填写以下字段。已有 Gate 记录可直接链接，避免在不同文档维护两套结果。

- 新版 SHA、真实入口、触发输入、旧实现的输出或扩展限制。
- 原版 SHA、入口 → 资源所有者 → OS 行为 → 结果消费者，历史修复、平台差异、测试路径及关键断言。
- REUSE 继承成熟规则；ADAPT 保留语义并说明运行时差异；REDESIGN 说明原版缺口或可复现错误；ALREADY-FIXED 给出现有验证；DEFERRED 明确边界和影响。
- 明确必要步骤、独立项、附加动作。记录成功已成立的时点，以及取消、部分成功、未知结果、迟到回调的处理。重复执行外部动作前必须能确定前一次的结果。
- 新实现、正负例、实际命令与退出码、剩余风险。真实运行使用独立数据根、端口和拥有的子进程。

## 本轮实例

A6 的 TerminalManager 已按 namespace 与 key 找回 PTY，TSX 的 TerminalSessions.opened 只按 key 滤旧行。固定 A6 源码输入两个 key 相同、owner 不同的会话 31、47，UI 只留下 47。原版 NodePTY/XTerm 通过实际会话对象管理连接和退出，包操作另有任务身份。决定 ADAPT：用 owner 与业务 key 恢复行，保留后端 session id 定位一次实际运行。验收必须在同一原生窗口分别写入标记、隐藏和重连两条会话，结束其中一条后核验另一条。此例的原版历史与复现见 docs/architecture/a7/evidence/A7.0/lifecycle.md 和 baseline.cjs。

## 验证跨桥证据

修改 wire 时从生产 Rust 序列化的实际值追到生成的 TS 消费类型，运行 check-wire.py --self-test 并保留失败负例。模块启用或移除还要实测运行时清单、已接纳工作排空、资源 owner 和旧代回调。
