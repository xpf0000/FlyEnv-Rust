# MinIO macOS arm64 独立后审

/root/review 对照原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c、前审和 c17d4618..8467e2d6。逐项复核源码、回归断言、宿主与后端记录及截图，未在同一工作区另启宿主或重跑构建。

- minio.version-and-package-library 通过。实包安装、撤销、收据和受管卸载有真实结果。区分独立 Homebrew 真包命令与应用内隔离提供者。
- minio.installed-object-store 原高优问题已关闭。外部目录每次启动重查单盘格式，失联时仍能取得日志身份，选择后 finally 撤销临时授权。组启动返回时重新订阅当前代次，实窗可见 Console。额外系统交接与选择面板证据另列。
- minio.common 通过。保留本机根凭据的提示及不同密钥导入断言已补。首等号、重复赋值和即时草稿按服务端语义适配，保留独立保存和重启结果。

## 逐项复核

core.entry MIO.core.entry direct 未点行即找到启动控件并读回持久化目标，install 空目录自动显示 Static 和 Homebrew。
core.failure MIO.core.failure actual2 退出 41 后旧对象在新 PID 41498 可读。同 inode 格式变成 {} 时拒启且保留错误字节，换盘、错安装与占锁均拒绝。
core.scope MIO.core.scope 原版 Index.vue 的服务、版本、配置和日志都有生产路径。共享 Packages、目录选择和文档控制器沿用独立 owner，测试使用临时根。
ui.frame MIO.ui.frame 英浅 800 与 1200 复核两列及三列，1500 四列。首次宽图从 800 放大保留折叠侧栏，只能比较列数。frames 在中文深色 800 返回详情、1440 切换侧栏。
ui.controls MIO.ui.controls 29 项与原版字段清单对应。六组开合由表单测试覆盖，实窗粘贴 :19017 即时保存只改 Console 行，再保存时间戳未变。
ui.extras MIO.ui.extras menu 图中 PATH 在别名上方，固定四页顺序保留。无 MacPorts 页和额外运行底栏，增加凭据复制与输出流切换。
service.direct MIO.service.direct pair2 两个版本分别从 44057 重启到 44134、44571 重启到 44636，同名桶分别保留独立内容，关闭 Console 后仍可签名读取。
service.transition MIO.service.transition 包装器延迟期间控件禁用，真实服务 45027 意外退出后提示可关闭，再启动得到 45150。
service.consumers MIO.service.consumers group-back 已显示绿色 Web 按钮及两项复制，组启动 48263 后侧栏可停。托盘停止 49209 并释放双端口。MCP 在隔离授权下走实际 HTTP、重启和停止。
messages.error MIO.messages.error direct 两次真实占端口，顶部仅一条带端口的英文消息，按窗口中心和顶部 16 点断言。
messages.lifetime MIO.messages.lifetime 首次手关后可重试，再次等待 6.5 秒消息消失。异常退出消息关闭后连续轮询未重复。
installations.first MIO.installations.first first 空偏好首次选六月，保留有效四月偏好，分别核对完整 RELEASE 的日志标记。
installations.coexist MIO.installations.coexist 两个完整版本按时间倒序，启动和签名对象对应不同实际文件。版本探针要求成功状态和合法 banner，无收据安装未被执行或移除。
installations.path MIO.installations.path commands 把 Local 写回偏好，私有 zsh profile 验证 minio、miolocal 解析和别名真实版本，不改用户 shell。
installations.rows MIO.installations.rows frames 的 800 横滚断言固定服务与操作列、移动 Alias，详情可返回。警告行另由 InstalledRows 组件探针覆盖。
versions.catalog MIO.versions.catalog 七个 PGSTY 时间戳以日期及时间排序，8 月 4 日居首，2 月 14 日居末。Homebrew 直接查单个 minio。
versions.change MIO.versions.change install 真包发布收据摘要前缀 a1965c42，返回和取消未移除，经 Force Delete 确认程序目录消失，保留对象另见后端。
static.initial MIO.static.initial starting 的 0 B 首帧轨道无蓝色填充，区别于已有进度。
static.partial MIO.static.partial receiving 首项显示 1%，记录的 412 像素轨道有 3 像素蓝色，installed 同行改为已安装和卸载。
static.cancel MIO.static.cancel 下载时切页再回页取消未发布，重试成功。坏缓存及额外文件保护另见 releases 实包测试。
packages.partial MIO.packages.partial 共享 catalog 42 项通过，部分缺失保留已核验独立行；目标单配方不外推多配方实测。
packages.trust MIO.packages.trust 隔离提供者记录 homebrew/core/minio，切页重连，取消卸载未发命令，确认后卸载并刷新。独立真实 brew 命令未走该终端。
upgrade.preview MIO.upgrade.preview 两个夹具 keg 的升级与清理预览取消后无写入。公共 PHP 位置断言失败另记，未计入通过。
config.persist MIO.config.persist 外部改动后的旧草稿保存被拒，磁盘和在线 PID 均保留。文档无默认模板，模式重开和重复键由表单回归覆盖。
config.effective MIO.config.effective 临时 Chrome 登录到 /browser，快捷键保存后 45265 换到 45402，Console 从 49799 换至 49800。actual2 另经 TLS 和区域签名就绪，未测配额饱和。
logs.rotate MIO.logs.rotate 替换六月 stderr 后取消保留新内容，确认只清新日志，Finder 选中对应完整版本。旧游标冲突与外盘失联读取有后端反例。
tasks.owner MIO.tasks.owner 模块持有下载任务，重复请求被拒且跨页可取消。运行中卸载缺确认保留服务，提供身份和确认后回收端口与程序。
tasks.partial MIO.tasks.partial StaticController、Homebrew 各一项无界面回归通过，覆盖发布后刷新失败以及离页通知和重试。
terminal.session MIO.terminal.session 四项 PTY 测试、TerminalProviders 探针及隔离 brew 内联重连分别覆盖进程回收、句柄隔离和跨页恢复。
cache.restart MIO.cache.restart 三个独立进程共享缓存，两个探针累计各一次、各一次、两次和一次，仅变化文件重探。
wire.contract MIO.wire.contract wire2 匹配 82 个类型及 603 方法，cancelStorage 按 bin 和路径撤销，旧 setStorage 仍可调用，普通扩展请求不能取凭据。
files.write MIO.files.write files 重测使用与本机不同的输入密钥，导出为占位符，导入源未变。显式保存后新增注释且本机凭据保留。
files.collision MIO.files.collision 原生冲突取消后 protected 保留，Replace 后读回脱敏文档，源与活动配置均未被另存覆盖。
panels.native MIO.panels.native files 的打开与另存面板各取消两次，重开目录符合预期。reveal、logs 分别验证 Finder 选中配置和日志。

## 不适用范围

tool N/A 原版 Minio/Module.ts 注册 objectStorage 服务，非工具箱卡片。
interaction N/A Common 使用标准字段和下拉，未生成带嵌套编辑器的结果对象，分组交互归 config。
dynamic N/A 配置卡片按断点排列，没有由转换结果撑开的动态占位。
batch N/A 一次只安装一个版本或保存一份配置，没有多输入批量产出。
database N/A 对象目录不含 SQL 或数据库实例向导，既有单盘副本、格式和端口保护另在 core.failure 实测。
sql N/A 原版仅有 S3 和 Console，没有 SQL 档案、GTID 或恢复命令。
project N/A 独立服务不注册项目及其运行解释器。
dependency N/A 该页没有依赖选择页，etcd 为选填环境配置。
drawer N/A 管理操作使用独立浏览器，未注册管理抽屉。
## 验收边界

仅 macOS arm64 开发宿主和上述隔离条件。未测试生产对象、集群、外部信任链及其他平台。共享 PackageCatalogUpgrade 10/11 的 PHP 位置断言与 Neo4j 的 generation 类型错误仍保留。ohmyrust 报四条布尔参数与克隆提示，独立 Clippy 已通过。十个公共探针均有零退出结果。配置导入面板、指定临时 Chrome 登录和系统默认浏览器交接是不同断言。

## 补充复核

- picker2 的两轮原生目录选择均由 AppKit 驱动确认。第一次取消接管后未创建 storage.json 且目录仍为空，第二次确认后绝对路径绑定到所选程序。PID 55399 同时占有两端口，目标生成 .minio.sys/format.json，随后正常停止。与 actual2 的已存在单盘副本、取消授权后拒绝复用互补。
- handoff 已核对两项剪贴板值与 PID 48866 的当前配置。最初用 lsof 事后判断浏览器持久连接的断言失败，不据此推定浏览器类型。复核主审提供的 Chrome 插件 openTabs 观测，Console 的 /login 在 09:58:11Z 和 10:00:56Z 分别对应回环端口 50507、50619，与 web、web2 记录的监听进程 51827、53893 相符。实际登录成功另据隔离浏览器的 /browser 断言。
- 插件第一次观测为 09:53:10Z 的 127.0.0.1:50228/login，与 handoff 时序相符，首轮日志仅打印 PID，未独立记录端口。端口逐项匹配采用后两次记录。
- wider/common-wide.png 在 1500×800 展开侧栏后补拍。与原版 original-minio-common-1500.png 比对，右侧内容区、四列首卡、第四项截断与下一行首卡位置相符。原版夹具留空侧栏，NSH 显示真实侧栏，边框、禁用填色和阴影保留控件差异。

结论为 APPROVED。minio.version-and-package-library、minio.installed-object-store、minio.common 在上述 macOS arm64 范围内通过独立后审。没有遗留阻塞或高优问题。


## 9b6fae8d 共享静态表探针复核

post-static-consumer-independent 依据补记的影响计划，逐项比对 c39c72df、acbbfddc 起点和 3cca3746 冻结的双向断言。登记实现未改，CLOSED 证据引用、版本及文件内容与冻结记录一致，仅沿用下述已测路径。

minio.common 核配置生效后的控制台换端口及外改冲突保留原进程。minio.installed-object-store 核两版行启动、过渡禁用及意外退出后重启。minio.version-and-package-library 核发布、确认仅删目标、跨页取消、重试和坏缓存恢复。未据此认定原版 minio-版本 目录可直接卸载。

本模块仍由 Packages::catalog 读取私有收据。installed 为真须有受管快照，卸载继续按原路径和身份核验。原版目录兼容分支未对本模块启用。核实本模块 StaticVersions 两例通过及回执摘要，外部行不再显示 Unmanaged 且卸载禁用。该探针不代表本轮重跑模块业务。

PARITY module.minio minio.common post-static-consumer-independent APPROVED 8d21b4dc520895db9d45b3618dda4125343595668d14238a4961602eef7b9148

PARITY module.minio minio.installed-object-store post-static-consumer-independent APPROVED 053d1e41810699d3d1cecbb65eafdd499397eca44d361eef428f3003efa1ba6a

PARITY module.minio minio.version-and-package-library post-static-consumer-independent APPROVED 5fb65b3e7340171fe7077fb144dea49e7284940532612b2e6ac17089805048bd

补核 ConfigScrollbar 回执与当前探针摘要一致。共享探针使用 ClickHouse 实窗，短文、滚动和返回三帧滑块底缘距窗口底部均为 100.0 pt。此结果仅用于公共编辑器滚动条。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。
