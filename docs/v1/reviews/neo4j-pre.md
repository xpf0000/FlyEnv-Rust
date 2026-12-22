# Neo4j 原版独立前审

固定相邻仓库 `../FlyEnv`，`c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，工作树干净。调查在未读 Rust 迁移主清单时进行，目标是 macOS。本轮已查源码、现存和历史回归，以及小体积实时发行元数据。归档本体、Oracle 或其他供应商 JDK、真实服务和浏览器登录都尚未执行。

## 模块、界面与正常消费者

- `render/components/Neo4j/Module.ts` 为数据库组、排序 52、启用 service 和 tray。侧栏 `aside.vue` 以 30×30 装载同 SVG，每边 padding 5，运行态着色；可见时共享 ServiceSwitch，禁用状态及提示出自 `AsideSetup('neo4j')`。挂载时启动 JDK 绑定 watcher，先注册通用 start/stop ext 参数构造器，卸载时结束其 watcher。应用的组控、状态、托盘、退出继续走公共模块条目及 fork 调度。模块默认独占运行一个数据库实例，数据仍按安装路径独立。
- `Index.vue:1–70` 外层是 `soft-index-panel main-right-panel`，`el-radio-group.mt-3` 紧接 `main-block`，以互斥分支挂载 Service、Version Manager、Config、Log。无当前版本时公共 `checkVersion()` 进 Version。共享 SCSS 中 main-block padding 20/8/20/0，卡头 padding 14/12，配置/日志编辑卡体 padding 8。继续核对同主题、语言及 viewport 的实际组件，图用于验收。
- Service 沿用 `ServiceManager/index.vue`。八列源码顺序为版本、路径、备注、Java、Env、别名、服务、操作。Java 插槽在备注后，固定宽 160、居中，行内 `flex items-center justify-center gap-2 w-full`。版本策略无支持主版时显示红色 `Unsupported Neo4j version`（text-xs）。有兼容 Java 才显示 small 下拉（140，`Select Java`），按钮候选显示 `Java <major> · <实际 JDK home>`，以 home 为 value。行启动、停止等运行态锁住选档，从 handler 也拒绝变更。无兼容 Java 时显示警告链接 `Install compatible Java`，只导航 `/java`。源文案这三项是英文常量，在中文原版仍为英文。共享表保留自定义扫描目录、刷新、选版本、路径、备注、PATH、别名、逐行启动停止重启和操作菜单。
- `tool-left` 浏览器入口在目录按钮后，首个 running 行出现才显示。绿色 #01cc74，图标 20×20，等待时 loading 图标并禁用。挂页外 controller 单例与终态 off 保留重复点击抑制。以已运行行通过敏感 IPC 调 `portinfo`，略过 code 200；终态 HTTP → 行的 neo4jHttpPort → 7474，开 `http://127.0.0.1:<port>` 后 finally 复位。原版会回退而没有读取就绪或端口归属，迁移只应外开确认属于当次实例且 HTTP 启用的回环端口。确认自定义端口、无运行入口、切页等待、重复点、失效 PID、另一个进程占端口及外开失败。没有 CH-UI 式伴随面板。
- 版本仅 Static、无 Homebrew/MacPorts/Sdkman 选择页，官网 URL 为 [Neo4j Deployment Center](https://neo4j.com/deployment-center/)。Config 直接承接公共 Conf 编辑器与 footer，单文件 INI，无卡头选择器，无公共命令 tab，保留文档链接 [Neo4j Configuration](https://neo4j.com/docs/operations-manual/current/configuration/)。选版变化先发布确定的实例路径，再调用 `initConfig`，跳过 code 200。终态成功后处理 string 和对象路径表示，`nextTick` 后刷新编辑器。无选中清空路径。共享 Conf 真保存按选中的正在运行实例做带代次的 800ms 重启，`show-commond=false` 只影响视图。fork 初始化只写 `neo4j.conf`，不会创建 `.default`，所以原版默认按钮在没有对应文件时真实禁用。不要从其他模块复制一个凭空启用的按钮。
- Logs 为 .module-config > el-card + header 单选 + LogVM 按路径 key + footer。初始与选版切换立即用实例目录拼出 `neo4j/debug/start-out/start-error`，然后等 `getLogFiles` 成功数组替换。稳定顺序为 `start-out`、`start-error`、`neo4j.log`、`debug.log`，路径分别在实例 logs 下；若 fallback 首个路径仍在新数组中，选中仍留 `neo4j.log`（按钮标签变化），不是按新第一项重新选。切实例导致旧路径失效才回第一有效项。原版 async watcher 没做代次，迁移需避免 A 的迟到结果在 B 出现。没有选中时无选择项，公共空日志与禁用工具。开文件、刷新、清空以及空与不存在分别验证。
- 固定版的 MCP lifecycle、queryable、installable、database 白名单及实际 resolver 均无 Neo4j。没有专用查询工具、数据库管理 UI、浏览器凭据桥或账户授权页。FlyEnv 正常服务/版本/配置用通用入口，无 Neo4j 特有的付费限制。历史曾有初始密码弹窗与 `set-initial-password`，`175e00e3` 已有意删除；保持上游默认认证机制，首次登录与修改密码由 Neo4j Browser 或用户授权的原生命令完成，不保存初始密码、在日志记录额外凭据、关闭 auth 或增加应用表单。[Neo4j 认证与权限](https://neo4j.com/docs/operations-manual/current/authentication-authorization/) · [浏览器入口和首次登录](https://neo4j.com/docs/operations-manual/current/docker/accessing-neo4j/)

## 发行、扫描与 Java

- 原版 `Base._fetchOnlineVersion('neo4j')` 发送 mac/arm 或 mac/x86 POST 到 `https://api.one-env.com/api/version/fetch`，30s 上限，传应用代理。实际 arm 与 x86 均返回相同范围的 74 行，首尾为 2026.11.0 与 5.23.0，URL 均为 `https://dist.neo4j.org/neo4j-community-<version>-unix.tar.gz`，含 5.26 LTS 和 2025/2026 日历版。同源官方 HTTPS `.sha256` 是纯 64 hex，`.sha256sum` 返回 404。已请求 5.26.35 与 2026.11.0 摘要并用 HEAD 核实归档可达，分别为 139818853 和 257335950 字节，两个发行件共用 macOS Unix Java 归档命名，不需要构建。包验证应绑定 Community/受支持版本/官方固定 origin、完整摘要、根布局和实际运行库。选择包上限须超过已见的 257335950 字节。接受原版范围而非只认 Calendar 或只认 LTS。上游 Community GPLv3，保留按需下载边界。核对发布产物仍只携 FlyEnv，不搭载上游归档和系统 JDK。[macOS 上游安装](https://neo4j.com/docs/operations-manual/current/installation/osx/) · [上游许可](https://neo4j.com/open-source-project/)
- 原版 Tgz 缓存在 `Cache/neo4j-<version>.tar.gz`，落到 `AppDir/neo4j/<version>/bin/neo4j`，同时保留该发行的 `bin/neo4j-admin`、`lib`、`conf` 和许可证。若根不直接含 bin，展平一层；macOS 给 Neo4j launcher 0755 并处理 xattr。原版直接删同目标后解包且界面只以 bin 存在判安装。新版用私有 staging、签发摘要/清单、验证可用后二段提交，保护已有树，在取消、坏缓存、未知包和更新/卸载时复验身份。安装归档与运行 Java 要分开初始化；没有匹配 JDK 也要呈现真实发现、版本和 Java 引导，禁止把已可安装误报成安装失败。
- `Version/index.ts` 扫描消费者调 Neo4j `allInstalledVersions`；共享 `versionLocalFetch(setup.neo4j.dirs,'neo4j','neo4j')` 的常规 PATH/应用目录、Homebrew、MacPorts 和自定义目录仍用于找既有软件，软件源 UI 仍只有 Static。真实 `<bin> version` 的 `Neo4j (version) x.y.z` 或相关输出走 TaskQueue/版本缓存。版本必须三个数字段且至少 5.23.0。探测出的旧版本带版本与 unsupported 错误，enable=false，不能混成未安装。
- `shared/neo4j-policy.ts`、renderer 和 fork 共用政策。5.23–5.26 支持 Java 17、21；2025.01–09 只支持 21；2025.10 起支持 21、25，均推荐 21。政策下拉展示按主版本、补丁倒序，再按路径；自动绑定按原 JDK 扫描顺序优先推荐 21，不能等同下拉首项。macOS Java 运行目录采用已有 Java 模块候选（JDK 的 `Contents/Home`），show/hide Neo4j watcher 对稳定候选做 reconcile。独立持久化 key `flyenv-neo4j-java-bindings` keyed by 规范化 Neo4j bin，值是 javaHome/主版。读取时禁止渲染副作用；init 完成且 Neo4j 列表已 fetched 后，再串行清除已真实移除的 bin 绑定、为未绑定的 bin 补建议。临时扫描失败或 Java 消失不可抹去已有绑定，启动时重新验证而不偷偷换；停机不依赖 Java。手动选择必须来自实测合法候选，保存前再次确认相应实例仍停机。Java 已装候选能用于服务，获取新 Java 通过已有 Java 模块，禁止第三方编译。[上游兼容表](https://neo4j.com/docs/operations-manual/current/installation/requirements/)
- 发行目录探测需特别处理无 shell PATH，及不同 launcher 版命令行为。启动先用绝对 JDK `bin/java -version` 重新读实际输出（stdout/stderr），不能信 renderer 声明的 javaMajor。无 Java/不匹配/旧 Neo4j 在 spawn 前明确报错。建议对新版“先验证目标、再停止旧实例”保留 V1 已证实的安全性，固定原版公共 start ext 实际是在尝试 stop 旧实例之后才读取绑定。

## 服务、实例数据和删除

- 实例身份取规范化绝对安装根（优先安装项 path，回退 bin 的上两层）的 SHA256 前 16 位，`Neo4jDir/instances/<id>`。同版本不同安装路径需有不同 PID、配置、数据和日志。默认 `NEO4J_HOME` 为发行根，`NEO4J_CONF` 为私有 conf，`NEO4J_PID_FILE` 指私有实例，配置初始化从发行自带文件复制，无文件时用注释种子，仅补 data、logs、import、plugins 四种缺失规则，保留手写的活动设置。历史包含等号空白、CRLF 和 Java properties 的目录转义。迁移不能让未经确认的 renderer 路径指向宿主；真正复制旧数据、保留手写外部路径及同路径升级的边界须单独验证。
- macOS 启动使用绝对 `bin/neo4j console` 前台，无 shell 拼接/无人后台提权，`cwd=发行根`；`JAVA_HOME` 指已闭合验证的 JDK，PATH 顺序 JDK bin、Neo4j bin、同步 PATH、系统目录（无壳启动仍有 dirname/uname），加上述实例参量。共享近 3s 启动等待后用 exact PID 命令与实际子树，最多每 0.5s × 60 等 `--home-dir` 和 `--config-dir` 完整匹配，PID 丢失或命令变化立即失败。原版不做 Bolt/HTTP 握手，迁移需要验证真实 owned listener 与 Cypher 可用；区分等待认证和启动失败。正常默认 HTTP 7474、HTTPS 7473、Bolt 7687 是解析 fallback，HTTPS 默认是否启用以真实配置判断。发布就绪需同时证明进程、监听、持久数据库，不能由任一端口占用替代。
- 停止不再执行 `neo4j stop` 或要求有效 JDK。先读取候选登记，从新鲜/短时共享进程表以准确安装根及 Java server 的完整 home/config 参数验证，可恢复已退出 launcher 的准确树；无可读身份的候选不授权，PPID 祖先按创建顺序验证，邻近名称、参数子串、复用 PID、同名外部进程均不能混入。仅对实际实例的 TERM 效果等候，保留原授权列表，即使父退出也继续等到 worker 真实退出。原版上限 120 秒，额外复查 30×500ms；迟到/失败保留登记并允许重试，仅确认退出后按值清理实例、通用和当前磁盘 PID，勿误清新登记。退出回放只携实例身份，不保存启动认证资料。
- Service 操作 Delete 与 Static uninstall 共用 `delDialog`。非受管只提供手工目录入口。硬删除只有 managed directory身份匹配、确切 `Force Delete`、目标版本实际停止且主进程复验同一安装目录后才删。失败保留准确状态；安装处于 AppDir，数据库在另一个 Neo4jDir 下，无连带删库。绑定和备注清理在删除成功后刷新；并发刷新失败不能让删除回放。校验第三方目录、受管 symlink 以及卸载混入另一个等版本实例的保护。
- 条件可复现的实机验证最少两套 Neo4j/两套 JDK：例如 5.26.35 + 已有 JDK 21，2026.11.0 + 21／25。使用隔离 profile 与自定义空闲回环端口，不碰系统网络、JDK 或旧数据库。做初次认证、写入并查询唯一 marker、重开保持数据，同版本不同 bin 根分隔、切换独立实例、外部占端口不换错版本、JDK 变更后实际拒绝但仍能停止、延迟终止大于 10s、超时保留与重试、卸载只删除包。候选下载本轮没有执行。机器上只读发现已有 Oracle 21、受管 OpenJDK 21/25 与 Homebrew openjdk@25 目录，后续选现有即可。

## 历史回归与隔离复拍

- 固定版本现存 `scripts/neo4j-startup-test.ts`（`d6feaa21`、`1e1782a4`）涵盖精确参数、实例遗漏、同名不可读/误匹配、遗失或更换命令的 PID、完整父子树与重试；`neo4j-stop-test.ts`（`1e1782a4`）实际夹具为延迟父进程 11s、worker 更晚，预期总等待 ≥12s、正常快退、超时保留登记及两个仍活的进程，独立清理夹具。
- `885e2c2b^` 已删的 `neo4j-module-contract-test.ts`、`neo4j-policy-test.ts`、`neo4j-renderer-test.ts`、`neo4j-service-lifecycle-test.ts` 已读。覆盖版本下限、补丁/日历排序、Java 断点、路径哈希、配置保留、HTTP/Bolt 端口、纯渲染读取、独立序列化存储、自动补 Java、watch 回收、通用扩展参数、打包无 PATH、历史明确禁止初始密码。历史 renderer 字面断言为 220，后续 `1b99fa25` 改 160 和 140，不能照搬旧尺寸。
- 要复查的决策出处包括 `175e00e3`（删除 FlyEnv 侧初始密码并收回生命周期到通用项）、`d8637483`、`aa8d39e0`、`ea86d70e`、`43eb89c4`、`9633fd49`（纯读、持久化及 watcher）、`e85318a1`（复用公共配置页，故无选择卡头）、`28196533`（exact 启动和停止树，保留目录设置）、`8ca57de9`（打包 PATH）、`f84aed13` 与 `1a276797`（通用过程树与短缓存、退出确认），`3bcbd2c6`（统一 Java 绑定无效时的本地提示）。
- 最小原版实拍复用 `tests/parity/original-renderer/clickhouse-probe.py` 隔离宿主。真实 Neo4j Vue/共享控件/CSS、实际 `store.ts` / `controller.ts`，只 mock 系统/IPC/用户数据。英文 1200×800 浅色，中文 900×800 深色，沿用原版侧栏 280/45 点占位。每语言至少：空安装默认 Static 与空 Service、三类 Java 行（两个可用/无兼容/不支持）、实际下拉排序和变更、行启动锁、运行与浏览器开中/恢复、单配置（有选中及无选中）、四路日志（包含空与缺文件）及 Static。另记录绑定持久化、启动参数、切换标签期间的外开状态、实际成功后的四路顺序和回落选择、标准文档链接。若一个简单定宽窗口中有表列布置或横滚，不能用较宽画面假定窄窗，也不测试小于原版最小尺寸。

盲审交付后才交换主清单。独立 reviewer `rust_projects` 核对 NEO1、NEO2、NEO3、NEO4、NEO5 和 NEO6 后批准进入实现，补充候选已选绑定、不依赖 JDK 停止、日志按路径保留选中、真实旧进程迟退和受管卸载身份复查。[模块清单](../modules/neo4j.md) · [原版实跑 32 图](../evidence/macos/original/neo4j/README.md) · [官方程序复跑](../evidence/macos/neo4j-upstream.md)

## 单目标增量前审

原版仍固定为 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。独立 reviewer `/root/review` 在未看主清单时沿原版 Version/index、Neo4j/index、store、ASide 和 Aside/Index 提出 D1 外部探测、D2 旧实例键与手选 Java、D3 组与托盘、D4 冷安装及 D5 四页。核对 NEO1–6 后同意进入增量实现。154c7d1e、f84aed13 涉及退出，885e2c2b 删除前在 043533fa 保留 neo4j-policy、module-contract、renderer、service-lifecycle、startup 等断言。旧测试只读核对，未作为新版通过证据。

- D1、D4 通过受管包、双外部路径与独立进程补测。发现阶段只读 JAR，启动时才执行并缓存 launcher。官方摘要仍由发布方提供。
- D2 确认旧绑定由 localForage 独立解包，常规偏好没有该键。保留手选和启动复验，不隐式读用户存储。旧库只在离线副本内改路径。追加前审指出阅读文档会重建 data，采用模块生命周期内默认目录身份检查。外部自定义目录的解释留给发行件。
- D3 启动组指定 bin 和页面偏好分开验证。Java 选择不作为停止条件，保留已有有主进程控制。
- D5 原版 ServiceManager/setup.ts、ModuleInstalledItem.ts、core/ASide.ts 经 MessageError 在窗口显示。新仓旧通知与底栏可能重复。追加审查同意沿用 ClickHouse 的 onError 通路，意外退出属于增强。应覆盖同代去重、启动组先刷新、正常停止和真实端口占用。140 点是原 Vue 类，实际 wrapper 134 点。
- D5 增量复核。原版 Conf/setup 传当前文件，新版 read() 接受默认文件，但 reveal 调 read_target("") 被拒。仅为该配置传 config。原版 ServiceManager/index.vue 固定右列。960 展开时两行 Java 触发器各侵入约 75 点。独立前审建议只裁剪触发区，保留列宽、横滚及弹出层。另有 Kafka 同类列，保持其原渲染分支。
