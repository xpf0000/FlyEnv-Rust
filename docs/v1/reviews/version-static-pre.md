# 公共 Static 版本表前置评审

独立调查原版 c39c72d、新版 b65459a 和本地参考图 1796914262 / 1796914244。评审范围为静态表的公共列、行操作、安装和进度显示。下列是源码与历史调查所得的实施前断言。真实点击、剪贴板读取、窗口复拍及相应测试执行均待实施后复核。

1. **列与滚动**。原版 VersionManager/static/index.vue 用自动量取尺寸的虚拟表，表头和行各 59 CSS px。依次为 Library、无标题进度列、Version、Installed、Action。名称与进度各占弹性空间，版本 200，后两列各 120 且居中。名称左留白 24、链接图标 18。长版本省略并可查看全值。首屏默认没有搜索框或裸 URL 列。窄窗仍须能触及操作，长列表滚动维持稳定行身份。
2. **复制与呈现**。Nginx 的名称由原版 src/fork/module/Nginx/index.ts 的 fetchAllOnlineVersion 赋值为 Nginx-加完整版本，公共表消费模块提供的名称。Library 的 600 ms tooltip 与点击复制取同一 fetchCommand；默认 ModuleStaticItem.fetchCommand 返回 URL 原文，复制成功提示。外部官网由表头单独打开。完整值、各行名称、实际写入系统剪贴板和反馈分别验收。
3. **安装判定和动作**。原版目录分别以归档存在和平台目标 bin 存在设置 downloaded 与 installed，Rust 目录读取真实文件状态。已装显示勾、Uninstall；未装状态留空、Install。使用正确颜色并提供可访问名称。下发对象对应选中行，卸载必须保留既有确认窗口；取消不触及磁盘。原版 downing 或禁用行不可重复触发，version 缺失时隐藏操作外观。共享组件必须能表达业务行的禁用及注入动作，实际准入由 provider 决定。
4. **进度与重新进入**。只在目标行显示进度，下载传输、校验和发布分开，字节满额不能提前打安装勾。保留真实取消、重试和失败反馈；同一时刻若原生后端只支持一项任务，按既有后端能力禁用冲突动作并保持其余行的数据可读。刷新目录、切页再回来或订阅迟到都不能串到另一行。任务离开目录可见区时仍需能找到取消、失败和重试入口。完成后协调静态目录与已安装列表；目录刷新失败不能将已发布安装回滚为未发生。
5. **行身份、顺序与异常**。原版 src/render/core/Module/Module.ts 以 url/version/bin 匹配复用行和下载中的实例，批量插入新行。VersionManager/static/setup.ts 依据渠道过滤，按规整后的版本降序展示。历史 af13db35 修复超过三段的 .NET 版本导致整表异常，保留原始长字符串显示与 tooltip。手动刷新区分加载中、确实为空与失败（新版允许重试）；自定义 items 的顺序与操作归调用方，参考 e6968f85、8f704f1b 及 plugins/mysql-cluster/tests/versionPanels.test.ts 的目标身份匹配。
6. **测试证据边界**。新版 tests/architecture/StaticControllerProbe.tsx 的 one/two 夹具覆盖离页继续、重复动作、校验未发布、晚到取消、成功后局部刷新失败、捕获不可变卸载目标和订阅回收。它没有挂载生产表格。后置检查需让真实 VersionManager 消费至少一已装、一未装、一个长版本的数据；触发复制、拒绝和确认卸载、下载后更新进度、取消与重试，核对勾选、禁用、进度所属行及可访问名称。真实隔离目录的生产目录读取和原生窗口同状态复拍另记。此评审不覆盖包管理器源页。

记录关联：行为 `version.static-table`，独立 reviewer `visual`。结论限于本文实际核对的范围。

## module.nginx 静态表直接消费增量复核

pre-nginx-independent 复核 version.static-table。保留前述 visual 的历史结论，本次只审查 Nginx 版本管理的静态来源。起点与 module.nginx-pre.md 相同，dirty 为三项已有修改及一项未跟踪任务书的起始内容 SHA-256。

固定原版 Nginx/Index.vue 启用静态源，fork/module/Nginx/index.ts 生成 Nginx-完整版本名称，以目标程序存在判定安装。VersionManager/static/setup.ts 排序，static/index.vue 第 17–18、105、129、145–191 行确认表头及行高 59、后列宽度 200/120/120、复制原 URL、目标行进度与忙时禁用。原版下行期间无取消操作。Rust 既有取消重试、未托管保护及残留清理仍按本文件历史范围核对，不以此次包源变更新增授权。

相对 def1b833，src/modules/Nginx/VersionProvider.ts 仅给 CatalogOperations 增加 macOS 的 portPresenceOnly。ManagerTable.tsx 仅在 port() 时消费。VersionManager/Index.tsx 对静态分支仍只传 provider.static，StaticController 的映射与 StaticTable.tsx 均未改。该共享文件的指纹变化不构成静态表语义变化。包源识别、归档请求和缓存发布分别由本目标其他行为审查。

- version.static-table.forward 在正式入口复验两版名称、降序、复制、进度所属行、安装勾和卸载目标。对照 tests/ui/verify-static-release.py 的实际产物及卸载取消结果。使用 --cache-only 时不含复制和下载取消证明。
- version.static-table.reverse 使用 tests/ui/StaticVersions.test.tsx 复核外部安装保护、同版本异 URL、100% 尚未发布与失败重试，另在正式入口确认切换来源后 MacPorts 的安装判定不替换静态收据或可执行文件状态，复制不启动包管理器。夹具结果不能替代正式入口。此次仅核源码、旧证据与测试断言，待后审确认实际运行。

PARITY {"target":"module.nginx","behavior":"version.static-table","platform":"macos","reviewer":"pre-nginx-independent","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/VersionManager/static/index.vue","expected":"静态表按版本降序显示 Nginx 名称、进度、版本、已安装和操作，名称复制该行下载地址，安装状态与进度、动作各自绑定目标行","scope":"仅 module.nginx 的静态版本表直接消费，核对 MacPorts 存在性标记不改变静态行呈现和操作","forward":"version.static-table.forward","reverse":"version.static-table.reverse","start":"def1b833c7ae00cd2cd6a108125ec22c2a5e0468","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"}}
