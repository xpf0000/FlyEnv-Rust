# ClickHouse 独立后审

固定原版 FlyEnv 4.21.2 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。后审检查新版模块、桥接、测试调用链、隔离真机结果及 AppKit 复拍。原版实际 Vue、静态源、生命周期、CH-UI 与历史用例见 `docs/v1/modules/clickhouse.md`、`docs/v1/reviews/clickhouse-pre.md` 和 `docs/v1/evidence/macos/original/clickhouse/`。新版使用 `clickhouse-native4` 的 20 图。未打开或引用旧 UI3 的伴随日志或截图。

## 双语界面

- **CH1 服务。** 英文浅色 1200×800、中文深色 900×800，均为 2×。新版与原版右卡左侧分别是 x294、x59，卡片顶部 y78。服务已安装、停止和运行两种状态均复核。七列及两个运行操作保留，新版表头和行分隔约提前 1 pt。普通运行和停止不再显示额外状态底栏，桌面现有运行行仍保留停止、重启和按行操作。原版 CH-UI 图标像素包围盒在英文 x437–452.5、y100–115.5，新版约右 1.5 pt、上 0.5 pt，绿色由 #01cc74 改为共享 #01c569。原版运行夹具在第一行，新版英文实跑是第三行且含一个受管安装，不能按纵坐标逐条对齐。
- **CH2 版本。** Static 与官方发布页保留，Homebrew、MacPorts 未加入页面来源。Static y196 开始首行、每行 59 pt，原版 y197。UI4 从正常窗口安装了真实 `26.3.77.6-lts` 后，末行出现绿色已装勾及 Uninstall，正常 bridge 和 GUI 同时复核。原版截图的勾位于不同版本的首行，安装身份对齐可从实际版本判断。绿色勾横坐标由原版 x983–998 变为 x989–1004。
- **CH3 XML。** `config.xml` 和 `users.xml` 与原版逐页核对。编辑器左上角英文 (303,148.5)，中文 (68,148.5)，相同。右侧 inset 8 pt。原版编辑区下边 y701.5，新版 y702。底栏从 y710 至 y779，两者 69 pt，配置五个共用文件动作同序。原版 Monaco 与新版原生编辑器背景分别 #1e1e1e、#1c1c1c。原版 fixture XML、路径与运行版不同，首次默认画面以 `en-clickhouse-config-initial.png` 对照。换成真实文件、滚动和光标变化不作为布局差异。
- **CH3 日志。** 同样的 8 pt inset、x303/x68、y148.5 和 69 pt 底栏，保留打开、刷新、清空三个动作。原版英文三个按钮左缘 x315 / 379 / 443，宽 52 pt。UI4 为 x315 / 375 / 435、48 pt，从 y729 开始。UI6 将日志按钮统一修正为 52 pt，真实三按钮边缘英文与原版 x315 / 379 / 443 对齐，中文 x80 / 144 / 208 对齐，仍处于 69 pt 底栏。最新 UI6 无面板启动的普通全套共 24 步通过。日志卡面深色为原版 #282b3d 和新版共享 #242635。原版服务器和启动日志是短模拟文本，新版窗口显示实际服务日志；两者文字密度、换行及 minimap 内容不可直接逐像素对比。UI4 六路入口均成功进入，共 25 个窗口步骤通过。[UI6 日志](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-ui6.log)
- **CH1、CH5 特殊状态。** UI5 共 28 个步骤通过。未安装时正常入口落到仅含 Static 的版本页，进入空服务表仍保留七列。原版空表提示 No Data，新版共享提示附 Browse versions。英文真实占用端口 3488 时出现可关闭错误，释放后再次点 CH-UI，轮询回环得到 HTTP 200。原版错误通知位于上方，新版使用右下共享通知。面板从未启动时的 No Logs 与三个禁用工具两端一致。主审单独使用 CUA 观察到预期回环地址的 CH-UI 浏览器标签。后端认证与桌面打开浏览器分别验证。面板启动后的日志可能出现一次性设置码，未纳入图包。[UI5 日志](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-ui5.log)

## 真机与桥接

- **CH2 真实发行件。** ClickHouse `26.3.77.6-lts` 官方 macOS arm64 裸二进制在线转移 170,941,781 B，SHA-256 `3e7aad1eb247b637646bc0ee7f1ea5e250942bd498319fd0f01f235255394738`，实际执行 `clickhouse --version` 后发布。缓存流程零资产转移并通过同一发布摘要。配置、数据和包目录互相独立。运行中卸载专项用错误收据先拒绝并保持活 PID，再用当前有效收据停止服务并删除安装树，缓存、XML 数据和数据目录的测试文件均保留。[在线日志](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-online.log) · [运行中卸载](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-active-removal.log)
- **CH4 双引擎。** 隔离运行 `26.3.77.6-lts` 和 `26.11.19.9-stable`。AppKit 使用第一版创建 MergeTree 并写入，使用第二版及应用重新打开后读回相同记录。后端真进程测试验证保留第一次运行的 PID 和记录，直至修复被占端口完成切换。启动服务由正常 HTTP `/ping` 和两个回环端口的进程归属控制。业务 SQL 断言实际使用原生 ClickHouse client，经 TCP；原版启动 XML 的 HTTP 查询另有参考，不能作为新版主动 SQL 用例。[AppKit](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-ui4.log) · [后端](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-live.log)
- **CH5 面板认证。** 真 CH-UI v2.35.0 官方包在临时目录使用缓存、私有 YAML 和 SQLite，从监听端口发现名为 FlyEnv ClickHouse 的连接。错误的 ClickHouse 口令收到 HTTP 401，正确口令拿到会话后探测 session 为已认证。切换数据库后旧 PID 停止，端口 3488 关闭。CH-UI 选取 `desktop --host 127.0.0.1 --no-browser`，后端在发布回环 URL 前查验自有 IPv4 监听。本轮认证为真实 HTTP API 请求，没有完成浏览器登录的视觉复查。外部下载项遵循其上游 Community、Pro 的许可证边界。[认证日志](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-auth.log)
- **CH6。** 新版普通桥接和架构契约过关，原版通用 MCP 入口会查询安装/服务/文档。原版没有专用 SQL MCP 页，宿主联验归 W8。[桥接日志](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-wire2.log)

## 留待关闭或单独验收

- **CH4 晚期失败恢复缺口。** 已证实原实例在停机前的端口预检失败时仍运行。当前 `service.rs` 通过预检后关闭原实例和它的 CH-UI，再启动候选。若候选实际执行失败、文件在停机间隙被替换或端口在预检后被抢，当前未恢复旧实例。原版固定提交也在停止旧版本后启动候选，并在失败时返回异常。已验结论为预检保留原 PID。源码中候选启动异常走停止与错误发布路径，晚期失败未在此轮触发。跨版本晚期失败回滚和数据回滚仍未完成。面板占用错误后的重试属于独立状态。
- CH2 真包从缓存和在线安装与活实例卸载均已执行；发布过程中断、缓存损坏、真实 Homebrew/MacPorts 包发现和外部安装卸载保护组合仍需按专项证据记录。CH3 日志六路达到正常前端，未声称实点清空系统日志、跨出私有配置目录写入、或原版文件选择器均已验收。Intel Mac 实机未测。


复核收录由 `dotnet_review` 完成，产品正常页快照、运行命令与散列见 [macOS 证据](../evidence/macos/clickhouse.md)。60 点空表内容区已复拍。后续用原版主窗口同一语言加载器和 ElConfigProvider 复验英文 `No Data`、中文 `暂无数据`，并从普通 AppKit 窗口复跑确认。

## 单目标增量后审

独立 reviewer `/root/post` 根据生产变更至 873289da、专项验证至 65ba3fa6、原版与实窗对照及[实测](../evidence/macos/clickhouse/delta/README.md)批准 CH1 8/8、CH2 9/9、CH3 6/6、CH4 6/6、CH5 2/2、CH6 2/2 和 11 组排除。首次核对保留 CH2 卸载实窗缺口。GitHub 配额恢复后补审发布、二级返回取消、确认和列表回刷，同时核实登录环境、面板重开目录和桥接错误码，33/33 通过。

首轮 CH4 的晚期失败已实际触发，修正后可手动重启并读回数据。原版没有自动降级，目录身份保护限模块生命周期。CH2 无系统包管理页，验证发现和受管来源，未实装系统包。CH3 仅操作隔离配置和日志。CH5 认证沿用 2.35.0，未强制制造面板停止失败。批准限 macOS arm64 开发宿主。Intel、发行包和跨机目录替换识别未验。

### 逐项结论

core.entry CH1.core.entry direct 首次点开服务，未点选行，26.11.19.9 排首，未预建数据目录。

core.failure CH4.core.failure 历史未覆盖的晚期失败实测退出 232，释放端口后修正并读回 26。

core.scope CH1.core.scope App.tsx 独立根禁止重建，沿用 Qdrant 的公共七列表、Static 和顶部消息，未增加登记入口。

ui.frame CH1.ui.frame Vue 与 AppKit 同两条真实路径，800 折叠、1200 和 1440 展开，滚动后固定两列，详情可返回。

ui.controls CH1.ui.controls 空服务显示 No Data 或暂无数据，实窗两行停止时无面板，运行时出现绿色图标，备注键盘提交 analytics。

ui.extras CH1.ui.extras 服务、版本、配置、日志同序，版本仅 Static 和官网，运行行停止及重启，无额外常驻状态底栏。

files.write CH3.files.write files 在另一目录读回 config-custom.xml，字节等于 Input.xml，点击保存前 config.xml 不变。

files.collision CH3.files.collision config_exchange 对普通同名目标写入两次读回 second，拒绝受管路径、文件链接和父目录别名，源仍为 preserve。

panels.native CH3.panels.native 打开和保存面板各取消两次，原件不变。Finder 选中 config.xml 与 server.log，原生打开和另存成功，重开各自停在输入目录与 ClickHouse-Export。

service.direct CH4.service.direct existing 正式行启动独立副本，正常 sidebar-exit 退出后 8123 与 9000 均关闭。

service.transition CH4.service.transition 延迟三秒时两行都禁用，切日志返回只启动一次，实际引擎 26.11.19.9。InstalledRows 仅活动行显示忙态，Installed 拒绝重复指令及旧状态，实窗失败后同页重试成功。

service.consumers CH6.service.consumers 侧栏读回 419，启动组选 LTS 不改变 stable 偏好，托盘停服，MCP 失败无 PID、重启换 PID。

messages.error CH1.messages.error error 用真实监听占住 8123，英文提示单条居中 y16，旧 notice-close 为零，无弹层副本。

messages.lifetime CH5.messages.lifetime 操作错误手动关闭和再次自动消失，面板占用 3488 重试成功，意外退出独立提示 4 秒后不重弹。

database.empty CH4.database.empty 空根首次行启动生成双 XML 和可写库，客户端成功建立 MergeTree 并写入 419。

database.existing CH4.database.existing clickhouse local 在应用以外写入 714，复制后启动与行内重启均读回 714，无原版登记弹窗。

database.guard CH4.database.guard 改名后开配置未重建 data，替换真目录只保留 precious，软链目标未写，恢复后读回 714。

installations.first CH1.installations.first 空偏好自动选首版，失效路径被校正，直接访问配置和日志，既有指定版本与无安装走各自首屏。

installations.coexist CH2.installations.coexist 两个真实程序 26.11.19.9 与 26.3.77.6 共存，非零退出即使有匹配横幅也不能成为可用项。

installations.path CH2.installations.path commands 实写私有 PATH 标记指向 stable 目录，chlocal --version 报 26.11.19.9，全新 zsh 登录实际解析 stable 与 chlocal，宿主未预注入路径。

installations.rows CH1.installations.rows 800 宽横滚 Alias 移动超过 20 点，Service 和 Action 偏差小于 2 点，警告行无可用启动操作。

versions.catalog CH2.versions.catalog 实时目录 6 行从 26.12.3.7-stable 到 26.3.82.2-lts，逐条校验架构 URL 和数值顺序，缓存读回一致。另用 120 行夹具滚到底。

versions.change CH2.versions.change 坏缓存被丢弃，下载 170941781 字节，运行中拒绝伪收据，正确卸载保留配置、缓存及数据。实窗返回取消后程序仍在，Force Delete 后回到 Install，程序移除，缓存仍在。

static.initial CH2.static.initial 实窗首帧下载中 0 B，轨道无蓝色填充，StaticVersions 另验未知总长收到 1.0 KiB。

static.partial CH2.static.partial GitHub 真传输 2% 对应轨道 412 px 的蓝色 7 px，完成态另由真实发布和 StaticVersions 覆盖。

static.cancel CH2.static.cancel 下载中切服务返回再取消，未发布程序；真实损坏缓存恢复与公共取消重试分开验证。

config.persist CH3.config.persist 旧 users 及默认副本精确升级，定制注释保留，旧修订拒写，原生导入、保存、恢复默认逐次读盘。

config.effective CH3.config.effective 自定义 HTTP 54120、TCP 54121 生效，停启间更改任一 XML 返回 conflict，替代用户源被拒。

logs.rotate CH3.logs.rotate 轮转后刷新显示 rotated-日志，取消保留，确认只清空新文件，旧游标拒清，旧日志字节未变。

tasks.owner CH5.tasks.owner CH-UI 跨标签返回收到端口错误，释放重试 HTTP 200，停止数据库后面板端口关闭。

tasks.partial CH2.tasks.partial StaticController 发布后刷新失败仍保留 installed，重入不重放成功副作用，迟到取消不覆盖失败。

cache.restart CH2.cache.restart 三次独立进程重复枚举，软链去重，探测计数 [1,1,1]、[1,1,2]、[2,1,3]，仅替换项和失败项重试。

wire.contract CH6.wire.contract 旧 status 与标准结果一致，额外 port 返回 argument，停止态 openPanel 返回 service，拒绝越界配置，shutdown 后拒绝新请求。

tool N/A 数据库组直接导航，没有工具箱入口。

interaction N/A 没有取色或嵌套工具面板，删除二级确认计入版本变更。

dynamic N/A 固定表格和原生编辑器，无内容尺寸驱动的工具结果占位。

batch N/A 配置一次只处理一个 XML，不做批量文件转换。

packages N/A 原版显式关闭 Brew 和 Port 安装页，发现已有项计入 installations。

upgrade N/A 只有 Static 和官网，不管理配方升级。

sql N/A 无 MySQL 类配置节、维护账号或备份恢复页面，真实 SQL 计入数据库工作流。

project N/A 没有项目列表或脚本执行入口。

dependency N/A 单一裸程序，CH-UI 按需安装，不由另一模块选择解释器。

drawer N/A 原版从工具栏外开 CH-UI，无嵌入式管理抽屉。

terminal N/A 无内嵌 PTY 会话，版本探测与服务由 Rust 进程执行。


## 9b6fae8d 共享静态表探针复核

post-static-consumer-independent 依据补记的影响计划，逐项比对 c39c72df、acbbfddc 起点和 3cca3746 冻结的双向断言。登记实现未改，CLOSED 证据引用、版本及文件内容与冻结记录一致，仅沿用下述已测路径。

CH1 核首次进入、版本排序和未预建数据目录。CH2 核坏缓存恢复、跨页取消未发布、卸载仅移除程序。CH3 核定制配置和日志轮转后的清空边界。CH4 核正常退出释放两端口及目录保护。CH5 核面板占用重试和消息不重播。CH6 核组启停、托盘、MCP 与参数拒绝。未据此认定原版 clickhouse-版本 目录可以直接卸载。

本模块仍由 Packages::catalog 读取私有收据。installed 为真须有受管快照，卸载继续按原路径和身份核验。原版目录兼容分支未对本模块启用。核实本模块 StaticVersions 两例通过及回执摘要，外部行不再显示 Unmanaged 且卸载禁用。该探针不代表本轮重跑模块业务。

PARITY module.clickhouse CH1 post-static-consumer-independent APPROVED 62e6599966906e87c2291b8c9c76b3f01df661dd0735cbfcb3078f955b42ae1d

PARITY module.clickhouse CH2 post-static-consumer-independent APPROVED fe784d0cd7a7bfd7b8181de93f8a268ced71cc02eb6bd5b251469f5a2e673fbd

PARITY module.clickhouse CH3 post-static-consumer-independent APPROVED 9c7c23d25cc1e5fbb94c117fdcb7fffd4b8291669d1d2480c7f40de2880d25a5

PARITY module.clickhouse CH4 post-static-consumer-independent APPROVED f74f2053b45d51319d21edadda13e979ea84709a9d2b5e2e69b7bba09a7ff0c5

PARITY module.clickhouse CH5 post-static-consumer-independent APPROVED ac8fb3ef59fc359acf9fc60d59fa6a4fdc9763eef7cbcb9bd804d089b019acc9

PARITY module.clickhouse CH6 post-static-consumer-independent APPROVED aa9d555d701986383141c302a9a72f59a80ba397b5f14c5e6d3d3281ece8a65f

补核 ConfigScrollbar 回执与当前探针摘要一致。共享探针使用 ClickHouse 实窗，短文、滚动和返回三帧滑块底缘距窗口底部均为 100.0 pt。此结果仅用于公共编辑器滚动条。

## FrankenPHP 共享实现增量复核

7315700b 至 a826c4f0 的[独立影响审查](frankenphp-service-post.md)由 `/root/post` 完成。仅更新该表列明的既有行为摘要，保留原审查角色和证据。没有对这些目标重新迁移或扩大验收范围。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。

## Tomcat 共享文件 L1 影响复核 · 2026-12-24

本次复核由 /root/post（tomcat-independent-post）独立完成。PARITY 行中的原 reviewer 标识保留历史归属，本次增量结论由本段复核人负责。按[复核范围](tomcat-post.md)仅更新下列既有行为的摘要，未扩大原验收。

- CH1。a11ac8c9、873289da。Composition.ts 新增的站点页面工厂只供 Hosts 调用。ClickHouse 首次扫描、排序、入口和建目录条件未改。首行版本与未预建目录的原证据仍有效。
