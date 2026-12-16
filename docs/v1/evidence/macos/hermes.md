# Hermes · macOS arm64

2026-12-16，普通 App.tsx 入口，独立临时 HOME、FLYENV_POC_HOME 和 FLYENV_AI_CLI_FIXTURE。使用本地模拟 hermes 与安装命令，真实 AppKit、Rust、文件、交互终端、确认与取消。未安装真实 Hermes、访问账号或改动真实网关。 [原版 Vue 116 帧](original/hermes/README.md)和[原生清单](hermes/sha256.txt)。

- cargo test --offline --locked -p flyenv-ai-cli --lib 通过 50 项。cargo clippy --offline --locked -p flyenv-ai-cli --all-targets --no-deps -- -D warnings 通过。python3 scripts/check-wire.py --write --self-test 和补充异常用例后的 --self-test 均通过，63 个类型、460 个方法。校验启动延迟、非零返回后复查、停止失败、无效删除、技能文件保存、启禁、重名、配置损坏拒写。仅使用协议样本，未重跑无关模块完整系统测试。
- node ../FlyEnv/node_modules/typescript/bin/tsc --noEmit、node --experimental-transform-types tests/architecture/scheduling.mjs、python3 scripts/check-architecture.py --runtime 与 --self-test 通过。nsh test tests/ui/Hermes.test.tsx --target macos 5 项，AiCliSkills.test.tsx 3 项。verify-ai-cli.py --skills-only --language en --screenshots-dir OUTPUT 通过 Antigravity 和 Copilot CLI 共享编辑器。
- 原仓 scripts/hermes-providers-test.ts 仅将 import 路径改为本仓绝对 src/modules/Hermes/providers.ts，临时保存为 $D/providers.mts，node --experimental-transform-types "$D/providers.mts" 通过。原版 Providers.vue 未挂载，没有新增入口。
- python3 -B tests/ui/verify-hermes.py --language en --screenshots-dir OUTPUT 及 zh 通过。安装时切页、预填取消、普通命令、网关两轮查验及失败、配置三文件、两日志、会话延迟和过滤、删除、技能三模式、菜单限制、启用写盘、各来源分页、切到每页 10 条、搜索与安装。英文重开预置运行，侧栏首次点击未产生反向启停。三种系统确认对话框用 app.dialogs 和模拟 CLI 记录检查取消后未执行，另测真实确认删除隔离会话。
- 使用相同命令加 --details-only 复拍加载、折叠组和预览。对比时使用 en 1200×800 浅色、zh 900×800 深色。单独预览背景保留第一页 20 条，原版为搜索后 10 条。安装与命令输出为受控数据。未验证真实上游输出、用户联网安装或应用代理。
