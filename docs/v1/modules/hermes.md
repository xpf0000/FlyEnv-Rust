# Hermes macOS 迁移范围

基准 c39c72d 的 src/render/components/Hermes、src/fork/module/Hermes/index.ts 及公共 AI CLI。按原版挂载链转写，保留现有监管、PTY 身份和缓存。以独立 HOME 和模拟 CLI 测试，不改真实网关、凭据、技能或会话。

- Module.ts、aside.vue、ASide.ts、Index.vue、setup.ts。ai/101 图标内距 4，隐藏及独立网关开关，初始化、忙、安装提示。非通用服务和托盘，核实组操作实际过滤。mt-3 分段服务、配置、日志、技能、会话，记忆选择。并行检查安装、网关状态和配置路径，不提前读会话。
- Service.vue、install.ts、command.json。官网、刷新、未安装说明、安装按钮、内嵌终端和取消/完成。复用 AI CLI 安装探测和登录 PATH，含 ~/.local/bin，macOS 官方 curl 交 bash 并传原代理。已装显示版本、网关状态和开关，基本信息折叠初始展开，完整保留分类、提示、needInput 仅预填空格、needRefresh 确认后刷新。模块拥有唯一 PTY，离页重挂，取消销毁，终态确认按动作刷新。
- 网关委托 hermes gateway status/start/stop。原版文案与 PID 双条件，单独判断已装，3 秒两次检查启动。命令失败可见。禁止按任意命令包含 hermes gateway 杀不明进程，核实所属实例才处理。历史 7c23438a 停止共享快照与旧回归按实际依赖适配。
- Config.vue、Logs.vue。~/.hermes 的 config.yaml、.env、SOUL.md，YAML、INI、Markdown 源码卡片和底栏，不显示恢复，按路径记忆。动态 logs/*.log 去扩展名，切页读写、清空、定位、空态和失败，已改草稿与外部修改冲突。MCP 文件声明另列。
- Sessions.vue、setup.ts。3fc7f55c 懒加载并发合并、刷新、失败重试、名称过滤，sessions list 跳过无会话、表头和线，三空格拆分尾三列与多段名称，删除二次确认、PTY 和确认后重取。
- Skills.vue、SkillsInstalled、SkillsAll。已安装及 all、official、skills-sh、well-known、github、clawhub、lobehub 分源 20 行分页，安装列表、目录、刷新、查询与清空、缓存及迟到响应。保留 list --source all、browse、search 的列布局及页数解析，内建/Hub/本地、信任和禁用状态。内建无更新卸载。安装走 PTY，更新、卸载、重置 --yes、恢复、启停与 skills.disabled 行内或块列表，保存不损害其他设置。区分底层已实现但界面没有的命令。
- SkillView、SkillInspect。分类与 SKILL.md 定位、检查详情缓存、抽屉关闭、编辑/分栏/预览与保存；拒绝路径越界，命令参数和会话 ID 不作脚本执行。Providers.vue 未挂载，不新设页面；保留 providers.ts 和 5b937673 现行 MiniMax 回归，历史模型断言按新版更新。
- 原仓 scripts/hermes-providers-test.ts，043533fa 的 ai-cli-install-detection-test、ai-cli-session-list-test、ai-coding-group-test、hermes-install-command-test、hermes-provider-config-test、i18n-global-dedup-test、stop-process-list-cache-test 逐项核对适用范围。

按[独立盲审及核差 HERM1–18](../reviews/hermes-pre.md)及[原版 116 帧](../evidence/macos/original/hermes/README.md)验收。保留 ai-cli crate 现有共享登录 PATH、探测缓存、隔离数据边界和版本化文件编辑。Hermes 独立 provider 与 TSX 入口，网关开关通过 asideSwitch 暴露，不声明通用服务。原版展开侧栏重复发送网关停止，原生单次点击只发送一次。用户确认安装、命令或删除后由 Hermes 单个受管 PTY 持有操作，页面卸载仅解绑显示，取消或退出回收，完成确认后刷新关联数据。
