# 六个 AI 编码 CLI · macOS 迁移分工

原版 c39c72d。按 Kimi、ClaudeCode、Codex、OpenCode、Antigravity、CopilotCli 各自 Module.ts、aside.vue、Index.vue、setup.ts、Service.vue、command.json 及对应 fork 模块接入。按页落实 AIC01–23 全文。各页先按原版源码顺序转译，NSH 原生交互与控件采用现有卡片、分段、编辑器和终端，图标沿用原 SVG。专题原版图仅做同态验收。每模块普通入口需完整子页，未完成子页不登记已迁完。

- AIC01–07。前六模块独立声明，可共用服务卡。顺序 102–107，无服务开关、托盘和组动作。隐藏偏好和切页记忆沿用原版。版本检测与配置路径各自保留成功结果，刷新重新查环境，优先裸命令，再按 AiCli.ts 的顺序。OpenCode 取最后一行，Copilot 取三段版本。显示安装命令与执行一致，走原版脚本或 npm 的 PTY，按模块互斥，离页重挂、取消回收、确认后刷新。已安装按 command.json 的 categories 顺序和原翻译，基本命令初始展开，其他可多开。点击只复制 label。官网/文档按原 URL。隔离替身验证代理和含空格路径、空结果、失败、取消和迟到退出。
- AIC08–09。逐个继承配置根目录及覆盖优先级，常用/源码偏好按模块记忆，非 common 文件只显示源码。常用编辑保持 500ms、其他键和注释，切文件防错写，隔离缺失、损坏、只读及保存冲突。
- AIC10–16。各自 JSONL、状态文件或数据库适配，同模块并发刷新合并，ClaudeCode、Codex、Kimi 文件解析并发上限四，会话搜索分组、多选、按目录折叠、组内虚拟表与删除确认、批量去重、删除部分失败、终端打开和续上次严格按各模块命令。Kimi 单独处理日志及导出。替身与隔离项目验证，不读用户历史。
- AIC17–20。MCP 各模块独立传输类型、配置格式、远程与命令行路径、作用域和可选 headers，保留无关字段，失败不回显机密。使用假配置和命令替身。
- AIC21–23。ClaudeCode 和 Codex 插件源、安装及启停状态，Claude 并发加载市场。Copilot 与 Antigravity 的不同技能列表、目录与预览，Antigravity 先准备目录再刷新。OpenCode 统计和提供商单独适配。所有任务隶属模块，离页回收视图，退出等待 PTY；测试不访问真实服务和账户。

## 实现和证据

六个独立入口共用 src/modules/AiCli 与 crates/modules/ai-cli，契约拆为公共和客户端专属文件。服务卡、命令、配置、会话、MCP、插件、技能、日志和统计分别保留原版模板结构与加载范围。UI 控制草稿、过滤与页面生命周期，Rust 管理配置文件身份、数据库、子进程与命令授权。安装、插件和导出共享同一客户端的受管 PTY 槽，切页只释放视图，取消或确认后回收。登录环境复用 Git 的 macOS 路径读取，应用内代理属于后续公共设置。

[独立前审](../reviews/ai-cli-pre.md) · [实现及视觉后审](../reviews/ai-cli-post.md) · [macOS 实测](../evidence/macos/ai-cli.md)
