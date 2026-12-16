# AI CLI macOS 独立盲前审

原版 ../FlyEnv master c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，git status -sb 干净。目标仓库仅确认 HEAD 9fe78d179bd8558c444ed87bf8b5a36b7410b260 与分支 main，未看实现或清单。仅审源码、历史和测试文本，未运行 CLI、网络、配置读写、UI 或测试。以下均为待验证断言，不能作为已验结果。R 表示 src/render/components/<模块>，F 表示 src/fork/module/<模块>/index.ts。除特别说明，页面顺序和业务 REUSE，宿主适配 ADAPT。范围仅六个普通入口，无助手、聊天、构建、账户、MCP 服务端或其他模块扩展。

## 页面及任务所有权

- AIC01 R/Module.ts、aside.vue、ASide.ts、src/render/core/{type,Module}.ts。AI 编码 / AI Coding 在 ai 前。102–107 顺序 kimi Kimi、claudeCode Claude Code、codex Codex、openCode OpenCode、antigravity Antigravity CLI、copilotCli GitHub Copilot CLI。showItem 非 false 可见，路径 /<flag> 高亮，重复点击不重新导航。均非服务、无托盘与组操作，不出现启停开关。图标取各自 SVG，Kimi/OpenCode 无另四项 4px iconPadding。
- AIC02 R/Index.vue。soft-index-panel main-right-panel > mt-3 radio + main-block，AppModuleSetup(flag) 页内 tab 默认 0 按模块记忆，v-if 换子页。base.service、base.configFile 在前。ClaudeCode/Codex 再接 session.list、plugins、mcp。CopilotCli/Antigravity 接 session.list、mcp、skills。Kimi 接 base.log、session.list、mcp。OpenCode 接 session.list、mcp、stats、providers。未安装也能切页。测试跨模块往返和子页重建。
- AIC03 src/render/style/index.scss:226–322,2656+ 及 light/dark.scss。右区 padding 8px 14px 0，纵向，分段框 4px 内边距/2px gap/1px 边/8px 圆角，项高28 字12 行20 padding 4px 12px，非活动透明度 .6、悬停 .9、活动主色白字、键盘焦点描边。main-block padding 20px 8px 20px 0，卡头 14px 12px，version-manager 高100%，头左右两端、body flex1 隐溢出 padding0。核对主窗常规 800 起，深浅中英、键盘、输入法、长标题、滚动，同状态截图待补。
- AIC04 ASide.ts 初始化与 Service.vue/Config.vue 刷新 → 单例 setup.ts.init 并行 app-fork:<flag> checkInstalled、getConfigPath，二者结束才卸 loading，失败保留其他成功值。src/fork/util/AiCli.ts 每轮清 EnvSync 一次，先裸命令 --version，再依次已有候选 /usr/local/bin、/usr/bin、/opt/homebrew/bin、/opt/local/bin、~/{.local/bin,bin,.npm-global/bin,.yarn/bin,.volta/bin,.local/share/pnpm,Library/pnpm,.bun/bin}，去重，合并 stdout/stderr trim 首个非空，失败继续，均空未装。执行和 terminal 另优先已有候选，否则裸名。用隔离替身测空、失败、空格路径、非 PATH、升级刷新。Copilot 提取三段数字，OpenCode 取 trim 后最后一行，余者展示完整 trim 文本。无后台守护。
- AIC05 R/Service.vue 与 setup.ts.openURL。卡头按 AIC01 依次为 Kimi Code CLI、Claude Code CLI、Codex CLI、OpenCode CLI、Antigravity CLI、GitHub Copilot CLI、左侧 20px http 图标下拉官网/文档按模块精确 URL 系统打开，右刷新24px loading 旋转，loading/installing 禁用。body 先 installing p-5 xterm，再非加载未装 p-5 本地化提示+原命令+安装，再已装版本与操作，最后 loading。已装刷新保留旧内容。按 command.json 顺序 basic 默认展开，session.list、configuration 可多展开，命令数依 AIC01 顺序 3/7/3、4/4/3、4/5/3、4/4/4、4/4/3、3/4/4。头14px 500，内容底10，按钮换行 gap8 字12 padding6 12 无左距，顶部提示500ms。doAction 只复制 label 成功后提示，无 needInput 弹框、不执行命令。
- AIC06 R/setup.ts、install.ts、Service.vue。macOS 展示和实际一致。Kimi code.kimi.com/kimi-code/install.sh、Claude claude.ai/install.sh、Antigravity antigravity.google/cli/install.sh 均 curl -fsSL https://对应地址 | bash。Codex chatgpt.com/codex/install.sh 用 sh。OpenCode 和 Copilot 分别 npm install -g opencode-ai、npm install -g @github/copilot。原版委托安装，不代编译。代理环境置前，测试无代理、双引号/反斜线/美元/反引号，不泄露代理。仅替身核验。
- AIC07 同模块 Setup 持有 installing/installEnd/currentAction/xterm，防重入，nextTick 后 mount/send，离页仅卸载，回来重挂；运行 footer 取消 stop/destroy，结束确认清理再按动作刷新安装状态或插件。Kimi 导出、Claude/Codex 插件同用此状态。ADAPT 验证失败、取消后立即新任务、迟到结果不污染新 owner、退出回收。原版 send 完成不代表已安装，确认后重探测。
- AIC08 R/Config.vue → Conf/{conf,tool,common}.vue。路径 radio + refresh，首个路径默认，confTab 存于模块，切文件按 filepath 重建，编辑、打开、保存、自定义载入/另存，隐藏加载默认。以下各首文件有 common/源码切换时按该 Vue 原选项、初始值映射，500ms deep watch 保留其他键。测试缺失、解析失败、只读、切换迟到、防写错文件，隔离假数据不得外传。
- AIC09 F.getConfigPath、R/Config.vue。Claude CLAUDE_CONFIG_DIR 或 ~/.claude 下 settings.json（theme/model/includeCoAuthoredBy/cleanupPeriodDays）、settings.local.json。Codex CODEX_HOME 或 ~/.codex 下 config.toml（model/model_reasoning_effort/approval_policy/sandbox_mode）、auth.json。Kimi KIMI_CODE_HOME 或 ~/.kimi-code 下 config.toml（default_permission_mode/default_thinking/default_plan_mode/telemetry）、tui.toml、mcp.json。Antigravity GEMINI_HOME 或 ~/.gemini 下 antigravity-cli/settings.json（model/enableTerminalSandbox/toolPermission）、config/mcp_config.json。Copilot COPILOT_HOME 优于 COPILOT_CONFIG_DIR 再 ~/.copilot，下 config.json、mcp-config.json。OpenCode OPENCODE_CONFIG_DIR 优于 XDG_CONFIG_HOME 或 ~/.config 下 opencode，优先存在的 opencode.jsonc 否则 opencode.json，普通入口仍标 opencode.jsonc。后两者无 common。勿混用 F.getConfigFiles 的额外文件。

## 会话

- AIC10 R/Sessions.vue、setup.ts.refreshSessions、src/fork/util/AiCliSession.ts、F.listSessions。挂载和刷新按模块合并并发请求，loading 遮罩、刷新禁用旋转，结束释放。Claude/Codex/Kimi 读任务 9 个峰值 4，按输入序收集，单个失败占空位不影响其他。过滤空 id，同 id 新有效 updatedAt 胜过旧/无效，同时间保留首条，按更新时间新到旧，Copilot SQL 排序。测加载时离开再进、删除后旧结果不复活。
- AIC11 卡头标题+批删小红按钮 ml-3，右刷新，p-5 搜索可清除 mb-3，大小写无关匹配标题/id/工作目录/最后提示，按 workDir 或 Unknown 分组、初始折叠、无结果空态。组头目录截断右侧 gap-2 新会话及上次会话 16px 图标 tooltip 300ms 阻止冒泡。表宽跟容器 resize，卸载解绑。表头及行59，Claude/Codex/Copilot/Kimi，选择52、ID180、标题200、最后提示自适应、操作80，ID 可复制，行恢复与更多菜单恢复/删除。OpenCode 中间改为 ID220、标题自适应，Antigravity 中间为 ID320、updatedAt 自适应。
- AIC12 页面 Set 按 ID，表头全选和半选覆盖所有过滤组，过滤隐藏项保留，刷新剔除消失项。单删、批删 warning 确认取消无副作用。空选/删除中禁用。Setup 与 F.deleteSessions 各去重，allSettled 分 deletedIds/failedIds，混合成功只移成功、仅刷新一次，失败仍选中并告警。测同 ID 重复、部分权限失败、全失败与取消。ADAPT 删除限定精确资源及目录，勿继承任意路径或子串误删。
- AIC13 F.runInTerminal / resumeLastSessionInTerminal → ExecCommand.runInTerminal，工作目录为空回 home，macOS cd 成功才执行。新建裸命令，上次 Codex resume --last，其他 --continue，禁止拿组首行替代。按 workDir 新建/上次共享在途互斥，不同目录独立，成败都释放并提示。指定 id 分别 kimi --session "ID"、claude --resume ID、codex resume ID、opencode --session ID、agy --conversation ID、copilot --resume=ID。测试空格、特殊字符参数隔离，不拼接不可信文本。
- AIC14 Claude F:110–250 projects/<项目>/*.jsonl，文件名 id，解析 cwd、时间、首用户文本回填标题80/提示120，坏行跳过；删除相应 jsonl 及同名目录。Codex F:124–248 sessions 递归 jsonl，session_meta id/cwd，response_item 用户 input_text/text 排除 #、<、AGENTS.md 开头和 environment_context、permissions instructions 注入，首尾80/120，缺标题 id；原删除按路径 includes(id) 有风险。
- AIC15 Kimi F:184–342 session_index.jsonl 映射目录，sessions 分桶 state.json 取 title/lastPrompt/updatedAt 或 lastActive，坏文件退 id，删除会话目录；R/Sessions.vue 菜单额外 kimi export "ID" 走 PTY。R/Logs.vue → getLogFiles 仅 logs/*.log 标题去后缀，首项和 logTab，Log/index.vue + tool.vue 打开刷新清空。
- AIC16 Copilot F:107–194 session-store.db sessions + turns 最早/最后消息，summary 优先，删子表、sessions 行、session-state/<id>。Antigravity F:88–218 antigravity-cli/conversations/*.db 读取 trajectory_meta.cascade_id、trajectory_metadata_blob main 的 file URI，回退文件名，标题 id，时间 mtime，删除 DB。测试缺表/锁/损坏、同目录其他会话不受影响。OpenCode F:110–160 session list --format json 解析数组、directory、updated 或 created 毫秒、无提示，session delete ID。

## MCP 和扩展页

- AIC17 R/MCP.vue → setup.ts → F.listMcp/addMcp/removeMcp。标题旁加号、刷新、加载及空态，列表名称/类型/命令或 URL/范围/移除，500 宽对话框打开重置，首类型默认，名称/命令 trim 非空才能提交，支持 token 者密码输入，成功关闭刷新、失败提示，删除确认。src/fork/util/MCPClientConfig.ts 仅 ENOENT 可初始化，非法 UTF8、JSON、根非对象、服务器映射非对象拒绝覆盖，JSONC 接受注释尾逗号，保留其他配置。测试无 token/带假 token，禁止在列表、日志和错误中回显。
- AIC18 Claude stdio/http/sse，用户级 config-path.ts 取 CLAUDE_CONFIG_DIR 或用户 home 下 .claude.json，mcpServers，stdio 调 CLI mcp add NAME -- CMD，移除 CLI，远程两型均写 http。Codex stdio/http，mcp list --json 接数组或映射，transport.type/url 优先，user，stdio 和删除 CLI，远程 TOML 校验 mcp_servers，features.rmcp_client=true，url 及有值才写 http_headers。
- AIC19 Copilot stdio/http，mcp list --json source 优先 scope，远程 mcp-config.json 的 mcpServers 写 tools 星号/type http/url/source user，有值才写 headers。stdio add CLI 输出 error/failed/usage 且无 added/success 为失败，CLI 删除。Antigravity stdio/http，shared，mcp_config.json 兼容 serverUrl/url/httpUrl 或 command+args，写 serverUrl 可选 headers，本地 command/args，文件删除。
- AIC20 Kimi 仅 http/sse，mcp.json mcpServers url，sse 增 transport，空 token 无 headers，文件删除。OpenCode local/remote，global，JSONC mcp，local CLI 添加，remote 写 type remote/url，删除改配置。注意 Claude/OpenCode 原页面均无 token 框但 fork 会写空 Bearer，和另外四者不同，若修正须显式记录差异。
- AIC21 Claude/Codex R/Plugins.vue、F.listPlugins。installed/available 分段、刷新搜索、市场标记、安装量、启用状态、安装 PTY、启禁及确认卸载后刷新。plugin list --available --json，Claude 按 installed.id 与 available.pluginId 合并，plugin install/enable/disable/uninstall；Codex 支持平数组和分组，plugin add 安装及启用，remove 禁用及卸载。Claude setup 存市场方法但此页无独立市场管理按钮。
- AIC22 Copilot/Antigravity R/Skills.vue、SkillView.vue、src/shared/{copilotCli,antigravity}Skills.ts。打开根目录/刷新、条目目录/定位文件/查看、Markdown 代码/双栏默认可拖动/预览、保存按钮和快捷键、未改禁写、缺失或读取失败提示。Copilot skill list --json 兼容数组或 skills，名称附 source，根取首有效文件上两级否则 ~/.copilot，无路径隐藏定位操作。Antigravity 用户 skills 先于 builtin/skills，目录 SKILL.md 或单 .md 元数据，内置标记和只读，用户可编辑。
- AIC23 OpenCode R/{Stats,Providers}.vue、statsI18n.ts、F:284–346。统计默认全部、7/30 日，切换与刷新 stats --models 正天数附 --days，剥 ANSI 按框线标题与键值分组，已知标题和标签翻译，未知原文。Providers 仅刷新展示 XDG_DATA_HOME 或 ~/.local/share 下 opencode/auth.json 的 id/name/type 默认 api，勿展示密钥，不新增登录管理。

## 历史与复核依据

git log -- <各 R/F>、git log --all -S sessionRefreshPromise -- src/render/components/Codex/setup.ts。ea818429 批量、24083d0b 页控、08b3b5e7 空 id 过滤与去重、3fc7f55c 合并加载并限并发、496311bc 与 44b363be MCP 和 Skills、58eb1867 安装路由与翻译、173b545a 自定义 Claude 路径和严格配置读取。05b0eaa8 Windows TLS 不纳入。已核对 08b3b5e7 OpenCode、3fc7f55c Codex、173b545a Claude 变更片段。

当前 scripts/renderer-operation-boundaries-test.ts:108–210 覆盖 AIC11–13 双图标布局、文字、事件隔离、在途集合、单次刷新、真实上次命令。plugins/ai-memory/tests/client-config-preservation.test.ts 对应 AIC17–20 坏配置字节保持、JSONC 原键保留、Claude 默认和自定义路径。插件其他操作不属于六个普通入口。

885e2c2b 删除前最后 043533fa，git show 043533fa:scripts/<文件> 复核。ai-coding-group-test.ts → AIC01，ai-cli-install-detection-test.ts、ai-cli-install-proxy-test.ts、codex-install-command-test.ts → AIC04/06，{antigravity,codex,kimi}-command-i18n-test.mjs → AIC05，ai-cli-session-{fork,list}-test.ts → AIC10–16，ai-cli-mcp-integration-test.ts → AIC17–20，{antigravity,copilot-cli}-skills-workbench-test.ts、copilot-cli-missing-keys-test.mjs → AIC22，opencode-stats-i18n-test.ts → AIC23。未执行以上测试。实现前需与主清单逐项核差，再由独立后审检查真实入口及证据。

### 离屏复拍补充

后续按单独委派执行隔离原版复拍，结果与限制见同目录 ai-original/README.md。首次 IPC 白名单捕获两个隐式调用。AIC21 ClaudeCode/setup.ts.refreshPlugins 同时读取 listMarketplaces，市场列表失败不应丢掉可用插件。AIC22 Antigravity/Skills.vue:101 先 fetchSkillsDir，模块 skillDir 已有值就复用，否则 openSkillsDir 尝试建目录并返回路径（初始化不打开 Finder），路径为空时禁用根目录按钮；mounted 再 refreshSkills。复拍适配器仅返回假路径与假列表。

AIC08 持久化补证。Conf/setup.ts:37–87,351 读取 localStorage 的 PWS-CONF-STORE，types[typeFlag] 按模块存 default/common，showCommond=false 的文件始终 default。离屏试拍首次将 Kimi 配置切 common 后切其他模块，第二轮页面载入自动回 common，出现等待 Monaco 超时。应验证重新进入保留 common，其它模块和纯源码文件不继承。

### 对 ai-main.md 的独立核差

AIC01–07 前审通过。主清单引用上文逐项条件，六入口位置、模块边界、Vue 子页和样式直迁、候选版本探测、命令仅复制、安装 PTY 与任务回收范围一致。AIC08–09、17–23 已包含配置界面分模块模式记忆、ClaudeCode 市场并发及 Antigravity 预取目录。AIC10–16 主清单初稿的“分页”与源代码不符，六个 Sessions.vue 均为按工作目录折叠和组内 el-table-v2，无页码。仅 ClaudeCode/index.ts:137、Codex/index.ts:135、Kimi/index.ts:289 调用 runAiCliSessionTasks 限并发 4，其余仅合并重复请求。已反馈修正。此为前审范围核实，未审新版实现或实际业务执行。

复核修订后的 ai-main.md 已按目录折叠、组内虚拟表与删除确认，限定 ClaudeCode/Codex/Kimi 文件解析并发上限四。AIC01–23 前审通过。AIC03 额外量测 src/render/style/index.scss:3043–3102 在 max-width 960px 时右区直接子 radio-group 另加 margin-left 20px。Codex 英文 1200 分段起点 (294,20)、卡片 (294,78,884,702)，中文 900 分段 (79,20)、卡片 (59,78,819,702)。两档卡头高59。详见 ai-original/shots/layout.jsonl。
