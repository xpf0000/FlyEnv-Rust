# mysql 独立前审 · macOS arm64

独立 reviewer /root/review 在收到主清单之前读取相邻仓库 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c（clean），对照 Rust a7fd953a。高风险，以下为源码和既有证据核查，未执行 OS 或截图验收。用户明确排除具名群组，Group、徽标、组配置日志及组启动均不迁移，独立 cluster 插件不属于此入口。

## 独立发现

- src/render/components/Mysql/{Module.ts,aside.vue,Index.vue}。数据库服务 mysql 顺序 6，30px 图标，侧栏点击导航、开关阻止导航、状态/禁用原因、托盘与全局普通启停。进入 checkVersion、扫描后初始化保存项。主窗侧栏至内容区核对 mt-3 单选服务、版本管理、配置、日志、慢日志。服务左侧 phpMyAdmin 29px、600ms 提示和行操作 SetUp 管理。原版 ServiceManager，VersionManager，Conf，Log 共用入口需在同状态、800 和正常宽度下检查中英文浅深色、滚动、焦点及取消。
- VersionManager/index.vue 在 macOS 默认 hasStatic=false。修正初查的在线包判断，Mysql/index.ts 的 winx64 ZIP 不适用。保留官网、brew mysql 及 mysql@数字版本、port mysql 数字版本及配套 -server 同增删（VersionManager/port/setup.ts），刷新、失败和任务反馈。包管理器真实变更需授权。
- Config.vue 绑定当前 X.Y，原文/常用切换，端口、socket、key_buffer_size、query_cache_size、tmp_table_size、innodb_buffer_pool_size、innodb_log_buffer_size、sort_buffer_size、read_buffer_size、read_rnd_buffer_size、thread_cache_size、table_open_cache、max_connections，启用与编辑按 500ms 回写。校验版本支持和切换时未提交项。Logs.vue 绑定 error/slow。沿用受管私有 socket、目录及真实实例检查，保留边界并说明禁用项。
- Manage/index.vue 无头 85% 抽屉、关闭销毁，绑定点击行。停服提示、运行时加载与重启后刷新，有忙锁。行启停重启、建库、root、phpMyAdmin、备份拆分按钮。Manage/manage.ts 的 flyenv-mysql-manage-key 按 bin 保存口令、备注/库用户、目录，运行结果临时。成功取全用户后清理已删除用户和库记录，失败不可清空保存值。database.vue 多选，按保存且仍有权限的用户、直接全库权限、全局权限、root 顺序，排除系统库，复制库/用户名、遮罩显隐和显式复制口令、修改备注。适配时避免全局表串实例、跨代迟到覆盖和原版 console 泄密。
- addDatabase.vue 先校验库/用户 ASCII 字母开头及字母数字下划线 3–64/32，库名同步用户，密码生成 16、最少 3、字符约束。utf8mb4 默认，另有 utf8/gbk/big5，修改清空校对，8+ 0900，默认与显式选项。停服先启动；已有库/账号测试权限范围和部分失败，避免通配下划线授权。setPassword.vue 保存仅更新本地，重置须确认并停服维护、验证后恢复，root 及普通用户都要覆盖，失败不可误报。禁止 argv、日志或普通快照泄密，维护隔离网络，退出回收。
- setBackupDir.vue 支持输入、目录选择、取消。无选择/重复备份不执行，无目录临时选目录。src/fork/module/Mysql/{index,DatabaseDump}.ts 按实例配置/端口、同目录 mysqldump、utf8mb4、single-transaction、no-tablespaces、>8.0.0 关闭列统计、逐库临时文件成功才发布，失败独立汇总，结束打开目录。验证取消、同名不覆盖、目录拒绝、Unicode 及 GTID 新实例导入。
- ServiceManager/setup.ts 查 isAppPHPMyAdmin，Manage/index.vue 查 phpmyadmin.test。按 SSL、运行中的 nginx/apache/caddy 端口打开；缺站由 ServiceManager/phpMyAdmin.vue 选择最高 PHP 版本，Host/Task.ts 的 TaskAddPhpMyAdminSite 复用缓存/站点、下载解压、CA 条件、建站、刷新并打开；覆盖取消、进度、失败。未经授权不可改系统 hosts/证书。AI/Fn/Mysql.ts 依赖普通扫描启动，既有服务和 MCP 消费者需维持身份边界，无需另迁 AI。

## 历史与对表

读取 694e7ef8 dump diff、AccountSession.ts 和 043533fa:scripts/mysql-init-password-port-test.ts（885e2c2b 删除），按 b3954113、8b24415a 保留实例端口/socket、重试与脱敏。7f510231、ac1285c3、7e39c2da、fa020056 对应反斜杠和 NO_BACKSLASH_ESCAPES、权限字面量校对、版本校对选项、无 shell dump。见 [既有原版实测](mysql-family-management-pre.md)。

与主清单核对后同意开工。普通服务认证、原文和日志按 [旧窗口证据](../evidence/macos/mysql-family-window.md) 中未受影响部分复用。入口与常用配置补差，管理、软件源、phpMyAdmin 新增。已回传口令两动作、管理实例归属、Port 配套包、两处站点查询差异。后审按实际变更核对，尤其不得将未授权系统动作、旧普通服务、原版实跑或模拟结果记成新管理路径验证。

## 前审 ID 回填

Reviewer /root/review 独立调查后与主清单对照，以下均同意进入实现。此处仅补 ID，不追认实施阶段结果。

| ID | 前审结论 |
| --- | --- |
| mysql.entry | DELTA。保留服务、托盘与公共开关，去除具名组及标记，核对五页与行管理。 |
| mysql.common | DELTA。常用项与原文联动，沿用受管私有 socket 和版本校验。 |
| mysql.packages | NEW。官网、Brew 和 Port 配套包，winx64 ZIP 不适用。 |
| mysql.accounts | NEW。按运行实例建库授权，校对、备注、取密与仅保存密码分开验证。 |
| mysql.reset | NEW。确认后独占维护、认证、恢复，覆盖错误旧凭据与过期请求。 |
| mysql.backup | NEW。按实例及同安装 dump、多选、部分失败、目录与回灌。 |
| mysql.phpmyadmin | NEW。服务与管理两个入口，复用 Host，验证已有站点和安装链，保持系统权限边界。 |

## 反馈增量前审 · mysql.packages 与 mysql.entry

Reviewer /root/review 在查看本轮新实现前，独立从 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 调查，已向主代理发送差异检查点。仅重开以下行为。

- **mysql.packages 排序**。src/render/components/VersionManager/brew/setup.ts 的 tableData 按可用 version 降序，首段保留，后续逐段 parseInt、无数字视作 00、小于十补零，拼接后转整数，等键保持输入顺序。以 9.7.1、8.4.9、8.0.46 和多位小版本检验，不能按公式名或已安装优先。
- **mysql.packages 安装窗口**。brew/index.vue 点击安装/卸载调用 handleBrewVersion，UpgradeDialog 用于升级。原版直接进入 PackageTerminal.vue，在版本页替换列表，顶端状态和可滚动错误、中间可伸缩 PTY、底部运行时取消和完成确认。Controller.ts、UpgradeController.ts 保留全局单任务和跨页重挂，不能将卸载视图当取消。成功或带退出码失败刷新安装及目录，独立呈现刷新错误；已取消且刷新正常自动收起。a9c8714d 和 scripts/homebrew-upgrade-{controller,transport}-test.ts 追踪共享终端和确认、取消。用隔离程序验证，不操作真实系统包，保留产品的受控授权边界。
- **mysql.entry 其他版本**。ServiceManager/index.vue 和 setup.ts 区分稳定 run 与过渡 running。src/render/style/index.scss:2769、2894 的非当前启动按钮默认隐藏，鼠标进入整行才显示；当前运行版本显示停止、重启。点击版本文本只 emit，Mysql/Index.vue 未接。独占操作忙时锁列，稳定运行不锁其他版本启动。core/Module/ModuleInstalledItem.ts → Module.ts 的 startSingleFlight 与 onItemStart 先等停止成功，再切换当前 path/version/bin、启动目标、校验正 PID，旧停止失败或请求超时不得迟到修改。292a6cb0 引入单飞，043533fa:scripts/module-lifecycle-single-flight-test.ts 在 885e2c2b 删除前验证旧服务全停、并发首个请求生效、结束释放。需实测非当前行悬停、点击、真实进程换代与失败边界。

### 反馈增量前审 · MySQL 扫描与服务页

Reviewer /root/review 仅依据 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 调查，已在核对本轮实现前发送行为清单。

- **mysql.entry / S1 扫描**。src/fork/module/Version/index.ts 的 allInstalledVersions 先清本批目录缓存，Mysql/index.ts 通过 util/Version.ts 扫 PATH、系统与自定义目录、AppDir、MacPorts 的 /opt/local/lib/mysql*/bin 和各 Homebrew Cellar。Cellar 来源包括标准目录、配置值、brew/nb 路径推导、--cellar 和 --prefix；枚举名称包含 mysql 的目录下所有版本，未链接版本也应可见。mysqld_safe 真实路径去重、排除 mariadb，以同目录 mysqld -V 的 Ver 数字段确定引擎版本，按数字版本降序。探测失败保留版本诊断。历史 817241a3 的二进制探测缓存与扫描目录缓存分离，安装后应发现新路径并保留未变化版本的缓存收益。
- **mysql.packages**。mysql@8.4/8.4.13_1 是安装路径和包修订身份。服务行以引擎实际输出为准，不能因目录含下划线或无 opt 链接而漏报。brewInfoJson 返回 stable 供可用列，Brew/UpgradeCatalog.ts 分别保存 installedVersions 与包含 revision 的 availableVersion，brew/index.vue 已装列优先显示安装版本清单，缺升级信息才退回勾选。核对正式入口扫描、刷新及真实启动时二进制、数据目录与 8.4 系列对应。
- **mysql.entry / mysql.phpmyadmin**。ServiceManager/index.vue 头部从左至右为标题、24px FolderAdd、tool-left，最右刷新。Mysql/Index.vue 插槽使用 29×29、viewBox 0 0 1024 1024 的三色内联 SVG（#CCCCCC、#6C78AF、#FB9800），600ms 顶部 phpMyAdmin 提示，点击停止冒泡并打开。服务卡片以表格结束，无 socket 文本和运行/PID 底栏。侧栏和行停止/重启图标继续反馈服务状态。展示差异不改变实际受管端点、进程监管和 phpMyAdmin 绑定。

### Socket 与管理按钮独立增量前审

Reviewer /root/review 依据 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 独立提取本次标准，已在查看本轮生产差异前发给主代理。

- **mysql.common / mysql.entry**。src/render/components/Mysql/Config.vue 与 src/fork/module/Mysql/index.ts 的默认模板都给出 [mysqld] 下端口 3306 和 socket = /tmp/mysql.sock，文件按 X.Y。macOS 常用项为可开关字符串，读取去引号，启用后写双引号，关闭移除，500ms 同步。getMysqlSocket 去首尾空白、引号再去空白，缺失或空回退默认。普通启动在 defaults-file 外显式传 --socket，实际服务、配置、外部客户端需要一致。检查真实 SQL 的 @@socket、普通客户端默认登录、自定义绝对路径、重开、端点被占用和切换版本；已有配置不得被静默覆盖，异常时不接管或删除其他实例资源。
- **mysql.accounts / mysql.reset / mysql.backup / mysql.phpmyadmin**。8b24415a 明确覆盖默认及配置端点。Unix mysqladmin 初设使用普通 socket；维护单独将结尾 .sock 换成 .完整版本.sock，无后缀则追加，维护客户端跟随。原版查询和建库使用 127.0.0.1 与配置端口，再尝试 localhost；694e7ef8 备份首参为该实例 defaults-file，指定回环与端口。适配时可用私有隔离初始化、维护与认证探测，管理、备份及站点应绑定实际运行代次，不能因磁盘配置改动或错误密码向无关实例发送凭据。043533fa 的 scripts/mysql-init-password-port-test.ts（885e2c2b 删除）记录 #773：曾因访问默认端口导致新实例保留空管理员口令。
- **mysql.entry 管理抽屉**。Manage/index.vue 与 src/render/style/index.scss 的 .el-button.status 使用 22px 图标，运行态停止为 #01cc74，禁用 #7c7c7c，普通悬停 #fdab1f，启动与重启默认继承。添加库、root、phpMyAdmin 与拆分备份按钮为默认样式。Manage/setPassword.vue 重置 warning、保存 primary，Manage/addDatabase.vue 确认 primary、取消默认。应核实启动/运行/过渡禁用以及真实点击，不复用仅服务表格的截图代替抽屉。
### mysql.accounts / mysql.entry 管理页启停进度独立前审

Reviewer /root/review。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，仅 MySQL。由 src/render/components/Mysql/Index.vue:47,99 的版本行管理入口进入 85% 宽抽屉。Manage/index.vue:16–65 与 src/render/style/index.scss:2656 起显示，卡片头部左侧横排垂直居中，首项是服务控件，紧接添加数据库、root 密码、phpMyAdmin、备份。

- 本实例 item.running 时，单个无文字 loading link 按钮原位取代整组服务控件，启动、停止、重启均在添加数据库左侧。结束后按 item.run 恢复启动或停止与重启。内容区仍按 item.run 显示停服提示或数据库表，整区遮罩只跟随 backuping。
- versionRunning（模块启动中或任一版本忙）只控制服务、建库、root 密码禁用，别的版本忙不应触发本行转圈。Manage/index.vue:124–135,174–190 在运行稳定后重新查询。core/Module/ModuleInstalledItem.ts 的 serviceDo 分派操作，异常提示并按终态恢复，旧操作收尾不能清掉新操作状态。
- ADAPT 原生进度控件。实窗核对当前安装启停与重启时只在工具栏首位转圈，成功或失败后消失，其他管理操作不误触发。本次为源码前审，动态位置待实窗验证。

### mysql.entry / mysql.accounts 启动失败提示独立前审

Reviewer /root/review，固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。仅 MySQL，排除群组。

- 管理抽屉 src/render/components/Mysql/Manage/index.vue:53 调用 item.serviceDo('start')。core/Module/ModuleInstalledItem.ts:125–156,241–266 将启动错误、缺失有效 PID 或异常转为失败文案，结束忙状态后经 MessageError 提示。服务页 ServiceManager/setup.ts:97 直接调 item.start()，字符串结果同样走 MessageError。缺少安装信息或已有任务时的前置返回不属于已执行启动的失败。
- 公共 util/Element.ts:16 使用 ElMessage 的 error 类型、showClose、app-el-message 和 zIndex:99999。6fe1e4df 引入 Helper 连接失败的显示替换，普通 MySQL 错误保留原文。ADAPT 以原生文本显示，保留换行，避免解释进程输出中的 HTML。
- yarn.lock 固定 Element Plus 2.14.4。Main.vue 只提供语言。es/components/message/src 的 method、message、instance 和 theme-chalk/src/message.scss 表明挂在 body，顶部距窗顶 16px，全窗水平居中，显示在当前抽屉和遮罩之上。实际组件挂载时 nextZIndex，行内样式取 currentZIndex，不能只凭传入的 99999 判断可见性。连续消息按高度加 16px 往下排列。style/index.scss:367 限宽 70vw、限高 70vh，内容 14px 字号、18px 行高，可选中、换行、滚动，错误图标和右侧关闭叉垂直居中。
- 默认 3000ms 自动关闭，移入停表，移出重新计时，右侧叉或文档 Escape 可关闭。建议真实端口冲突复核服务页及打开抽屉时均可见、错误只出现一次、手动关闭后仍可操作、自动消失且启动进度已恢复。以上为固定源码前审，实际层级和交互待实窗核验。

## 共享提示动画增量前审

独立审查人 pre-mysql-toast-independent。4d7cf37f 起点及四份用户改动摘要见下行计划。门禁按 MessageLayer.tsx 直接引用命中 mysql.entry，仅核 macOS arm64 既有消费，不重开 MySQL 迁移。

- c39c72df 的 src/render/components/Mysql/Index.vue 进入 ServiceManager 或 Manage/index.vue。沿用上文已查的两条启动失败链，经 util/Element.ts 的 MessageError 交给 ElMessage。原版 yarn.lock 锁定 Element Plus 2.14.4，theme-chalk/el-message.css 的 el-message-fade-enter-from 和 leave-to 在顶部居中时向上移动自身高度，透明度为零，base.css 的透明度过渡为 300ms，位移及堆叠位置过渡为 400ms，默认 ease。app-el-message 的尺寸、换行及滚动样式不替代上述动画。
- Rust 起点 MySQLFamily/Module.tsx 的 onError 指向 messageError。app/layout/Main.tsx 与 modules/MySQL/Manage.tsx 使用同一个 MessageLayer，由最内层宿主渲染。起点按 windowMessages 直接挂载与移除。增量限呈现，不修改定时、历史、重试、进度及进程归属。
- E8 正向查主窗与抽屉各一条真实错误，入场、稳定顶距 16、手动或到时退场。叠加及切换宿主不得重复触发、遮挡或误关抽屉。E7 反向查启动失败后原有服务按钮恢复，不因退场重做操作或继续占用忙状态。docs/v1/evidence/macos/mysql/README.md 的 E7、E8 记录过失败恢复、同态位置与关闭，时间过程仍须增量验证，静态截图不足以证明动画。

PARITY {"target":"module.mysql","behavior":"mysql.entry","platform":"macos","reviewer":"pre-mysql-toast-independent","categories":["UI","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Mysql/Index.vue","expected":"服务页或管理抽屉启动失败后仅出现一条顶部居中错误提示，从上方淡入并向上淡出，关闭提示不关闭抽屉或改变服务状态","scope":"公共 MessageLayer 的 macOS 动画增量，仅复核既有 MySQL 启动失败反馈与进度恢复","forward":"E8","reverse":"E7","start":"4d7cf37f95e1e7f37cb1bdc56f9f06a17beaffb5","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"}}

## MacPorts 表头提醒增量前审

独立审查人 pre-mysql-port-independent。用户要求去掉 MacPorts 表头索引超过两周及 port selfupdate 的提醒。7dd3aa51 起点和四份用户改动摘要见下行计划。门禁按共享 ManagerTable.tsx 命中 mysql.packages，仅核 macOS arm64 既有消费。

- 固定原版 c39c72df 的 src/fork/module/Mysql/index.ts 中 portinfo 经 src/fork/util/Version.ts 的 portSearch 调用 port search，成功仅解析 stdout。MySQL 按数据库服务器描述筛选，以 /opt/local/lib 下对应包的 bin/mysqld_safe 判定安装。src/render/components/VersionManager/port/index.vue 使用表格展示包，不输出该 stderr 提醒。
- Rust 起点 src/components/VersionManager/ManagerTable.tsx 独立渲染 catalog.error() 与 data().warnings。用户要求限 MacPorts 成功结果的指定提醒。混有其他诊断时保留其他内容，真实失败、缺工具提示、Homebrew 同文警告仍走原路径。不得运行 selfupdate 或修改缓存与命令。
- P3 正向核对真实包行、表头与来源切换。docs/v1/evidence/macos/mysql/README.md 旧 P3 明记可见索引过期提醒，这一展示预期由本轮用户决定取代，须另验提醒消失。P1 反向核对包名、版本、安装状态及双源查询结果不变，补混合诊断与失败反例。此为增量计划，未复跑窗口。

PARITY {"target":"module.mysql","behavior":"mysql.packages","platform":"macos","reviewer":"pre-mysql-port-independent","categories":["UI","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Mysql/index.ts","expected":"MacPorts 成功查询显示 MySQL 包行和安装状态，表头不显示索引超过两周及 port selfupdate 的提醒，Homebrew 与其他诊断不变","scope":"仅核公共 ManagerTable 的成功提醒过滤对 MySQL 双源展示的影响，不变更查询、安装与更新","forward":"P3","reverse":"P1","start":"7dd3aa51cf9171463193e1bf47d75840a3911d1c","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"}}
