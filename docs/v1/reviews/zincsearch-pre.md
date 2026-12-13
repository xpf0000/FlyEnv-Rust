# ZincSearch 独立前置审查

范围为 macOS 内置 ZincSearch。原版固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，原版与共享工作树只读，先独立调查，未读取迁移主清单。外部取证来自原版目录接口、官方发行元数据、校验清单、版本源码和许可。盲审阶段未启动 ZincSearch、安装软件或构建第三方软件。

## 原版行为与迁移处置

| 行为 | 原版和处置 |
| --- | --- |
| 正常入口 | src/render/components/ZincSearch/Module.ts 注册 searchEngine，asideIndex 4，服务和托盘均启用，28 点图标内缩 4 点。aside.vue 使用 AsideSetup 的组控、状态、禁用原因和启停；切换开关不跳页。Index.vue 的 Service / Version / Configuration / Log / Error Log 是五个并列顶级页，两路日志没有子标签。src/render/core/Module.ts 的 checkVersion 在无选定版本时进 Version，已有选定版本首次进入 Service，已选页由共享 tab 状态保存。无安装可主动点 Service 查看七列和本地化空文案，可进入模块共享配置。 |
| 外部与受管发现 | src/fork/module/ZincSearch/index.ts:171–217 用 versionLocalFetch(..., zincsearch, zincsearch)、真实路径去重、TaskQueue 和共享版本缓存，执行二进制的 version 子命令，失败保留禁用行与原因，按版本排序。src/fork/util/Version.ts:354–438 扫 AppDir、用户扫描目录、标准前缀、PATH 和 Homebrew Cellar。Static 页没有包管理器来源的同时，外部已存在的包管理器安装仍是原版发现输入。保留原生既有缓存和可信二进制身份失效。两个相同版本只要 bin 不同仍是两安装。原版数字正则会把 1.0.0-beta3 截为 1.0.0，有证据适配保留完整预发行身份和日志键。旧版本引用无法唯一解析时应拒绝误选。 |
| 探测副作用 | 原版在每个 bin 所在目录提前写 .env 与 data，文件已存在才跳过，写入失败使候选禁用。上游 0.4.10 和 beta3 的 Go package 初始化在 main 的 version 分支之前创建再删除数据探针，0.4.10 还会读 cwd 的 .env，beta3 读 cwd 的 conf/zinc.toml。仅删 FlyEnv 显式写入仍会有副作用。适配为私有 cwd、显式私有 ZINC_DATA_PATH、直接 exec 固定 argv，绕开安装目录配置；只删除应用自有 probe 目录。实测外部包旁无新增 .env/data。 |
| Static 目录与安装 | Index.vue:23–31 只启 Static，发布页为官方 GitHub。固定原版的 Base::_fetchOnlineVersion POST api.one-env.com/api/version/fetch，键 app=zincsearch、os=mac、arch=arm 或 x86，超时 30 秒。每项映射版本目录、URL basename 缓存、downloaded 和 installed、显示名 ZincSearch-版本。共享 installSoft 下载或复用缓存，ZincSearch 后处理展平发布包单层、chmod 可执行、macOS xattr 修复。保留准确平台目录、进度、跨页、取消、失败可重试与只提交有效完整产物。缺 macOS 官方资产时无安装项，也没有构建 fallback。 |
| 受管卸载与共享操作 | src/render/core/Module/ModuleStaticItem.ts:38–73 已安装时进入共享 staticVersionDel，ServiceManager/delDialog.vue 两阶确认，实际受管目录才可强删，要求准确输入 Force Delete，停相应服务且复查路径/bin 身份后删除，刷新目录与状态。外部安装只定位，禁止跟随替换链接或删除用户目录。模块默认配置/数据不在版本包目录内，版本删除保留这些用户文件。共享 ServiceManager 提供备注、自定义目录、系统/应用环境、别名、选择项、启停重启与操作列。 ZincSearch 继承 store/brew.ts 的 isOnlyRunOne 默认；Module.ts:62–106 合并启动，切换先等旧版本成功停止，再改选定项，失败保留旧版本身份；ModuleInstalledItem.ts:160–238 等共享停止终态后才重启或清 PID。 |
| 配置 | Config.vue:1–47 直挂共享 Conf，单文件 INI，文件扩展 env，无 Common 和文件子标签，提供定位、保存、默认模板、导入导出、官方 Quickstart。共享路径 BaseDir/zincsearch/zincsearch.env；缺文件调用 fork initConfig，首次同时写 .default，已有内容不覆写。原版 env 逐行 trim、全行注释跳过、按首个等号拆分、去边缘引号、重复键最后一项生效，值允许含额外等号，未使用 shell source 或插值。适配与安全保存统一解析、原子写入并修复单侧缺失模板，避免覆盖用户文件，保障私有权限。覆盖空值、重复变量、引用、路径空格和有效性错误。 |
| 安全启动与数据 | fork index.ts:40–145 首次 template 的用户 admin、硬编码公开弱口令、模块 data、127.0.0.1:4080、info。空 credentials/data/port 另作 fallback，缺 address 原版没有重新补回环，落到上游通配监听。适配为缺省及空地址明确安全回环，首次私有强口令或显式用户配置、在原有配置入口可获取和编辑；没有日志转储秘密，模板也不应公开首启口令。保留现有用户有效 credentials 和数据，不能擅自轮换已有索引的密码。显式有效监听地址、端口、数据路径可继续设置，需验证路径范围及链接身份。ZINC_FIRST_ADMIN_* 只引导首次建库，改 env 不等同于修改现有用户密码。模块共享数据可跨版本使用，但不自动执行上游不保证的升级/降级操作。 |
| 进程与失败 | 原版调用所选 bin、空 argv、默认 cwd 为 bin 的父目录、固定 BaseDir/zincsearch/zincsearch.pid，按版本追加两路启动日志，两秒不退出即登记 PID。共享 serviceStartSpawn 会打印参数，原版 ZincSearch 未设 sensitive，导致 execEnv 进入调试输出。迁移使用已有 Rust 监管，私有 cwd 和环境，PID/generation/实际端口归属绑定后才能成功。保留提前退出的当前 stderr、exit code/SIG 与失败后续可重试，不泄露秘密或将历史日志纳入本次错误。验重复启停、重启、错误版本、真实端口占用、文件部分失败、跨页和应用退出。 |
| 直开内置 UI | Index.vue:9–21,62–98 在任一安装 run 时显示绿色地球，20×20 点，margin-left 10 点，600 ms tooltip “ZincSearch UI”。点击读共享 env 推导地址/端口，默认 127.0.0.1:4080，0.0.0.0、:: 映射回环，调用系统 openExternal 打开根 URL。无独立面板包、进度或第二个进程。适配绑定实际运行实例及其启动快照，防止编辑后误开另一服务，支持合法 IPv6 URL，拒绝无效端口或非主机类型地址，且不得把账号或口令加入 URL。原版恒用 HTTP；上游支持显式证书开启 HTTPS，按已验证实际协议处置。 |
| 两路日志和跨层消费者 | Logs.vue 每一顶级页直挂共享 LogVM 和 ToolVM，按当前安装取对应 stdout/stderr，未选版本给空路径。原版可只读折行、缩略图、定位、刷新、清除，已有零字节文件和缺失分别处理。c9264299 补路径消费者：配置键 zincsearch.env 和 zincsearch.env.default；日志键 start-out 和 start-error，无版本时日志返回空。Base.listConfigFiles/listLogFiles 加存在性且不返回正文。BaseManager 与 module/Version 分派开发和扫描请求；MCPTools、MCPContextResolver、mcpToolMetadata 使用公开文件清单接口，等公共 MCP 能力复核时复用这些约定。 |

## 官方预编译与历史证据

- 原版 mac arm 与 x86 目录分别实际返回 14 项，依次有 1.0.0-beta3、beta2、beta1、0.4.10、0.4.9。旧 0.4.8 等 macOS 资产文件名使用大写 Darwin，不应统一合成小写路径。GitHub API 三个 beta 标签均标 prerelease=false，不能仅按布尔属性认定是否是稳定版。0.4.11 只提供源码，因此原版目录略过；不触发自行构建。 [官方 0.4.11 资产](https://github.com/zincsearch/zincsearch/releases/expanded_assets/v0.4.11) [官方发行目录](https://github.com/zincsearch/zincsearch/releases)
- 官方 0.4.10 的 arm64 SHA-256 为 4458201fc76b01647d04efb948ab6012e60a8687fda79263cb3c594ff9c1b01d，x86_64 为 bae39d3a2c232511e0527bb4b4793e0889107f85710d8670a38db6bb4ff08cc6。beta3 官方资产元数据 arm64 为 44436ad257a5d3f42323a02e2ea5f77e7242022d19b96ce45dea0a58b04865b2，x86_64 为 54edb17139a215c789eb4327ab9b590a94e60c37ff2aab12867b9043b7ac1a29。绑定准确 tag/架构/文件名/hash。以上历史校验值由官方资产元数据和下载清单取得。随后独立核验并运行了两份代表性 arm64 归档，实测另有记录。0.4.10 与 beta3 LICENSE 均为 Apache-2.0。发行时核对所用包内许可公告材料。 [官方 0.4.10 校验清单](https://github.com/zincsearch/zincsearch/releases/download/v0.4.10/checksums.txt) [0.4.10 LICENSE](https://github.com/zincsearch/zincsearch/blob/v0.4.10/LICENSE) [beta3 LICENSE](https://github.com/zincsearch/zincsearch/blob/v1.0.0-beta3/LICENSE)
- 0.4.10 支持 env 和 cwd 的 .env，但源码未实现 ZINC_LOG_LEVEL，0.4.11 才引入，beta3 已实现。beta3 可读 cwd 的 conf/zinc.toml，非空 env 最终优先，所以现有 Env 编辑继续有效，范围无需扩展为 TOML 编辑器。两代的 config package init 都有实际数据目录写入；官方 0.4.10 启动还会执行默认启用的 telemetry/sentry，实机验证用私有回环、虚构认证并禁用这些测试发送。 [0.4.10 配置实现](https://github.com/zincsearch/zincsearch/blob/v0.4.10/pkg/config/config.go) [beta3 配置实现](https://github.com/zincsearch/zincsearch/blob/v1.0.0-beta3/pkg/config/config.go) [官方环境变量和首启凭据](https://zincsearch-docs.zinc.dev/environment-variables/) [官方首次登录说明](https://zincsearch-docs.zinc.dev/quickstart/)
- 提交 eee73d52 引入模块，963af8ee 把原始 GitHub 枚举换为 FlyEnv 固定目录，c9264299 补配置/日志消费者，4d6bb6e0 将 Error Log 改为共享 i18n 键，494c7bfa 同步 fork 语言，89f834c4 迁共享带禁用说明的侧栏开关。RELEASE_NOTES 模块条目确认安装、编辑、日志、运行和直达 UI。额外的演示材料来自 a4f94525，叙明多版本共存和切换；其中 Python 回归是字幕和渲染校验。
- 固定提交下未找到 ZincSearch 专属运行回归。通用 scripts/service-start-diagnostics-test.ts 由 86ff55af、c1e56ebc 覆盖提前退出 exit code、signal、当前 stderr、历史日志不触发误处置、命令不存在及成功登记真实 PID。scripts/version-delete-test.ts、scripts/version-delete-ui-test.ts 覆盖外部目录、链接、路径身份、二次确认、停止先于删除、部分失败和恢复。已读原版断言，未运行这批原版回归。保留现有版本缓存、语言和生命周期验证。
- OS 验收选择已校验的 arm64 预编译官方 0.4.10 与目录首版 beta3，覆盖 Static 真实传输、验证归属的回环监听、无密码的 /healthz 与 /version 就绪、需认证的 /api/index 拒绝未授权请求、浏览器登录、写入检索一份私有样本、重启继续查询、端口占用失败不抢占、两路日志、运行中卸载只移除包且数据保留。macOS Intel 有官方资产，未实测 Intel。用户范围只有 macOS。 [0.4.10 路由](https://github.com/zincsearch/zincsearch/blob/v0.4.10/pkg/routes/routes.go) [beta3 路由](https://github.com/zincsearch/zincsearch/blob/v1.0.0-beta3/pkg/routes/routes.go)

## 视觉复拍矩阵

原版生产 ElConfigProvider，应用有无安装、版本、停止/运行及直达地球、配置单文件和两独立顶级日志，用英文浅色 1200×800 与中文深色 900×800 在正常最小宽度以上复拍。保留七列表头，中文 Service 空文案由原版 provider 给出。另对空安装时独立配置、现存非空及缺失日志、地球默认/显式回环/通配地址转换做隔离断言。用 fixture 模拟原版 IPC、文件和 openExternal，无包管理操作或真实写操作。

## 后续交叉核对

独立 reviewer `rustup_page` 核对 ZNS1、ZNS2、ZNS3、ZNS4、ZNS5 和 ZNS6 后批准进入实现。

ZNS1–6 与独立发现逐项对应。ZNS2 保留标签、架构、区分大小写的真实官方文件名和 SHA 的绑定。28 个真实目录项都有上游摘要；历史 release API 的 digest 缺失时，应查询同标签 checksums.txt 的准确名称。缺少或冲突的可信摘要为可见失败。ZNS3 的项目处置保留原版回环首启行为，修复空地址与启动诊断的敏感变量，实机验证使用私有自定义认证。两份官方归档确认 version 在全新数据目录仍需要一次性引导认证；需与私有探测 cwd/data 一起传入，不复用用户真实凭据。ZNS4 的清空确认是新版共享行为，原版工具直接清空。ZNS5 采用真实启动快照的协议地址；只验证了两版的 IPv4 回环实际监听与原版通配到回环的浏览器映射。ZNS6 继续共享独占运行、停止失败保留选中运行实例、受管卸载与用户数据归属。跨版本共用数据库和回滚未验证。 [两语言真实 Vue](../evidence/macos/original/zincsearch/README.md) [两份官方包的真实运行及完整资产摘要表](../evidence/macos/zincsearch-upstream.md)
