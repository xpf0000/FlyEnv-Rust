# ClickHouse 增量实测

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。开发宿主，非发行包。a6cf9b53 起点保留同工作树用户的公共改动。a11ac8c9 探测和启动检查，2848245b 错误消息和补充守卫。未改桥、来源、收据、进程组或系统环境。旧实测 c4f48a2a 见 [首轮](../../clickhouse.md)。本轮使用同摘要二进制的私有解包副本。独立临时根、前台或后台 App.tsx，拒绝热重载。截图中路径属于本次临时根。

## 复现

设置 `PATH="$HOME/.cargo/bin:$PATH"` 和 `RUSTUP_TOOLCHAIN=stable`。Rust 1.100.1。首次调用及只切 rustup channel 时均被 PATH 中 1.86 拦住，切换进程 PATH 后 [六套探针](../../module.clickhouse-probes.json) 22/22。LTS 和 STABLE 分别指向 26.3.77.6、26.11.19.9 解包后的 clickhouse。下载文件与解包副本分开。

```sh
cargo test --locked -p flyenv-clickhouse --lib
FLYENV_TEST_CLICKHOUSE_LTS="$LTS" FLYENV_TEST_CLICKHOUSE_STABLE="$STABLE" cargo test --locked -p flyenv-clickhouse --test live two_clickhouses -- --ignored --nocapture
cargo test --locked -p flyenv-clickhouse --test live verified_release -- --ignored --nocapture
FLYENV_CLICKHOUSE_FIXTURES="$(dirname "$LTS")" cargo test --locked -p flyenv-application --test clickhouse_mcp -- --ignored --nocapture
python3 -B tests/parity/original-renderer/clickhouse-probe.py --service-dirs "$(dirname "$STABLE")" "$(dirname "$LTS")" --screenshots-dir "$OUT/vue"
python3 -B tests/ui/verify-clickhouse-delta.py "$LTS" "$STABLE" "$OUT" "$MODE"
```

## 范围与重测

- a11ac8c9 的 direct 在首屏直接点运行，空安装偏好只提供扫描目录。没有预建 data。SQL 查询确认 26.11.19.9，写入 419，侧栏停止、启动后读回 419。该成功路径未使用后来拦截的 user_directories，不受错误消息改动影响。
- CH2 初测 22.8 被误拒，CH4 重复 HTTP 端口被误接收。规则版本改为 2，发布仍要求四段和 stable/lts。首轮对照、旧 users 及轮转、双 XML 复检分组运行 5 条单测。坏缓存用例首次找不到已滚出列表的旧 LTS，改成固定目录后走真实发布元数据、资产和摘要。首拍 Static 用固定五行目录发起真实传输，2× 图 y939 从 x1026 起轨道 412 px，首帧零填充，接收态蓝色 7 px。两种状态未显示满条。
- CH4 双版本实测首 PID 41836，HTTP 53162、TCP 53163。错端口和 config.d 拦在停止前。无效日志级别让候选真实退出 232，两个端口均释放。手动改正再启 PID 42099，MergeTree 读回 26。保留原版手动重试语义，无自动降级。
- CH6 初测成功后追加端口占用失败。真实回环 MCP、逐次授权，失败应答 isError=true 且无 PID。释放后启动 46793、重启 46822，HTTP 53417 和 TCP 53418 响应，停止释放。两配置、六日志、版本、可执行文件路径和数据库返回 port=0、空用户及密码符合原版。无专门 SQL 入口。
- frame 与 error 的预检最初受 TIME_WAIT 影响。对测试套接字设置复用，纯布局不占端口。旧 error 20 秒没有顶部消息。接入 messageError 后一轮虽通过操作却检测到 rebuilt，废弃该轮，停止构建后在 2848245b 重测。首次手动关闭和再次等待 4.2 秒均不重弹，释放端口后启动、停止通过。panel 真实跨配置标签返回、占用 3488、关闭提示、重试 HTTP 200、停止后释放。旧认证证据只代表 2.35.0。
- group 初次因虚拟侧栏顶部未挂载超时，滚到顶部后启动组指定 LTS，客户端实际查询 26.3.77.6，页面持久选择仍是 stable。收起主窗通过该宿主 AX 托盘停止，双端口释放。logs 在真实启动停止后轮转 server.log，刷新、取消、确认仅清空新文件，旧内容逐字节保留。
- 2848245b 的 files 用临时目录和宿主 PID 限定 AX，确认 Finder 选中两个精确目标，打开 Input.xml、另存 config-custom.xml、保存再恢复。cancel 首次缺失私有输入文件导致驱动拒绝，补齐实际文件后打开和保存各取消两次，原件未改。commands 首次在 Rust 测试文件变更时开发宿主断连，此后不并行改代码，重测在临时 HOME 和 ZDOTDIR 成功。未修改系统 PATH、系统包、Helper 或用户库。
- 4f9b427a 原 unexpected 只见常驻页脚，改为只处理同一运行代次的意外退出。对经 ps 核实二进制与临时配置的本次服务发送终止信号，顶部一条，4 秒后无重弹。stale 实测失效选择恢复到最新可用版本。旧库首次使用开发 runner 的 SIGINT 结束瞬间端口尚未关闭，后续确认无残留。改走正常窗口退出并有界等候后通过。
- 873289da 起按当前模块生存期记录受管数据目录设备和 inode，避免同路径换目录。首次允许独立副本，明确更改配置可选另一受管子路径，不永久绑定设备。existing 从外部 clickhouse local 的旧库克隆副本，原目录不用于启动，新增真目录替换、符号链接、恢复、退出。guard2 额外覆盖显式改路径后仍保留旧登记。受影响的双版本 live 重测首 PID 56301，HTTP 54120、TCP 54121，晚期失败仍为 232，重试 56357。未测离线跨机替换识别、非本机架构和系统包安装。
- 00e65e8c 收录 transition，延迟 3 秒的启动包装器只记录一次后 exec 官方二进制；invalid 用退出 1 的假横幅；long 用 120 行目录夹具滚到底，真实在线列表由 current_releases_are_sorted_pinned_and_cached 单测验证。frame 先缩小再放大保留折叠，wide 从常宽进入宽屏恢复同态对照。Vue 使用固定源码及隔离祖先样式占位，不含整套 Electron 侧栏逻辑。新版实际完整 AppKit 窗口可见真实侧栏。停止态路径和版本相同，运行图灰色 Env 勾受本机状态影响，不作为同态逐像素依据。原版配置和日志及中英文空表沿用旧图，未改控件。首次 direct 与 download 属 a11ac8c9，旧下载脚本取消后直接返回进程，未执行退出时日志复核，后续脚本使用正常 return。
- 65ba3fa6 补强三处断言。重开面板读取 AXPopUpButton，打开面板仍为 ch-window-u0rtcd99，另存为 ClickHouse-Export。取消后导出字节与导入源相同，原配置未改。commands 用独立 zsh 登录检查实际解析。桥接单测区分请求参数拒绝和业务不可用，重跑限定 Clippy 与格式检查通过。
- remove 首次遇 GitHub 403 限流，实窗显示 Error 和 Retry。配额恢复后用原归档、全新临时根和真实发布元数据重测。[安装成功](published.png)后进入二级确认，空输入禁用，返回再取消程序仍在。[输入 Force Delete](confirmed.png)后确认，行恢复 Install，程序移除，缓存保留。
- 测试脚本参数 MODE 分别为 direct、existing、error、unexpected、panel、group、logs、files、cancel、reopen、frame、wide、rows、commands、long、stale、invalid、transition、download 和 remove。remove 另需 LTS 同目录内原始 archive。复拍独立入口分别使用临时目录。UI 阶段不并行编译或修改源文件。点击系统面板需已授权的本机辅助功能。CH-UI 日志不入库。
- L1/L2 通过项包括 cargo fmt -p flyenv-clickhouse --check、rustfmt --edition 2024 --check crates/application/tests/clickhouse_mcp.rs、cargo clippy --locked -p flyenv-clickhouse --all-targets -- -D warnings（后续按 lib、test live 补查）、cargo clippy --locked -p flyenv-application --test clickhouse_mcp --no-deps -- -D warnings、nsh check、python3 scripts/check-architecture.py。ohmyrust doctor、deps 成功，audit 全仓返回 2，388 条错误，命中本目标仅原有 file_inventory 的 RAW_BOOL_PARAM 警告。未运行 workspace 或发行 gate。
- cargo test --locked -p flyenv-clickhouse --test cache cold_warm -- --nocapture；cargo test --locked -p flyenv-application --test clickhouse_mcp clickhouse_bridge；cargo test --locked -p flyenv-core --test config_exchange；node --experimental-transform-types --test tests/architecture/config-restarts.mjs（3/3）；nsh test tests/architecture/Installed.test.tsx --target macos 和 StaticController.test.tsx 均通过。没有动态注册或协议变更。缓存使用计数脚本而非性能计时，PATH 与别名测试只写临时根，未测试实际系统 Homebrew/MacPorts 软件。目录探测不走系统包安装路径。

## 实窗对照

| 宽度 | 固定 Vue | AppKit |
| --- | --- | --- |
| 800 | [折叠](original-800-clickhouse-service-stopped.png) | [折叠](800.png) · [横滚](scrolled.png) · [详情](detail.png) |
| 1200 | [常宽](original-1200-clickhouse-service-stopped.png) | [首屏](first.png) · [加载](loading.png) · [运行](running.png) |
| 1440 | [展开](original-1440-clickhouse-service-stopped.png) | [展开](wide.png) · [继承折叠](1440.png) |

[首帧](starting.png) · [传输中](receiving.png) · [末行](last.png) · [警告行](invalid.png) · [端口冲突](occupied.png) · [面板错误](panel-error.png) · [意外退出](exit.png) · [消失后](exit-later.png) · [轮转](rotated.png) · [启动组](group.png)

## 断言索引

| 断言 | 相关提交 | 实测 |
| --- | --- | --- |
| CH1.core.entry | a11ac8c9 | direct 首次点开服务，未点选行，26.11.19.9 排首，未预建数据目录。 |
| CH4.core.failure | 873289da | 历史未覆盖的晚期失败实测退出 232，释放端口后修正并读回 26。 |
| CH1.core.scope | 873289da | App.tsx 独立根禁止重建，沿用 Qdrant 的公共七列表、Static 和顶部消息，未增加登记入口。 |
| CH1.ui.frame | 2848245b | Vue 与 AppKit 同两条真实路径，800 折叠、1200 和 1440 展开，滚动后固定两列，详情可返回。 |
| CH1.ui.controls | 2848245b | 空服务显示 No Data 或暂无数据，实窗两行停止时无面板，运行时出现绿色图标，备注键盘提交 analytics。 |
| CH1.ui.extras | 2848245b | 服务、版本、配置、日志同序，版本仅 Static 和官网，运行行停止及重启，无额外常驻状态底栏。 |
| CH3.files.write | 2848245b | files 在另一目录读回 config-custom.xml，字节等于 Input.xml，点击保存前 config.xml 不变。 |
| CH3.files.collision | 2848245b | config_exchange 对普通同名目标写入两次读回 second，拒绝受管路径、文件链接和父目录别名，源仍为 preserve。 |
| CH3.panels.native | 65ba3fa6 | 打开和保存面板各取消两次，原件不变。Finder 选中 config.xml 与 server.log，原生打开和另存成功，重开各自停在输入目录与 ClickHouse-Export。 |
| CH4.service.direct | 873289da | existing 正式行启动独立副本，正常 sidebar-exit 退出后 8123 与 9000 均关闭。 |
| CH4.service.transition | 00e65e8c | 延迟三秒时两行都禁用，切日志返回只启动一次，实际引擎 26.11.19.9。InstalledRows 仅活动行显示忙态，Installed 拒绝重复指令及旧状态，实窗失败后同页重试成功。 |
| CH6.service.consumers | 2848245b | 侧栏读回 419，启动组选 LTS 不改变 stable 偏好，托盘停服，MCP 失败无 PID、重启换 PID。 |
| CH1.messages.error | 2848245b | error 用真实监听占住 8123，英文提示单条居中 y16，旧 notice-close 为零，无弹层副本。 |
| CH5.messages.lifetime | 4f9b427a | 操作错误手动关闭和再次自动消失，面板占用 3488 重试成功，意外退出独立提示 4 秒后不重弹。 |
| CH4.database.empty | a11ac8c9 | 空根首次行启动生成双 XML 和可写库，客户端成功建立 MergeTree 并写入 419。 |
| CH4.database.existing | 873289da | clickhouse local 在应用以外写入 714，复制后启动与行内重启均读回 714，无原版登记弹窗。 |
| CH4.database.guard | 873289da | 改名后开配置未重建 data，替换真目录只保留 precious，软链目标未写，恢复后读回 714。 |
| CH1.installations.first | 4f9b427a | 空偏好自动选首版，失效路径被校正，直接访问配置和日志，既有指定版本与无安装走各自首屏。 |
| CH2.installations.coexist | 873289da | 两个真实程序 26.11.19.9 与 26.3.77.6 共存，非零退出即使有匹配横幅也不能成为可用项。 |
| CH2.installations.path | 65ba3fa6 | commands 实写私有 PATH 标记指向 stable 目录，chlocal --version 报 26.11.19.9，全新 zsh 登录实际解析 stable 与 chlocal，宿主未预注入路径。 |
| CH1.installations.rows | 873289da | 800 宽横滚 Alias 移动超过 20 点，Service 和 Action 偏差小于 2 点，警告行无可用启动操作。 |
| CH2.versions.catalog | 873289da | 实时目录 6 行从 26.12.3.7-stable 到 26.3.82.2-lts，逐条校验架构 URL 和数值顺序，缓存读回一致。另用 120 行夹具滚到底。 |
| CH2.versions.change | 65ba3fa6 | 坏缓存被丢弃，下载 170941781 字节，运行中拒绝伪收据，正确卸载保留配置、缓存及数据。实窗返回取消后程序仍在，Force Delete 后回到 Install，程序移除，缓存仍在。 |
| CH2.static.initial | a11ac8c9 | 实窗首帧下载中 0 B，轨道无蓝色填充，StaticVersions 另验未知总长收到 1.0 KiB。 |
| CH2.static.partial | a11ac8c9 | GitHub 真传输 2% 对应轨道 412 px 的蓝色 7 px，完成态另由真实发布和 StaticVersions 覆盖。 |
| CH2.static.cancel | a11ac8c9 | 下载中切服务返回再取消，未发布程序；真实损坏缓存恢复与公共取消重试分开验证。 |
| CH3.config.persist | 2848245b | 旧 users 及默认副本精确升级，定制注释保留，旧修订拒写，原生导入、保存、恢复默认逐次读盘。 |
| CH3.config.effective | 873289da | 自定义 HTTP 54120、TCP 54121 生效，停启间更改任一 XML 返回 conflict，替代用户源被拒。 |
| CH3.logs.rotate | 2848245b | 轮转后刷新显示 rotated-日志，取消保留，确认只清空新文件，旧游标拒清，旧日志字节未变。 |
| CH5.tasks.owner | 2848245b | CH-UI 跨标签返回收到端口错误，释放重试 HTTP 200，停止数据库后面板端口关闭。 |
| CH2.tasks.partial | 2848245b | StaticController 发布后刷新失败仍保留 installed，重入不重放成功副作用，迟到取消不覆盖失败。 |
| CH2.cache.restart | 4f9b427a | 三次独立进程重复枚举，软链去重，探测计数 [1,1,1]、[1,1,2]、[2,1,3]，仅替换项和失败项重试。 |
| CH6.wire.contract | 65ba3fa6 | 旧 status 与标准结果一致，额外 port 返回 argument，停止态 openPanel 返回 service，拒绝越界配置，shutdown 后拒绝新请求。 |

## 追加复验 · 配置横条

用户截图暴露了 CH3 的布局漏项。独立前审 `/root/pre` 核对 c39c72df 的 ClickHouse/Config.vue、Conf/conf.vue 与 util/Editor.ts。配置主体应占满可用高度，保留底部工具区且不折行。NSH 外框已满高，短 XML 的横条仍紧跟第 18 行。共享 Configuration 依据容器高度、实际行高和折叠后行数补足内容底部空白，不改文件或允许越过末行滚动。

macOS arm64 2×，`python3 -B tests/ui/verify-clickhouse-scrollbar.py` 用 ImageMagick 验证[修正后实窗](config-scrollbar.png)。1200×950 短文件、900×560 滚至末尾、还原并切换 XML 返回，横条底边均距窗口底部 100 pt，距编辑区底部 2 pt。独立后审 `/root/post` 对照修正前后实窗通过。另通过 nsh check、ConfigurationOverview 与 ConfigActionsReview 两套 macOS 测试和架构检查。折叠由缩略图组件测试覆盖，未实点 XML 折叠箭头。

## 追加复验 · Static 单项圆角

独立前审 `/root/pre` 对照 c39c72df 的 VersionManager/index.vue 和 Element Plus radio-button 单项规则。小号卡片分段控件仅有一项时去除右分隔线，选中背景四角 4 pt。多项保留原样。独立后审 `/root/post` 核对[实窗](static-corners.png)与用户原版图，字重沿用 NSH。macOS arm64 2× 下，取蓝色背景 R<100、B>175 的外沿，修复前首行左右分别内收 4、2 px，修复后四角从边缘向内七行均为 6、4、3、2、1、1、0 px，与原版一致。nsh check、StaticVersions 2/2、PackageCatalog 5/5、架构及 ClickHouse 目标门禁通过。

## 追加复验 · 多来源圆角

沿用前审的原版首左、末右各 4 pt 规则。前次只处理单项，多项末项右侧仍有额外分隔线。本次共享卡片小号分段控件仅在相邻项之间画线。macOS 2× 执行 `python3 -B tests/ui/verify-segment-corners.py`，以 ImageMagick 采样[六种实窗选中状态](segments.png)。旧版双项首按钮左角首行只收进 4 px。修正后外角首行内收 6–8 px，第二行均为 4 px，内部接缝均为 0。独立后审 `/root/post` 通过。nsh check、StaticVersions 2/2、PackageCatalog 5/5、架构与 ClickHouse 目标门禁通过。
