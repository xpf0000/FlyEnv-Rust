# A7.0 · 原版调查与回归基线

起点为 A6 的 `6c97109`。本阶段终点可用 `git log -1 --format=%h -- GATE-A7.0.md` 在本目录定位。

原版调研覆盖安装项发现与语言项目、专属方法、启动与缓存、终端和包操作、退出请求许可、插件撤销及 Helper 契约。记录了原版 HEAD 仍存在的用例、只能从历史提交查到的断言及两者的区别。发现两项可复现的前端问题，以及外部探测阻塞和服务能力捆绑。选定的实现顺序为迁移 Skill、能力拆分、调度缓存、终端身份、退出准入、契约门禁、最终原生验收。[逐项决策](LEGACY-ALIGNMENT.md) · [基线复现](BASELINE.md)

Rust 默认集 39 项通过、5 项 opt-in。另行执行真实 Nginx（7 项）、Redis、PTY 与只读 brew 验证。Cargo fmt、check、Clippy、独立 TS 类型检查、nsh check 和架构正负例均退出 0。手写 Rust audit 得分 100、无 findings，全树 strict 因生成 runner 的 42 项 warning 退出 2。原始结果与实测耗时见[命令清单](evidence/A7.0/commands.tsv)。现有产品代码和 A0–A6 证据保持原状。

**调查与基线 PASS。** 重新使用 A6 编译缓存后，AppKit 中两个真实服务经 HTTP/RESP 核验，配置值 23 读回，独立终端、退出释放通过；原生终端套件退出 0。这里的 PASS 仅表示具备实施基线，确认的缺陷留给后续 Gate 修复。
