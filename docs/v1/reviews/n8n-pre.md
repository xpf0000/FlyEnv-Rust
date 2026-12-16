# n8n · macOS 原版独立盲前审

n8n_pre 对只读原仓 master c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 调查。新仓基点 c786cec，未看待审清单及新版 n8n。R 指 src/render/components/N8N，F 指 src/fork/module/N8N。仅静态阅读源码、历史和回归，未构建、运行脚本、访问本机服务、用户数据库或用户配置。后续在独立 HOME、应用根、npm 前缀及回环端口验证。以下将原版现状与需要验证的适配分别标明。

## 入口和服务

- N8N1　R/Module.ts、aside.vue、src/render/core/{ASide,Module}.ts。ai 组 n8n，asideIndex 100，图标 n8n.svg 28×28 内距 4，服务与托盘均开。显示偏好、当前路由、运行色、开关阻止导航。依路径及版本定位当前行。依次区分未初始化、任一行忙、可用、需选择、需安装的禁用提示。组操作过滤隐藏与无当前值，组停只处理已运行。共享状态驱动，不在侧栏轮询、按端口猜运行或改 PID。R/Index.vue 的 AppModuleSetup 在应用内记住 tab，进入时无 current.version 转第 2 页，否则初始为服务。
- N8N2　R/Index.vue 的 soft-index-panel main-right-panel > mt-3 radio + main-block。按服务、版本管理、配置文件、用户、日志排列，条件挂载。src/render/style/index.scss 226–322、331、2656、2813、3043–3102。右区 8px 14px 0，分段内距 4、间距 2、圆角 8、按钮高 28 内距 4×12 字号 12，≤960 再左移入 20。main-block 内距 20px 8px 20px 0，分段普通态透明度 0.6、悬浮 0.9、选中 1、禁用 0.45，过渡 0.2 秒，按压缩放 0.98，键盘焦点 2px。卡片满高，管理页 body 0，日志 body 8，用户卡保留默认内距。中英文、浅深、1200 与 900 主窗检查空态、旋转、禁用、错误、滚动、键鼠焦点及弹窗。主窗不测低于 800。
- N8N3　R/Index.vue → ../ServiceManager/index.vue → BrewStore，src/fork/module/Version/index.ts → F/version.ts 55 起。n8n 标题、公共自定义目录、tool-left、刷新。版本 140、路径、备注 140（双击或编辑笔，限 200，失焦或回车保存、Esc 取消）、环境 100、别名 120、固定服务 110、操作 100。复用公共选择、启停重启、目录定位、环境、备注、别名与行菜单。注意 F 虽接收 setup 调用，实际只查 /usr/local/bin、/usr/bin、/opt/homebrew/bin、HOME 下 .npm-global/bin、.yarn/bin、.volta/bin、.nvm/default/bin 和同步环境 which n8n 首行。按候选路径去重，TaskQueue → src/fork/util/Version.ts 的 versionBinVersion，bin 目录执行 --version，成功 stdout+stderr 取第一个 2 至 5 段点分数字，逐段去前导零，实路径、fetchPathByBin、数值降序。缺失或执行失败跳过。验证含空格、软链、同版本多路径、Node PATH、缓存共享及命中、替换失效、强刷与迟到结果，不额外构建软件。
- N8N4　F/index.ts 50–236、F/utils.ts、src/fork/util/ServiceStart.ts 73–109、467 起。初始化配置后将非空非注释行从第一个 = 分割，保留值中 =，去首尾引号，重复项启动取末值。同步环境再覆盖配置，cwd 为 bin 父目录，直接以前台 argv start 交给服务监管。日志、诊断不打印环境。旧 PID 不作新启动依据，3 秒内退出含退出码和当次 stderr，打开任一日志或 spawn 失败关句柄。成功用已持有子 PID，原版另存 BaseDir/n8n/n8n.pid。macOS 停止走 Base。复用现监管、服务回收、重开恢复与组停，核实子树退出、过期登记、端口冲突、无关进程存活。原版没有返回 PID 时的命令子串回退不能证明归属。
- N8N5　R/Index.vue 51–88。任意 installed.run 才显示绿色 #01cc74 的 http.svg 20×20 左距 10。点击重读 n8n.env，逐键取首条 N8N_PROTOCOL、N8N_HOST、N8N_PORT、N8N_PATH，兼容 CRLF、引号和路径中 =。缺项默认 http://127.0.0.1:5678/，0.0.0.0 和 :: 映到 127.0.0.1，补路径起始 /。保留自定 HTTPS 和路径。验打开意图和非法 URL 拒绝。
- N8N6　F/index.ts 225–302。启动已成功后，两项 N8N_OWNER_EMAIL 与 N8N_OWNER_PASSWORD 去空白均有值，且此刻有效目录下无 database.sqlite 才异步尝试首启设置。仅回环、无代理，N8N_PORT 默认 5678，先等 2 秒，每轮 GET /healthz 限 3 秒最多 30 次，200 后 POST /rest/owner/setup 限 10 秒，名 n8n 姓 Admin，400/401/403 按已设置处理，其他错误不撤销启动。原版无另一次向导探测。验已存在库、未就绪、晚停或替换实例，适配时绑定服务代次和端口归属，不向无关服务发送资料，不重定向、不记明文。

## 版本与配置

- N8N7　R/Manager.vue、setup.ts、F/version.ts 15–53。标题 n8n 和 https://docs.n8n.io/hosting/installation/npm/ 图标，右刷新，安装或获取中禁用，获取时转动。单例先查已安装，未取才扫描。已有非空列表或正在取则跳过，刷新清列表重取。走代理 GET https://registry.npmjs.org/n8n 限 30 秒，versions 键仅纯三段数字，按数值降序最多 20 个，mVersion 前两段，url 为 npmjs.com/package/n8n/v/版本。按完整版本相等标记已装。无边表格、溢出提示，版本 pl-6，居中 150 已装勾及 150 安装或卸载链接。加载中与无版本分别显示，原版失败回空，可重试。
- N8N8　R/setup.ts 64–138。仅 npm install 或 uninstall -g n8n@精确版本，带配置代理。一个模块任务，重复点击无效，正文换 p-2 终端，进行中取消停止并销毁，结束后确认销毁、清 installedFetched、复扫并更新标记。卸载视图只解绑，回来重挂同一 PTY。验离页、失败退出、取消后重入和迟到结果，确认操作约束到列表版本和正确的全局 npm 环境，不误卸其他前缀或运行实例。
- N8N9　R/Config.vue、../Conf/{index,common}.vue 和 setup.ts、F/index.ts 92–107、F/utils.ts getDefaultEnvContent。首次配置页缺文件触发 initConfig 后更新，启动也触发。BaseDir/n8n/n8n.env 不存在才创建并写同内容 n8n.env.default，按原模板保留注释、空行和末行。已有配置不覆盖。env 扩展、源码与常用按模块记忆，常用滚动区 p-4，页脚 gap-3，打开、保存带脏态点、恢复默认、导入导出和冲突脏态。常用 13 项按顺序为 PORT 5678、HOST localhost、PROTOCOL http、PATH /（前四均带 N8N_）、DB_TYPE sqlite、N8N_USER_FOLDER、N8N_ENCRYPTION_KEY、WEBHOOK_URL（三者空且双引号）、N8N_LOG_LEVEL info、N8N_LOG_OUTPUT console、EXECUTIONS_PROCESS main、EXECUTIONS_MODE regular、N8N_METRICS false。原文案提示与启用勾选，注释禁用。500ms 深监听更新草稿，启用替换或前插、禁用移除。验证未知键、同前缀键、CRLF、等号和切页快速保存。避免原版宽松正则误删前缀相同的不同字段。
- N8N10　R/Config.vue 13–64、F/index.ts 238–259。常用底部 mt-6 px-1 分隔标题、危险按钮、说明，警告可取消，等待轮转后反馈重启或错误。resetOwnerDB 指向当前数据目录的 database.sqlite 和旧 .n8n-user-management.json，缺文件略过。原翻译承诺保留工作流，源码实际删除完整库，含库内工作流和凭据。必须如实告知影响，用独立临时库验证取消、运行中保护、路径替换、失败与部分结果。不可在真实用户库试删。

## 用户和数据

- N8N11　R/Users.vue 1–15、99–118、283–347、F/index.ts 415–534、F/utils.ts readEnvValue。挂载并行取目录和列表。卡头 30px、gap-3，只读小输入、扫描、修改。默认 ~/.n8n，配置取首个有效 N8N_USER_FOLDER。扫描顺序为 ~/.n8n、进程环境、文件配置、/var/lib/n8n、~/n8n、若有 /home 下各用户 .n8n，保序去重且要有 database.sqlite。无结果警告、唯一直接应用、多项 520px 单选预选首项可取消。手选允许新建和显示隐藏目录。建目录后替换有效配置或注释行，均无则前插双引号路径。成功更新路径、提示重启并重载用户，失败保留原状态。验证迟到旧列表不得覆盖新目录，切库后旧弹窗不得改写新库。
- N8N12　R/Users.vue 16–96、349–399、F/database.ts 15–46。工具栏 gap-2 mb-4 刷新、添加用户、改所有者密码。离线 SQLite 只读 user，不要求服务运行或登录。缺库空列表，不创建库，读取异常反馈。带边框及加载遮层，姓名最小 150、邮箱最小 200、角色 120、状态 100、操作 80。owner/admin/其余 member。禁用灰优先于空或 NULL 密码待激活黄，其余绿。只返回展示字段和 isPending。点 ⋯ 菜单依序改名、重置密码、改角色、启停、红删除。owner 仅前两项。原则上用 Rust SQLite 适配旧 node 临时脚本，保留角色限制与 bcrypt 兼容，不导出密文。
- N8N13　R/Users.vue 203–252、521–575、F/database.ts userCreate。480px 新建弹窗，标签 120，邮箱、名、姓、默认 member 可选 admin、新密码可显隐，打开时清空。缺邮箱或密码警告，拒绝重复邮箱。新 UUID、bcrypt cost 10、disabled 0、UTC 毫秒创建和更新时间。成功关闭刷新，失败保留。原版仅返回值含 inviteAcceptUrl 或 user.inviteAcceptUrl 时开 560px 只读三行邀请弹窗可复制，现 SQLite 路径无 URL，不生成伪邀请。
- N8N14　R/Users.vue 137–201、383–491、F/database.ts userSetName、userResetPassword、userSetRole、userSetDisabled。改名 440px 标签 110 预填可清空，行重置密码 440px 标签 130 空值拒绝、可显隐、bcrypt cost 10，仅改库。角色 400px 标签 80 member/admin，启停直接执行，owner 后端拒绝角色及启停。以 ID 更新 updatedAt，验证对象消失与角色变化。弹窗确认加载，失败保留，改名、角色、启停成功刷新，原版行密码成功只关闭提示。
- N8N15　R/Users.vue 120–136、494–518、F/database.ts userDelete。440px 以邮箱提示，取消不写，红按钮带忙态，响应后关闭，成功刷新。后端拒绝不存在行及 owner。原文案宣称向 owner 转移工作流，代码仅 DELETE FROM user 并未显式移交，避免错误承诺，不擅自添加迁移逻辑。
- N8N16　R/Users.vue 254–272、577–615、F/index.ts 377–413、F/database.ts userChangeOwnerPassword。独立所有者密码弹窗 480px 标签 130，清空可显隐，非空必需。按配置 N8N_OWNER_EMAIL 定位，缺邮箱或不存在报错，成功写 bcrypt 10 与 updatedAt 再同步 env 的 N8N_OWNER_PASSWORD。原版只替换有效或注释行，缺行会虚报已同步，且仅按邮箱识别。验证角色核实、缺键、特殊字符、库已更新而文件失败分别反馈、取消与敏感信息清理。
- N8N17　R/Logs.vue、../Log/{index,tool}.vue、F/index.ts 536–560、src/main/core/mcpToolMetadata.ts。日志页仅当前版本 n8n-版本-start-out.log，src/render/store/brew.ts 101 起无当前时取首个已装并保存，已有当前按路径和版本匹配。../Log/setup.ts 45 起只读监视，离开销毁，定位、刷新、清空，缺文件禁用。公共接口配置列 n8n.env 和 n8n.env.default，日志有版本时另列 start-error，无版本空列表。追加写、旧 root 日志备份及启动失败只取本次诊断参见 ServiceStart.ts。MCP 元数据含生命周期、查询、安装，不属数据库类。src/main/core/MCPTools.ts 725–801 配置与日志只返回名称、路径和存在状态。MCP 安装走通用 Base/index.ts 755 起 installSoft 期待 zip、appDir、bin，F/version.ts 的 npm 元数据缺这些字段，不能把声明当作可用安装证据。MCP 接入时核实版本存在并复用真实 npm 安装结果。未发现 getRunningVersion 或 _n8nLogin 的页面消费者，不新增登录按钮。

## 历史校验

- 4ce79270 将 macOS 写脚本改成直接 spawn 并以返回 PID 为准。043533fa 的 scripts/service-spawn-smoke.ts 166、约 240–354 使用两阶段启动停止，验 3 秒仍存活、无新增 start-*.sh、停后每 500ms 最多 20 次确认退出。9dcc45be 修复仅用端口打开仪表盘。d6feaa21 去掉侧栏独立检测，现存 scripts/renderer-operation-boundaries-test.ts 78–81 禁止侧栏 IPC、watch、onMounted、checkRunning、赋值 run/pid，禁止 fork checkRunning。
- 885e2c2b 删除前最后 043533fa 的 scripts/ai-coding-group-test.ts 45 明定 N8N 在 ai。scripts/stop-process-list-cache-test.ts 220 检查 7c23438a 引入的 StopProcessPidList，针对旧 Windows 分支，现 scripts/n8n-stop-test.ts 也有 win32 守卫。macOS 验共同的停止归属、回收与共享快照边界，不移植 Windows 专有代码。以上用例均只读。

## 独立核差与前审结论

n8n_pre 核对主清单 main.md。主清单首段明确引用上述 N8N1–17 全部细目。入口与仪表盘覆盖 1、2、5，版本与 PTY 覆盖 3、7、8，服务及日志覆盖 4、6、17，配置覆盖 9、10，用户及离线存储覆盖 11–16。确认了重置整库风险、删除不保证工作流转移、所有者密码两步写入的部分失败、首启请求只发往自有实例，以及 MCP 通用安装声明与实际 npm 路径的差别。无缺失的页面或操作链。

主清单摘要略去的条件由本前审细目补齐，后验需据此挑选失败用例。

- N8N1–3、5、17。无 current.version 进入第二页；侧栏状态按当前路径和版本，仪表盘按任意运行行，日志无当前才选首行。d6feaa21 与 renderer-operation-boundaries-test.ts 78–81 排除独立侧栏轮询及手写运行状态。服务表共享列、备注编辑及右固定列与版本管理三列需分别对照。
- N8N4、6、9、11。仪表盘和目录取首个有效赋值，启动环境取最后一项。500ms 期间切页与保存、启动检查时刻库已出现、就绪超时或晚到、旧日志与新失败混淆、单个目录直接应用及切库后延迟提交单独覆盖。
- N8N12–16。行重置密码仅改库，所有者单独同步配置。删除收到失败响应仍关窗，其余编辑失败保留。创建的 SQLite 返回不含邀请 URL。owner 禁止删除、改角色与启停也在后端验证。
- 历史范围澄清。043533fa 的 stop-process-list-cache-test.ts 第 220 行仅对当时 Windows 路径作源码断言。主清单所说组停按 macOS 走公共监管路径核验，不能把此断言作为 macOS 实机通过证据。

结论为 APPROVED，适用于主清单及其引用的 N8N1–17 原版前审范围。生产代码、系统操作、视觉结果和回归实跑仍须后审。
