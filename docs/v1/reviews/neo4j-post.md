# Neo4j macOS 独立后审

`rust_projects` 独立核对固定原版 Vue、Java 策略、进程历史修复及正式改动。`dotnet_review` 从正常 AppKit 页运行官方 Community 5.26.35，并归档 32 张基线图与两张配置回归图。两个复核者使用独立程序段和临时资料，外部真实数据库、JDK 和应用偏好仅作扫描或读取。[产品实测](../evidence/macos/neo4j.md) · [原版窗口](../evidence/macos/original/neo4j/README.md)

| 独立发现 | 修正与验证 |
| --- | --- |
| 官方启动器忽略原版传入的 `NEO4J_PID_FILE` | 以 `server.directories.run` 设置真正的私有 PID 位置。PID 候选、实际 JDK、Community 主类、两个完整路径参数和已拥有的进程组一起确认，两代官方主类都支持。正式服务读写私有 PID，应用与发行根分开。 |
| 无法判断归属时，早退路径可能强制结束需要落盘的 JVM | 使用私有进程组与 macOS 进程参数定位真正 JVM，再发 TERM，继续观察已登记的进程组。JVM 在信号前自行退出时回到原组回收，超过原版预算保留停止状态。真实旧版、新版和 AppKit 均观察过超过十秒的正常停机。精确 TERM 竞态仍只完成代码路径复审。 |
| Java 查找嵌套占用全局扫描预算 | Neo4j 在自己的扫描许可内辨认 launcher 与发行 JAR，Java 查询由原有注册器独立执行。真正运行前复用版本缓存验证 launcher 与实际 JDK。手动刷新候选通过共享刷新入口。Java 临时无法发现保留曾保存的绑定，已受管删除时按包身份回收关联。外部同路径重挂和双冷扫压力尚待专项复跑。 |
| 冒号、空白、转义和续行会让旧预检与官方配置解释不同 | 应用读取 Java Properties 语法并采用明确 UTF-8。用同状态 AppKit 编辑实例外 PID 覆盖后启动被拒绝。冒号禁用 HTTP 后只有 Bolt 监听，实际查询原值成功。拒绝冲突的私有 PID 设置。 |
| 只有 IPv4 检查会误解部分通配或 IPv6 绑定 | 读取真实配置端点及默认监听主机，检查归属到匹配地址的 TCP 连接。自定义地址发布的浏览器入口按实际运行快照确认。 |
| 旧版官方路径解析会将非 ASCII 目录改写为另外的目录 | 5.26.35 及 2026.10.1 的官方解析仍存在，真实旧版错误目录导致找不到配置。启动前明确拒绝会被改写的目录，2026.11.0 的官方修复保留普通 UTF-8 路径。独立验证新版两条中文完整进程参数、真实私有监听、HTTP、Cypher 和 11.23 秒停止。 [旧版官方解析](https://github.com/neo4j/neo4j/blob/2026.10.1/community/configuration/src/main/java/org/neo4j/configuration/SettingValueParsers.java) · [新版官方解析](https://github.com/neo4j/neo4j/blob/2026.11.0/community/configuration/src/main/java/org/neo4j/configuration/SettingValueParsers.java) |

## 组件与窗口复核

按英 1200 点浅色和中 900 点深色核对四个主标签、八列表、Java 列、运行入口、配置单文件、四种日志及移除。中文较窄窗口的 Alias 和右边固定列与原版同状态对齐。真实路径使候选弹层更宽，原生箭头打开时未翻转且弹层无三角，服务表的原生等待 glyph、冻结列阴影和编辑器当前行属公共 UI 差异。缺 Java 导向按钮的新版原生配对画面、快速成功时的 Browser 等待画面、横滚后固定列命中仍待补。已从浏览器只读核实两次真实点击均打开 `Neo4j Browser`。原版的独立 prompt 使用可控状态显示这些枝节。

受管卸载两语言使用实际数据库，复查配置、日志和索引留存。外部包管理器安装、历史用户目录迁入、真实托盘和 Intel Mac 仍待联验。原版 Neo4j 没有 MCP 生命周期注册。

## 本轮单目标

独立复核 /root/post 对照增量、原版、真实程序与屏幕，确认 960 右侧遮挡和配置定位已关闭。初次记录中的缺 Java、横滚、启动组、托盘、离线副本已补实测。旧数据、外部命令来源和瞬时状态的范围以[增量观察](../evidence/macos/neo4j/delta/README.md)为准。2111be14 复核确认 Env 悬停残影已清除，commands 登录命令通过。独立后审核对 34 条和 10 类排除项，未遗留阻塞问题。下列按证据索引归纳复核依据。

core.entry NEO1.core.entry 默认选择先于任何行操作。
core.failure NEO5.core.failure 失败未占用外部进程，重试连通。
core.scope NEO1.core.scope 注册和跨桥类型不变，其他行保留原内容。
ui.frame NEO1.ui.frame 固定列不挡启动，横滚后弹出层保持完整。
ui.controls NEO1.ui.controls 实机命中而非只测布局，缺依赖按进程隔离。
ui.extras NEO1.ui.extras 不支持行保留警示，拒绝为不可验证程序配置命令。
files.write NEO4.files.write 异目录实测，同一目标重写和受管别名拒绝由 config_exchange 覆盖。
files.collision NEO4.files.collision 系统覆盖决策和受保护路径各有反例。
panels.native NEO4.panels.native 原空目标在配置定位失败，明确传 config 后通过。
service.direct NEO5.service.direct 直接停止沿用原实机和本次 stopVersion，重开非界面推断。
service.transition NEO5.service.transition Installed 覆盖并发及过期状态，原生真机覆盖启动中和终态。
service.consumers NEO6.service.consumers 双安装另验启动组版本不改偏好，原版无该模块 MCP。
messages.error NEO1.messages.error 独立消息与旧通知负断言同时成立。
messages.lifetime NEO1.messages.lifetime 同代消费一次，未专门强制组轮询抢先。
database.empty NEO5.database.empty 未以预建库替代初始化。
database.existing NEO5.database.existing 准备方独立，非应用自写回读。
database.guard NEO5.database.guard 原失败有对照，保护范围限本次模块已识别的默认目录。
installations.first NEO2.installations.first 不靠点击补选，首屏证据与双安装分列。
installations.coexist NEO2.installations.coexist 真实双路径与非零探测夹具等级分开。
installations.path NEO2.installations.path 私有 profile 和真实命令，不改用户 shell。
installations.rows NEO2.installations.rows 八列、越界悬停和命令对象一起复核。
versions.catalog NEO2.versions.catalog 长列表末行另有受控数据，非目录截图代替下载。
versions.change NEO6.versions.change 删除范围与进程回收路径未改，新版另验安装和撤销删除。
static.initial NEO2.static.initial 无总量时不假定完成。
static.partial NEO2.static.partial 部分进度与完成回执分开判定。
static.cancel NEO2.static.cancel 取消走真实传输，坏摘要拒绝另有核心反例。
dependency.cold NEO3.dependency.cold 拒绝同路径换主版本，原版 21 和 25 手选另有实机图。
config.persist NEO4.config.persist 显式目标默认值和 Finder 路由一致。
config.effective NEO4.config.effective 配置重启策略三项与真实连接互补。
logs.rotate NEO4.logs.rotate 轮转锁、硬链接和公共 LogReader 另验。
tasks.owner NEO5.tasks.owner 服务与静态任务分别核对所有者和回收。
tasks.partial NEO2.tasks.partial 控制器夹具与真实发布回执分别记录。
cache.restart NEO2.cache.restart 冷暖命中、未变对照与非零退出均可辨认。
wire.contract NEO3.wire.contract 标准、旧请求与专属操作分验，未改 schema。

tool N/A 数据库服务由侧栏进入，不在工具箱注册。
interaction N/A 没有工具结果二级编辑，配置、日志和版本交互分别验收。
dynamic N/A 固定服务表和虚拟版本列表，不生成按内容高度展开的结果表单。
batch N/A 仅单文件配置和单版本操作，不接收多输入转换。
packages N/A 原版只有 Static，外部安装只发现，不提供包管理器安装。
upgrade N/A 没有 Homebrew 升级预览或 revision 操作。
sql N/A 原版连接图数据库通过 Browser 与 Bolt，不管理 SQL 连接或还原向导。
project N/A 没有项目目录或项目运行时选择入口。
drawer N/A 原版无独立连接抽屉，详情与菜单纳入服务表验收。
terminal N/A 无 Neo4j 专属交互式终端会话，PATH 与别名另验。
