# macOS AI Coding 原版 Vue 隔离复拍

从 FlyEnv-Rust 根目录运行以下命令。目录可整体移动，使用仓库内 tests/parity/original-renderer 的 composer-probe.py 和宿主资源，要求相邻 ../FlyEnv 原版已有 node_modules、Electron 和固定提交，macOS 2× 屏幕。若本地缺少依赖，请停止，脚本不会联网安装。

```sh
sh docs/v1/evidence/macos/original/ai-cli/run.sh
(cd docs/v1/evidence/macos/original/ai-cli/shots && shasum -a 256 -c sha256.txt)
```

ai-probe.py 以 git archive c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 解出原版源码，APFS 写时复制依赖，临时 HOME 和用户数据目录随任务清除。宿主使用隐藏离屏 Electron、sandbox、contextIsolation、禁 Node、禁弹窗导航，捕获会话只允许本地构建及 data 资源。无可见原生窗口，无 Cargo。ai-page.mjs 挂载真实六个 Index.vue，setup.ts、Service、Config、Sessions、MCP、各专属子组件、原版 SCSS、Tailwind、SVG、Element Plus 语言加载器和 Monaco 编辑器均沿用原版。还原 #container 直接父子层级，侧栏仅列六模块，用原版 aside.vue。英亮 1200×800 侧栏展开，中文暗 900×800 折叠。省去主窗标题栏、其他模块、分组标题、路由历史和用户偏好。ai-adapters.mjs 从原版中英字典取文案并映射文件名，替代运行时语言分发。

IPC 和文件边界只返回内存样本。未安装后置 installed 并点击真实刷新，版本 1.2.3。首配置示例 model=preview，3 条假会话在 /demo/project 和 /demo/library，首组展开，MCP preview、插件 Sample、技能 review、统计和日志均为假数据。原版界面中出现 URL 或命令只用于显示。未触发安装、真实 CLI、网络、删除、保存、登录、打开目录等动作。不能用本结果证明系统集成、业务结果、完整主窗或新版视觉一致。

每种窗口 53 张，六个模块各有 missing、installed、commands 全展开、config 源码、sessions、mcp、mcp-add。另有 Kimi/ClaudeCode/Codex/Antigravity common，Kimi logs，ClaudeCode/Codex plugins，Antigravity/CopilotCli skills，OpenCode stats/providers。shots/layout.jsonl 每行含对应名称、视口、元素框和字体颜色等，renderer.log 每组结束一条，sha256.txt 仅核对本次归档完整性。新拍摄可能因光标、字体和动画产生像素差异。

首次试拍记录见 first-attempt.txt，缺少 ClaudeCode 加载插件时的 listMarketplaces 以及 Antigravity 技能页载入时的 openSkillsDir 假响应，离屏宿主按预期拒绝白名单外请求。已补充静态假响应，未连接真实资源。

第二次试拍时，以中文暗色重载 Kimi，隔离 localStorage 中保留了前一轮常用面板状态，按默认源码页等待编辑器超时。Conf/setup.ts 的 ConfStore 以 PWS-CONF-STORE 按模块保存模式。现在先检查真实底部切换器，必要时点击源码，再切回常用配置。此项可复现模式跨页面保留。

最终复拍成功。运行 python3 -B docs/v1/evidence/macos/original/ai-cli/verify.py 检查 106 张 PNG 摘要、视口、折叠侧栏、命令数量、配置、日志、会话行及对话框状态。12 组成功，原始归档约 10 MiB。抽看两种语言和主题样本，包含服务、展开、常用、源码、会话、技能、提供商和 MCP 对话框。完整数据见 layout.jsonl。此工具只覆盖 900 和 1200 两种主窗。
