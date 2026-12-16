# Hermes · macOS 独立盲前审

hermes_pre 仅看只读原仓 ../FlyEnv master c39c72dfa6bbfcd61c65fae29231b99460e8bc7c、历史及删除前 043533fa 的脚本，未看主清单或移植实现。R 为 src/render/components/Hermes，F 为 src/fork/module/Hermes/index.ts。以下是源码应验项，未操作账户、运行服务或验证截图。命令涉及第三方工具、网关及用户文件，复验应使用隔离 HOME、应用目录及可观察的替身，避免实际账号、凭据或用户进程。

## 入口与安装

- HERM1　R/Module.ts、aside.vue、ASide.ts，src/render/components/Aside/{Index.vue,groupService.ts,ServiceSwitch.vue}。Hermes，ai 组，asideIndex 101，/hermes，图标 28 内距 4，活动路由、隐藏偏好和运行色。侧栏挂载即初始化，独立网关开关阻止跳页；禁用优先级为全局版本未就绪、loading、未安装，右侧提示延迟 400ms。89f834c4 已换 ServiceSwitch。虽然自定义侧栏注册 AppServiceModule.hermes 和 groupDo，isService 与 isTray 都为 false，公共 groupManagedTypeFlags 及托盘 service 列表过滤排除。勿增加版本表、托盘项、组启停或后台自启。043533fa 的 ai-coding-group-test.ts 断言 ai。
- HERM2　R/Index.vue、src/render/core/Module.ts 与 src/render/style/index.scss 226–323、331、2656、2813、3043。soft-index-panel main-right-panel → mt-3 分段 → main-block。服务、配置文件、日志、技能、会话五页，条件挂载。默认服务，按模块记忆当次页签，无 checkVersion 跳转。右区内距 8/14/0，分段内距 4、间隔 2、圆角 8，项高 28、内距 4/12，≤960 再左移入 20。main-block 内距 20/8/20/0，卡头 14/12，version-manager 正文 0，module-config 正文 8。验英浅 1200、中文深 900 和合法最小宽 800，含表格横滚、任务恢复、禁用/忙/空态、焦点和提示，不验低于最小宽。
- HERM3　R/setup.ts init 并行 checkInstalled、getGatewayStatus、getConfigPath，全部终结再撤 loading。F 48–68、210 及 src/fork/util/AiCli.ts。清同步环境再尝试 PATH hermes --version，随后依序 /usr/local/bin、/usr/bin、/opt/homebrew/bin、/opt/local/bin 和 HOME 下 .local/bin、bin、.npm-global/bin、.yarn/bin、.volta/bin、.local/share/pnpm、Library/pnpm、.bun/bin 的存在候选。成功首个 stdout+stderr 去首尾空白后的非空全文作版本，保留多行。其他后台命令 resolveAiCliCommand 优先固定候选后备 PATH，PTY 用裸命令。验证含空格、失效、安装后刷新、环境缓存及候选重叠。9edffb60、043533fa ai-cli-install-detection-test.ts 明确 ~/.local/bin/hermes 引号与通用 PATH 失败回退。
- HERM4　R/Service.vue、install.ts、src/shared/installProxyEnv.ts、src/lang/{en,zh}/hermes.json。卡头 Hermes-Agent、官网 https://hermes-agent.nousresearch.com/ 图标 20 左 10，提示 600ms。右刷新 loading 旋转，loading 或 installing 禁用。优先展示任务，否则未安装 p-5 提示 Python 3.11+、mt-5 安装按钮，初次 loading 遮罩。安装使用原 macOS 官方 curl -fsSL https://hermes-agent.nousresearch.com/install.sh | bash，前置应用代理环境并转义引号、反斜杠、美元符、反引号；不自行安装依赖或构建。58eb1867、043533fa hermes-install-command-test.ts。F 721–732 在线、本地版本列表均空。

## 服务、命令和任务

- HERM5　R/Service.vue、setup.ts 与 F 220–313。安装后 p-5 顶标签，版本全文、网关状态、独立启停和可滚操作区。运行绿 #01cc74、停止图标 #cc5441，20px，忙时加载。hermes gateway status 合并两流，运行需 User gateway service is running、Gateway service is loaded 或 Active: active (running) 之一及 PID: 数字或 "PID" = 数字;。区分已安装未运行与未安装，前端只消费运行位。start 先 gateway start，即使命令异常仍在 3 秒及必要时 6 秒查状态，成功通知，失败回落。stop 先 gateway stop，再用共享进程快照核残留，7c23438a 与 043533fa stop-process-list-cache-test.ts 第 225 行。原版按字符串选首个进程树强停且 UI 忽略 stop 错误，适配应验证归属、失败复查状态，不按名称杀无关进程。验双击、未安装、晚到回复、侧栏同步、退出不擅停外部网关。
- HERM6　R/command.json、Service.vue、setup.ts。12 类 84 条按原顺序和 descriptionKey，默认仅 basicInfo 展开，可多开；标题 14/500、底 10，按钮 12、内距 6/12、间距 8 自动换行，顶部提示 500ms。23 条 needInput 只写命令和一个空格、不回车，其他直接发送。4eaaaf5f 修正为 hermes --tui。安装及 5 条网关 start/stop/restart/install/uninstall 的 needRefresh 在确认后重新 init，其他保持原命令行为。以完整 JSON 对比条数、标签与参数，命令释义继承共享词典，旧 i18n-global-dedup-test.mjs 已删重复键。
- HERM7　R/setup.ts、Service.vue、Sessions.vue、SkillsAll.vue。模块只持一个任务，跨服务、会话、在线技能复用同一终端，离页解绑、挂载重连，配置/日志/已装技能页不展示终端。运行中可取消，结束后确认，确认销毁并按 currentAction 刷新；安装技能重取已装，删会话刷新列表。验证取消回收、失败、重新进入、迟到响应和按 session 身份隔离；不把终端结束直接当业务成功。

## 配置、日志及会话

- HERM8　R/Config.vue、../Conf/{conf,tool}.vue、../Conf/setup.ts 与 F 314、733。HOME/.hermes 下 config.yaml、.env、SOUL.md，按顺序标题分段，默认首项，记忆路径，切文件重新绑定编辑器。扩展和语法为 yaml/yaml、env/ini、md/markdown。无常用、无恢复默认，工具栏打开、保存脏态点、导入导出，缺文件禁用，保存无当前版本时不重启网关。接口名 config、env、SOUL。验外部变化冲突、权限、切页丢稿、禁用列表写回与编辑器交错。
- HERM9　R/Logs.vue、../Log/{index,tool}.vue、F 396–439。挂载枚举 ~/.hermes/logs 的 .log 文件，分段去后缀，首项默认、记忆路径。正文按文件查看，底部打开、刷新、清空。与未直接用于此页的 getLogs(type, lines=100) 命令失败回退同名文件区分。空目录、文件轮换与切换后禁止误清其他文件。
- HERM10　R/Sessions.vue、setup.ts 和 F 325–373。挂载及手动刷新单飞、独立 sessionLoading、禁用旋转和正文遮罩，3fc7f55c、043533fa ai-cli-session-list-test.ts。此模块一次 sessions list，勿把其他客户端四并发读取套入。跳过 No sessions found、空白、分隔及 Preview/Last Active 表头，按至少三处连续空白分列，末三列依次 lastActive、src、id，前面拼名称。仅名称大小写无关搜索、清除、空态，表列名称伸缩、140/100/220/100。删除危险图标、警告可取消，确认传 sessions delete 加单独 ID 参数，终端完成确认后刷新，无恢复会话按钮。

## 技能

- HERM11　R/Skills.vue、setup.ts、F 710。卡头技能、打开 ~/.hermes/skills 目录和 https://hermes-agent.nousresearch.com/docs/skills，单行小分段可横滚、右刷新。按已安装、All、Official、Skills.sh、Well-known、GitHub、ClawHub、LobeHub，值 installed/all/official/skills-sh/well-known/github/clawhub/lobehub。挂载读取禁用配置及已装，切至在线仅空列表时拉取，刷新按当前来源。每来源独立列表、页码、条数、总数、总页及 loading，初始页 1、20 条。
- HERM12　R/SkillsInstalled.vue、F 69、441。skills list --source all 的 │ 表格去表头分隔，名称、类别、来源、信任，按禁用集合算 enabled。名称和类别最小各 160，名称左 24 及 140 小搜索框，trim 后忽略大小写过滤名称或类别。点名称定位技能文件，点类别开目录。来源宽 100，builtin 信息、hub 成功、其他本地警示标签。信任 120、状态 90 绿/红、操作 100，更多 30 内图标 22，左侧深色弹出菜单。
- HERM13　菜单详情、更新、卸载、重置、启禁顺序。builtin 隐藏更新与卸载，其他更新直接 skills update 名称；卸载和重置确认有名称且可取消，分别 skills uninstall 名称、skills reset 名称 --yes --restore。F 514–553。成功通知并重刷，失败报告；后台支持无名称更新以及 check、audit，原版未额外提供行菜单项。
- HERM14　F 178、582–709，R/setup.ts。config.yaml 的 skills.disabled 支持缩进列表与行内数组，去重，启用移除、禁用加入。缺块补块，缺键补键，空集写 disabled: []，保留其他字段和末尾换行。成功更新行及通知，验失败回滚、重复请求、同名技能、特殊字符和保存冲突，避免原正则误改其他层级。
- HERM15　R/SkillView.vue。不可点遮罩关闭的 80% 右抽屉、标题 category/name、关闭、源码/双栏/预览和保存脏点。~/.hermes/skills/<category>/<name>/SKILL.md，默认双栏并记忆模式，源码 100%、双栏重置 50%，5px 拖动分隔。编辑后实时 Markdown 预览，缺文件或读取失败展示对应占位且不可保存。仅有更改时保存或 Cmd+S，成功同步基线，错误反馈；关闭销毁、限制路径、不执行不可信内容。
- HERM16　R/SkillsAll.vue、setup.ts、F 96、137、462–501。300px 搜索框，回车/搜索、清除回第一页，切来源清空输入。表格序号 50、名称最小 140、描述最小 240、来源 120、信任 120、操作 100。左下分页总数、10/20/50、前后页和页码。skills browse --page n --size n --source 来源，解析 │ 数字新行及续行描述，page n/m 和 n skills loaded 回退请求页、1 和列表长。非空搜索 skills search 查询 --limit 页容量，不传来源，单页重编号，解析末列 identifier 但 UI 仍用 name。验迟到回复、空态和多来源状态。
- HERM17　在线行菜单仅预览和安装。R/SkillInspect.vue、F 502、R/setup.ts。skills inspect 名称，按 identifier 缓存，抽屉初始 80%，按预格式文本实宽加 40 调整，纯文本折行可滚。skills install 名称走模块终端，确认后刷新已安装。名称、搜索词、会话 ID 和路径需分别校验并隔离参数，不拼接用户输入执行。

## 适用边界

- HERM18　R/providers.ts、Providers.vue、setup.ts、Index.vue。Providers.vue 未挂入五页，保存只提示，无持久化，不增加配置页或账号逻辑。dcd21c17 的旧 hermes-provider-config-test.ts 中 MiniMax-M3、M2.7 模型顺序已被 5b937673 取代。保留现存 scripts/hermes-providers-test.ts 全量断言，含 MiniMax-M3.1-Flash 优先、MiniMax-M3、双 1000000 上下文及 524288 输出、图文视频、定价与分层、推理模式和默认值、区域和协议四端点，Ollama、OpenRouter、Anthropic 不变。与未直接调用的 listSkills、checkSkills、auditSkills、getLogs、getConfigFiles 逐项注明入口状态，勿推断有新的可视页面。

## 主清单核差

hermes_pre 冻结 HERM1–18 后只读核对 hermes-main.md 八条。主清单与独立范围一致，未遗漏整页、独立操作类别、版本来源或历史脚本。以下补入验收细节，和主清单一起使用。

- HERM1–5。组过滤已由 Aside/Index.vue 的 groupManagedTypeFlags → groupManagedServiceModules → asideServiceShowModule 及托盘 service 列表的 isBuiltInServiceModule 核实。网关 start 命令失败仍需先查运行状态，保留原版延迟成功情形；stop 报错应回查，避免误报已停止。区分 PATH 优先探测和后台固定候选优先调用。
- HERM6–10。以 12 类、84 条、23 预填、5 个 needRefresh 及 4eaaaf5f 的 hermes --tui 校验命令全集。配置缺文件禁用，不触发版本重启。删除会话只弹一次确认，其后是 PTY 终态确认。会话加载独立于全局 loading，列表只需单飞，不套用文件型客户端的并发读取。
- HERM11–17。主清单的 20 行是各来源初始值，页容量可改 10/20/50。已装搜索含类别，在线搜索不传来源，操作按行 name。补验技能文档链接、卸载和重置确认，菜单重置固定同时传 --yes --restore。SkillView 支持 5px 拖杆、模式记忆、Cmd+S 和缺文件禁存，SkillInspect 为只读文本。
- HERM18。未挂载 Providers.vue 与底层未接入的操作保持原边界。当前供应商数据以 5b937673 和现存测试为准。

前置范围审查结果 APPROVED，适用于上述主清单和 HERM1–18 共同构成的验收范围。实现、真实运行和截图仍待后审。
