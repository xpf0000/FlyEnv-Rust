# Java 独立后审 · review_special

按 macOS arm64 审查。以固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 Rust a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加任务开始时的工作区为基线。已核对前审来源、相关起始文件摘要、实际变更、候选证据与逐项指纹。下列签收仅对应列出的行为和观察范围。

对照正式窗口和固定原版渲染，区分受控程序、真实发行和共享测试。证据见[行为记录](../../evidence/macos/language-runtime/java/parity.md)、[场景](../../evidence/macos/language-runtime/java/checks.md)及[前审](java-pre.md)。不把文件类型校验、共享探针或截图本身作为真实操作成功的替代。

## java.runtime-entry

前审处置核可。核语言顺序 18、项目、服务 JAVA、版本、Maven 以及 IntelliJ 入口。java-projects 两 JDK 启停与托盘分派为不同回放。Maven 仍是 Java 的第四页，未单独增加项目服务。

core.entry java.mac.core.entry 检查启动模块注册、侧栏动作与页签渲染，默认进入项目，通过正式 App.tsx 窗口核对可见状态。

core.scope java.mac.core.scope 顺着原版模块配置到消费者核查入口，安装候选用可控目录，专属业务另有独立实例，未把公共插槽当成功证据。

ui.frame java.mac.ui.frame 三组整窗分别核 800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色的空项目表。保留宿主工具栏和窗口按钮差异，表中的系统发现另计。

EFFECT icon java.mac.ui.frame 用 1200 英文浅色整图分别复核 SHA-256 与双倍密度图槽，按背景色差计算可见墨迹。原版 15.5×19pt，Native 15.5×19pt，均无裁切。

ui.extras java.mac.ui.extras 核固定渲染器来源按钮与 Native 实际次序为 Java Projects、Service、Version、Maven、Static、Homebrew、MacPorts、SDKMAN。未把来源按钮计入顶层页签。

wire.contract java.mac.wire.contract 核模块定义、公开方法与本次 wire 结果，102 个 DTO 或枚举、652 个模块方法为总数。错误类型的拒绝来自反例，未当成成功调用。

逐项核对固定原版、模块配置和页面入口，以下分组在此消费者不适用。

tool N/A Java 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。

dynamic N/A Java 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。

batch N/A Java 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。

database N/A Java 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。

sql N/A Java 未提供 SQL 连接档案、数据库备份或恢复操作。

dependency N/A Java 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。

PARITY module.java java.runtime-entry runtime_scan_review APPROVED 9c04408094ed6b70cb187b69fac6d97886ed4209741b00078996f1099f85b089

## java.runtime-installations

前审处置核可。核实窗的受管环境前后、横滚和 Java 版本文本。pick-java 首轮未见未加引号的候选，pick-java-2 以 openjdk version "7.10.1" 复测添加和替换成功。无法识别的输出另核诊断路径。

core.failure java.mac.core.failure 从已显示的受控候选移走可执行文件，环境操作未生成链接。恢复同一文件并手动刷新后重试，验证确已落盘。

ui.controls java.mac.ui.controls 对照安装表首末可见测试行与独立的菜单、备注及打开路径处理，取消后无配置提交，版本本身没有切换操作。

interaction.nested java.mac.interaction.nested 实窗输入 do not persist 后 Esc 退出并比较偏好原字节，目录层关闭后恢复原表。折叠时复核触发控件仍在。

messages.error java.mac.messages.error 英文和中文各移走一次受控程序，检查顶部提示数为一、旧提示数为零，距顶约 16pt，水平中心误差低于 1.5pt。

messages.lifetime java.mac.messages.lifetime 英文点击关闭、中文等待消失，各再等 450ms 验无重复，随后可重扫原安装。

installations.first java.mac.installations.first 检查脚本先布置 1200 无选择、800 有效选择、1480 失联选择，再首次进入。首次默认选择由自动扫描产生，未靠点击补齐。

installations.path java.mac.installations.path 核实 command-env/env/java 位于隔离根。移动候选时路径保持不存在，恢复后才允许建立，未改宿主环境。

installations.rows java.mac.installations.rows 版本、路径、备注、环境、别名和操作次序一致。按 2.10.0 与 2.9.1 两条公共数据核非交互版本与选中环境，不要求本机额外发现的行数相同。

PARITY module.java java.runtime-installations runtime_scan_review APPROVED 9795a63949376228a16904cb893c44b2cd616ddda330dae04f904852ca82954e

## java.installed-jdks

前审处置核可。核 Contents/Home/bin/java、系统 JavaVirtualMachines、SDKMAN 和自定义路径，跳过 /usr/bin/java 安装占位。实窗 25.0.4.1、21.0.2 各有 JAVA_HOME 与端口。java_discovery 另核同版厂商与坏输出。

installations.coexist java.mac.installations.coexist 用同一安装表中的两条受控可执行文件核独立枚举和版本倒序。真实解释器或工具另核，目录可见不等于服务已运行。

cache.restart java.mac.cache.restart 独立进程访问同一数据根的计数依次是 [1,1]、[1,1]、[2,1]。替换首份候选不使另一份失效，记录来自 runtime_versions_across_processes。

PARITY module.java java.installed-jdks runtime_scan_review APPROVED 6e1269fe42de65f00c9ce1ae671b65415c96ad9792ed89fcc07c00a42898edc1

## java.vendor-static-archives

前审处置核可。核厂家与版本联合身份。原版 v2 防旧缓存由独立 Java 缓存及含 URL 的结构校验承接。实包 Microsoft 21.0.13.1 及同版 Temurin、Zulu 21.0.8 均能探测和移除，换用另一厂商凭据失败。保留私有 packages/static-T-V、来源与目录保护。Zulu 仅复制白名单内的包内许可文件。

versions.catalog java.mac.versions.catalog 对照来源切换与默认来源，核本条的实际候选及控制器边界。受控目录和联网发行分开记录。

versions.change java.mac.versions.change 核对版本变更前后目标身份与操作结果，检查可用行或实际程序。受控包管理器的参数记录不等于宿主安装。

static.initial java.mac.static.initial 查看四帧进度读数。初始和已收部分字节但总数未知时填充均为 0pt，未出现整条进度。

static.partial java.mac.static.partial 25% 读数对应 44.5/179pt，完成后才满 179pt。分段测试另验 1/4 的字节比例，未用完成截图代替中间帧。

static.cancel java.mac.static.cancel 公共归档控制器核取消、失败重试与跨页恢复。Zig 真实解包中止后缓存保留，坏缓存仅重取一次。此项只外推共用阶段，模块本体另验。

PARITY module.java java.vendor-static-archives runtime_scan_review APPROVED 20d05cc4c56c23722a264d7ddb60195f31d883630fe52f579579e54bb9b749d8

## java.jdk-package-sources

前审处置核可。核 Static、Homebrew、MacPorts、SDKMAN 的入口顺序与 Microsoft OpenJDK 地址。按 Java 提供器查 jdk、openjdk 版本族和 Port 名称过滤。实窗以默认来源和 SDKMAN 为主，Brew、Port 以查询控制器及共用操作反例核对，未装卸宿主 JDK。

packages.partial java.mac.packages.partial PackageCatalog 共享探针覆盖成功项和独立错误，状态未知的目标不能触发安装。结合本模块的筛选及受控查询核查适用边界。

packages.trust java.mac.packages.trust 核公共包表对待信任来源与普通失败的区分，取消不提交。各模块在包管理器入口复用此路径，未在宿主执行第三方信任操作。

upgrade.preview java.mac.upgrade.preview 公共 Homebrew 测试核 stable、revision、冲突与预览取消，更新结束后重查的逻辑限于该来源。本模块专有匹配另验。

tasks.partial java.mac.tasks.partial 确认列表重查与已经提交的操作分别处理。共享测试在重查失败后仅重读，不重复安装或删除。

PARITY module.java java.jdk-package-sources runtime_scan_review APPROVED cf583b5573aad471e54318ca481b3428574e727f9552c2f8d60b9d56593bb9fa

## java.maven-installed-and-catalogs

前审处置核可。逐一比较三尺寸两条同数据 Maven 本地表，均无受管环境，默认 Local 后另有四源。实际 3.9.13、4.0.0-rc-5 重开后恢复，空和无效目录分别核诊断。pick-java-2 在 Static 修改 Maven 目录后仍保留该来源，Java 偏好字节不变。

PARITY module.java java.maven-installed-and-catalogs runtime_scan_review APPROVED 828ae4b60a7fe4e56eb757a01ab1d57f9c05e603b5a0c63d29a0351be8657ba8

## maven.static-release-archives

前审处置核可。核 one-env 中的 Maven 源、版本与平台无关的 bin/mvn 层级。真实 3.9.16 解包、重开、探测与删除通过，另核 rc 标识。旧版重复目录仅就包内 jansi-native 处理。保留私有发布与删除凭据，缓存离线时替换目标仍不能获权。

PARITY module.java maven.static-release-archives runtime_scan_review APPROVED 74dcb78ef46a42f77fa2ed0b6b46fdd3e509881822d352972abe4b6d25e03949

## java.maven-package-sources

前审处置核可。核 Maven 的 Brew 直查与 Port 名称和描述过滤，已装按 /opt/local/share/java 对应 bin/mvn 检查。maven-installed 实窗有 MacPorts maven3，Brew 以实现和公共探针核，不将可选的 --brew 路径计作实机装卸。切源未改 Java。

PARITY module.java java.maven-package-sources runtime_scan_review APPROVED e4f4317288b4cfbda875ba090febb590d079e39ef0979315cd9d2d4ef4b708bc

## sdkman.java-maven-catalog

前审处置核可。核 sdkman-java-parser 的新旧列和厂商续行、identifier 与 local 标记。独立真实 SDKMAN 副本读取 Java 8.0.472-amzn、Maven 4.0.0-rc-5、Gradle 9.4.1 的当前状态。未知种类在启动 shell 前被拒。

PARITY module.java sdkman.java-maven-catalog runtime_scan_review APPROVED b36e139b9021f316f103dcebdb6ab32e16b177671f6f199c906412331c83c097

## sdkman.java-package-actions

前审处置核可。核 source、应用代理及按 identifier 执行，再分别刷新候选和安装表。实窗 8.0.512.0+8.1-amzn 的 javac 和 JVM 成功，另一次仅卸 8.0.472-amzn。原版命令之外，起点已有确认及过期候选保护。代理反例由同一执行器的 Gradle 夹具验证。

PARITY module.java sdkman.java-package-actions runtime_scan_review APPROVED da54b9b439262ac36910dee8a0104c78e866fbf05ff6d32fa57b6bec84beecba

## sdkman.maven-package-actions

前审处置核可。核候选固定为 maven，参数分开传入。真实 3.9.11 在受管 PTY 安装再卸载，重开验证 Java 与 Maven 4 未动。沿用起点确认及目录身份检查，未确认和伪造标识被拒。代理按共用候选执行器核查。

PARITY module.java sdkman.maven-package-actions runtime_scan_review APPROVED bc3095c9cde2600169aa27c9bcd109fe61ee41912dbccbba491756143806ea73

## sdkman.manager-bootstrap

前审处置核可。核缺失管理器时才出现入口，macOS 先安装 Brew bash 再用它执行 get.sdkman.io。中英文受控实窗有确认、取消、复挂和成功重探测。保留起点确认，初始化未加入候选装卸专用代理，未实际修改宿主 bash。

PARITY module.java sdkman.manager-bootstrap runtime_scan_review APPROVED 79e2c82561800c78d6a97e9b0a8443c399e922bd238991796800e4a1a321980a

## 2026-12-30 macOS 增量后审

`runtime_scan_review` 独立复核，结论 **APPROVED**。本次涵盖 `java.runtime-entry`、`java.runtime-installations`、`java.installed-jdks`、`java.vendor-static-archives`、`java.jdk-package-sources`、`java.maven-package-sources`、`maven.static-release-archives`、`java.maven-installed-and-catalogs`、`sdkman.manager-bootstrap`、`sdkman.java-maven-catalog`、`sdkman.maven-package-actions`、`sdkman.java-package-actions`。

按[增量前审](app-dir-pre.md)从原版 `c39c72df` 回查正式入口，以 Rust `a8715b64` 加本轮起始工作区为差异基准，逐项复核来源、正反向断言和原有处置。

对照 `Java/index.ts`、`Maven/index.ts` 和各自 Rust 提供者。JDK 识别 `Contents/Home` 与 SDKMAN，多厂商相同版本仍按安装目录区分。Java 8 旧短版本在同一安装内匹配完整更新号，不把不同更新号合并。Java 和 Maven 的版本命令保留缺尾换行时的两路输出边界，缓存规则同步调整。Maven 仍在 Java 第四页，本地列表和命令按钮分别检查，另核 `/opt/local/share/java` 与 4.0.0-rc-5。复看双 JDK、Maven 实机用例和两套独立环境重开日志。发行方归档、管理器候选和 SDKMAN 的确认范围不变。

[应用层测试](../../evidence/macos/language-runtime/app-dir/checks.md)中，旧 RunPath 下以空 dirs 调用 `application.installed`，可分辨 1.10.5 与 1.2.3，未探测另一根的 9.0.0。对照原版 Vue 与 App.tsx [首轮 9 组窗口](../../evidence/macos/language-runtime/app-dir/window-checks.tsv)，按测试行检查中英文、明暗和三个宽度，原生边框及行高仍有差异。[两次启动](../../evidence/macos/language-runtime/app-dir/bindings.tsv)覆盖旧链接 2.9.1、绑定 2.10.0、备注和别名重开、Bash 与 Zsh 解析及撤销，旧链接保持原状。

仅复核 macOS arm64 的本轮增量。沿用既有未变行为的历史实测，未重跑全部外部安装，未验证 Windows、Linux 或用户真实目录。

## 2026-12-30 搜索引擎迁移的共享影响

本轮由 `shared_post` 独立复核。PARITY 行保留历史登记键 `runtime_scan_review`。以 macOS arm64 为范围，对照原版 c39c72df、Rust a8715b64 加任务起点工作区以及本轮实际差异。

`java.runtime-entry`、`java.runtime-installations`、`java.jdk-package-sources`、`java.vendor-static-archives`、`java.maven-installed-and-catalogs`、`java.maven-package-sources`、`maven.static-release-archives`、`sdkman.java-package-actions`、`sdkman.maven-package-actions`、`java.installed-jdks` 的登记实现涉及共享改动。核对 JDK 的 Contents/Home、同版本不同发行目录、Maven Local 截图及 InstalledRows。两表分别管理备注、归档、解包收据和 SDKMAN 会话，保留预发布 Maven 的校验。PackageCatalog 的多族过滤覆盖 jdk 和 openjdk，Maven 仍直接查 maven。两者均一次取得各自目录，未新增 tap 查询。

该安装表未启用搜索页的卡片和溢出样式。核对起点与当前的 1,308 组路径属性及回调，错误行沿用原有正文或错误色，标识和点击目标一致。

`sdkman.manager-bootstrap`、`sdkman.java-maven-catalog` 仅因公共探针回执变化而重算摘要。SDKMAN 初装顺序和 Java、Maven 的候选解析没有接入新 tap 查询或搜索服务会话。

补跑 SegmentCorners、ConfigActionsReview、ConfigScrollbar 和 LogReader 均通过。已核对回执、命令和输入摘要。原业务断言与所引实测未改，按上述范围复用。

## 2026-12-31 文件工具与普通安装表增量

本轮由 `shared_post` 独立核对[文件工具的共同影响](../file-tools-post.md#2026-12-31-文件工具与面板按钮)。普通安装表的 S3 部分由 `source_review` 独立核准。保留原审查登记键和历史结论。

JDK 和 Maven 各自保留版本及来源。文件工具不调用 SDKMAN、发行包安装或默认版本动作。Maven 的普通安装表仍无服务生命周期。项目文件和目录偏好分别见 shared-files-1、shared-files-3。

仅因共享文件探针回执变化而复核的记录为 `java.installed-jdks`、`java.jdk-package-sources`、`java.maven-package-sources`、`java.runtime-entry`、`java.vendor-static-archives`、`maven.static-release-archives`、`sdkman.java-maven-catalog`、`sdkman.java-package-actions`、`sdkman.manager-bootstrap`、`sdkman.maven-package-actions`。原实现和双向观察均未变。

`java.maven-installed-and-catalogs`、`java.runtime-installations` 同时关联新文件回执和普通安装表。已比对起点，普通表路径及 InstallationsController 内容未变，不进入服务错误处理。

已对照本页涉及的 1 个目标的命令、输入摘要、回执和运行日志。每个目标的 ConfigActionsReview、ConfigScrollbar、LogReader 分别通过 2、1、6 例。

## 2026-12-31 Java 与 Maven 共享归档补审

本轮由 `shared_post` 独立复核以下两项通过，保留历史登记键 `runtime_scan_review`。对照原版 `c39c72df` 的 Java、Maven 入口和 Rust 起点 `f5d163d0`，各项唯一变化的引用均为共享 archive.rs 的两处条件编译。文件副本解包器现在可供 Unix 使用，其实现与既有发布器未改。

- `java.vendor-static-archives` 的供应商分支仍限 macOS。仅 Zulu 使用已核对的包内映射，副本来源须为本次归档中已解出的普通文件，保留展开限额和取消。其他厂商不继承该规则。沿用 Microsoft、Temurin 和 Zulu 的原实测及错源、替换目录和跨厂商删除拒绝的反例。
- `maven.static-release-archives` 仍走专用的重复目录解包器，仅放行指定版本的 lib/jansi-native 目录头，入口仍为 bin/mvn。原 3.9.16 及预发布版本识别、来源与收据检查继续适用。无 JDK 布局或文件副本例外。

核对 macOS 和 Linux arm64 来宾的共享测试，指定副本、无效来源、重复目录、资源限额及取消均通过。两项[既有双向实测](../../evidence/macos/language-runtime/java/parity.md)的原始文件与摘录不变。本轮未重跑厂商下载或 Java、Maven 实包安装。

## 2026-12-31 服务治理公共改动复核

本轮由 `governance_platform_pre` 独立复核 macOS arm64，保留原登记键 `runtime_scan_review`。适用项为`java.installed-jdks`、`java.jdk-package-sources`、`java.maven-installed-and-catalogs`、`java.maven-package-sources`、`java.runtime-installations`、`java.vendor-static-archives`、`maven.static-release-archives`。JDK 厂商、Contents/Home 和 Maven 的 bin/mvn 继续分开识别。核对 Jdk 不产生原版目录二元回执，新增错误行回退不扩大删除范围。详见[公共改动增量后审](../governance-shared-post.md)。
