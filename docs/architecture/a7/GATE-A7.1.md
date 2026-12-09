# A7.1 · 永久迁移工作流

起点 `402e848`，本文件首次提交为终点。AGENTS、开发手册及模块接入指南均链接项目级 [flyenv-migration](../../../.agents/skills/flyenv-migration/SKILL.md)。Skill 继承原版模块归属与失败边界规则，把两版真实会话身份的差异作为 ADAPT 案例。源索引记录现有入口，调查时重新确认 checkout、历史测试和平台。

**PASS。** 在仓库根启动本地 Codex app-server，经 initialize 后调用 skills/list，参数包含当前 cwd 和 forceReload=true。返回唯一匹配，scope=repo、enabled=true、路径指向仓库文件。skill-creator 的 quick_validate.py 另经 uv 隔离提供 PyYAML 后退出 0。原系统 Python 缺该可选依赖。进入 A7.2 后，按此 Skill 的决策和验收步骤实施。[发现记录](evidence/A7.1/discovery.json) · [格式验证](evidence/A7.1/validation.txt)
