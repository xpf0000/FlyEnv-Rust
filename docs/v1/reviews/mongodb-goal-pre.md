# MongoDB macOS arm64 增量前审

独立 reviewer /root/pre，FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c（master 干净），FlyEnv-Rust aefb61857a9d3585b1e3ee5c9240bbe50134bebc（main 有其他在途改动）。先从固定原版提取以下清单，发给实施者后再核对差异。本次只读源码和历史断言，未运行原版脚本或验收实机界面。

## 独立发现

- 入口与服务。src/render/components/MongoDB/{Module.ts,aside.vue,Index.vue} 接数据库第 8 排序键、可见性、活动路由、组、托盘、阻止开关冒泡与禁用原因。AppModuleSetup/checkVersion → service、versionManager、configFile、log 四页，Main 的语言环境和有效主窗下限要进入截图。ServiceManager/index.vue 的左侧 MongoDB、FolderAdd、tool-left 与右侧刷新，刷新禁用并旋转。核对版本、异常路径、备注、PATH、别名、运行中/忙碌/停止与行操作。EXT/index.vue 的 macOS MongoDB 菜单仅添加到环境变量→设置别名，扩展属于 PostgreSQL，删除属于 Windows。
- 发现与包。src/fork/module/Version → Mongodb/index.ts 的自定义目录、mongod 和 MacPorts bin/sbin，去重、排队 --version、失败行、排序。VersionManager/index.vue 默认无静态源及 SDKMAN，brew/setup.ts 首次 mongodb/brew，community 或 enterprise 可带 @版本，Port 匹配 mongodb 加数字并过滤描述，官网 community。安装/取消、重入和刷新按实际目录回查。Windows zip 与 mongosh 安装不纳入。ModuleOnboarding 是入口消费者，Podman 和 PHP 同名引用不接管此服务。
- 文件与进程。Config.vue、Logs.vue 与 fork 都按 major.minor 对应 mongodb-*.conf、mongodb-*.log、data-*；static/tmpl/macOS/mongodb.conf 使用回环双栈、追加日志，缺省端口 27017。仅缺失时生成，--config、--logpath、--pidfilepath。Conf 无常用页，打开、保存、载入默认、导入、导出；Log 单卡开文件、刷新、清空。核对取消、失败不覆盖和切换系列默认值（原版 watch 只首次加载有串用风险）。Base Unix 使用 TERM 并确认退出。MCPContextResolver 与 MCPTools 消费服务、路径和端口，getConfigFiles/main、getLogFiles/log 和三种面板日志须仍可用。
- 面板。任一行 run 才显示绿色 20px http，当前 Node 缺失或 opening 时禁用。DbGatePanel.ts 单例，首装可关闭常驻通知，终态回收，敏感 URL 仅成功打开。src/fork/module/DbGate 的选定 Node/npm、私有工作区、Basic Auth、禁用 shell、3000 起 20 个端口、入口/PID/监听/健康核验、首次不健康确认归属退出后重试一次。活的未知 PID 禁止覆盖。f6314ba2 添加认证，0ca725e7 保留跨页状态，559fdd56 抽离控制器，f84aed13 区分面板独立停止和先停面板再停数据库，失败传播。scripts/mongodb-dbgate-test.ts 删除前 043533fa41973ca81e9bb3863a99314fb637bbe3 含重复打开复用、凭据隔离、按钮及安装提示断言；早期固定包版本不作为当前要求。

## 交换后核实

前审通过，可进入增量实现。实施者清单与上述范围一致。复用共享服务表、行菜单、版本管理和全局通知，逐状态核对 MongoDB 的实际插槽与文案。现有 Module.tsx 额外日志子页改为单日志，保留独立日志接口。DbGate.tsx 的按钮 cleanup 不应销毁模块任务，离页、重入、手动关闭提示、结束清理、服务 PID 改变后的迟到结果需新验。

原版直接传配置，Rust 保留受管路径、回环和前台边界，允许安全的授权、复制集、性能与日志选项。document.rs 接受字段后还要检查 service.rs 重建的实际启动配置，查询有效值，依赖缺失或冲突不得伪报成功。原先安装、双版读写、面板及 PTY 只复用调用链未变的断言。此次通过仅指范围和处置，正式窗口同状态对照、操作中与失败态及真实系统效果由后审复核。

## 增量前审 · MCP 连接端点

复核固定原版 src/main/core/MCPContextResolver.ts:808（git log -S 'port = 27017' 指向 cfdb56a6），MongoDB 始终返回 127.0.0.1:27017 和默认端口来源。Rust composition/mcp/context/database.rs 原先继承此值。运行配置为其他端口时，照此连接可能到达另一实例。通过 ADAPT 方案：ServiceProvider 为 TCP 端点提供缺省 None，MongoDB 由启动时的私有运行记录提供实际回环地址及端口。context.rs 只取选中二进制匹配的活跃状态，模块核对 PID 和 generation，拒绝过期身份；运行时标明 host/port 来源，停止时保留原版默认。避免改变 PostgreSQL 套接字、用户名或其他模块默认值。验收将启动端口、随后写入尚未应用的端口与 27017 区分，比较真实 mongosh、PID 文件、数据目录、MCP 连接及停止态。

## 增量前审 · 绑定版本与启动组

- `mongodb.installed-and-service`。固定原版 src/render/core/Module/Module.ts 默认 isOnlyRunOne，startSingleFlight（292a6cb0）合并并发请求；ModuleInstalledItem.startInternal → onItemStart 等待所有前置 stop，遇错或超时不切换，随后更新选择并请求启动。允许点击另一可用行。通过在服务串行操作内校验目标版本、配置、数据、日志及端口再停旧启新，成功再持久化选择的适配。旧库占同一端口时区分已知绑定与外部监听，停止后重新校验。留意当前选择与运行 bin 不同的情形。
- `mongodb.dbgate`。换版包含旧面板停服，失败阻断数据库停服，旧打开结果不得作用于新 PID。
- `mongodb.package-sources`。发现、Homebrew、MacPorts、官网及任务按上文版本管理范围，换版不能改写安装目录。
- `mongodb.managed-yaml`。预检受管边界和实际生效值，目标配置无效应保持旧实例；已成功停旧后新进程失败如实反映实际状态。
- `mongodb.consumers`。原版 StartupGroupRuntime.ts 调用目标 start(interactive)，Runner 跳过已运行的目标并按 continueOnFailure 处理失败。Rust StartupTargets.ts 初始对不同活跃版本直接报错，bound 控制不更新选择；已反馈需显式处理该差异，按真实 bin 验证目标终态、错误和选择。MCP services/lifecycle.rs 切换前已有独立 stop，不能将桌面预检证据用于该路径。连接端点按上一节。

已核实启动组差异处置。StartupTargets.ts 仅在模块启用 switchVersion 且运行 bin 与目标不同的启动请求中走服务行切换，成功后更新选择，冷启动保持原组绑定及持久偏好。其他模块维持既有冲突处理。增量实机验收使用 verify-mongodb-consumers.py --switch 区分已运行的 8.2 与组目标 7.0，单独复核旧进程、监听、选择和文件归属。
