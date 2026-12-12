# macOS Qdrant 独立后审

**APPROVED**。审查人 `/root/rnacos_post`。仅批准 [主清单](../modules/qdrant.md) 中 `qdrant.server-lifecycle` 与 `qdrant.sources` 的下列已验路径。四个初审问题均经修订复验。对照固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、[Q1–Q8 独立前审](qdrant-pre.md)、原生服务 `4b23bf6`、实测记录 `78b779c` 及其后主线接入的实际工作树。以下证据限 macOS arm64。应用窗口由主线运行，我独立检查截图、脚本、结果和改动，另直接复跑了预编译程序与主线生成的测试产物。

## 初审 CHANGES_REQUESTED 与独立复现

1. **Q6 首次绑定失败。** 初版只在所有监听及 HTTP 就绪后执行 remember_data。私有目录用 1.18.3 的程序副本、原版模板改为关闭遥测和回环。host 为 127.0.0.127、端口 58598 和 58599 时，PID 7656 返回 os error 49，退出码 1。已建 .qdrant-initialized、snapshots、storage 下的 aliases、collections 和 raft_state.json。只修正 host 和端口，PID 7683 在 127.0.0.1 的 58601 和 58602 监听，/readyz 返回 200。初版对这批文件按未知数据库拒绝重新启动。服务程序写入时序由直接运行证实，拒绝逻辑由原生源码核对。
2. **Q5、Q6 加载了未识别的配置层。** 初版 settings.rs 对文件名 local、development 和 production 大小写敏感。macOS 实机私有 1.18.3 使用 config/config.yaml 的端口 58732、目录 ./storage，另有 config/Local.yaml 的端口 58734、目录 ./other。两份配置都明确使用回环并关闭遥测。PID 8399 的 lsof 显示实际监听 58734 和 58733，建立了 other，未建立 storage。相邻 config.json、config.yml 和 config.toml 的独立实验仍沿用 config.yaml，没有据此扩大禁用范围。
3. **Q5 保存后重启。** 保存时只改绑定地址并复用端口，原预检会跳过占用中的端口。若此时地址不可用，旧实例先退出，新的启动失败。重读时磁盘配置已变，旧快照不能用于恢复。应在停止前验证变化后的显式 IPv4 地址，保留已经成功写入的内容和原实例。
4. **Q4 仪表盘仅缺入口。** 原版历史 3c11196e 针对 static 已存在但没有 index.html 的情况。初版只修复不存在或空的目录，官方资源尚在但缺入口时永远报错。要求不覆盖未知内容，在确认同一批官方文件时安全补齐入口。

## 修订及复验

- Q6 的 `storage.rs`、`service.rs` 修订（Git 对象 58042ba、d79f09e）仅为本次新建或已确认空的存储记录安装根、storage 和 snapshots 的设备号及 inode。启动退出后有本次启动记录、子进程已经回收、Raft 状态与目录有效且原始身份一致时，才接纳该库。原有外部非空库、同名替换、链接和缺失目录仍会被拒绝。
- Q5 的 `settings.rs` 修订（2481588）对额外配置层名称忽略大小写。已有 Local.yaml、DEVELOPMENT.YAML、Production.yml 用例。运行中的目标改到另一个明确 IPv4 地址时，先尝试使用空闲端口绑定该地址。拒绝后保留原 PID、新配置和向量。首轮复跑 4/5，保存回归使用重复启动前的旧世代，命中 superseded，未走到预期的 listen。修订后改用最新状态的世代，保留原有过期请求断言。
- Q4 的 `web_ui.rs` 修订（a4985c3）保留 v0.2.13 固定 ZIP 摘要核对和同卷暂存。对仍有 manifest.json 且仅缺入口的目录，逐项比较目录名、文件类型、长度和内容，再以不覆盖方式创建入口。多出未知文件时保持原目录。有效仪表盘再次进入不改入口身份。已有不可信目录不作为当前服务资源，错误进入本次 stderr，数据库可独立运行。
- 独立使用临时 HOME、TMPDIR、FLYENV_DATA_ROOT、QDRANT_TEST_ROOT 和官方 ZIP，两个程序均只复制可执行文件。版本为 1.17.1 和 1.18.3，运行中仅启用回环，telemetry_disabled 为 true。已用 `shasum -a 256` 核实 ZIP 为 `46bb39569f46dd578a8060e91ce972e4feb92f1b2439fc4e63b1909e055914b7`。执行 `server-9eec6638fdf03eea --include-ignored --nocapture --test-threads=1`，修订后 5/5 通过，12.45 秒。
- 首启错误实际创建数据库，修正后重开 PID 10134，端口 59141 和 59142，写入及读取向量 18。另一组端口 59149 和 59150，PID 10244 的 1.17.1 通过三秒存活及 dashboard HTML 比对，地址无效和端口冲突保留原进程。故障候选退出后旧成员恢复到 10321 并查回向量 17。1.18.3 切到 10415，在 static 含未知文件时仍正常运行并记录资源问题。按保存世代重启到 10468，查回向量 18。移走另一个安装的 storage、raft_state.json、collections 和 snapshots 均阻止切换并保留当前 PID。复原后切回 10492，重开具名 10586，分别查回原向量。退出后两个端口均已释放。
- 用 FLYENV_QDRANT_WEB_UI 指向同一 ZIP，执行修订后的 `flyenv_qdrant-3bbf6875a861eeb2 --include-ignored --nocapture --test-threads=1`，6/6 通过，2.83 秒。含补入口和未知文件、目录资源变更、发布与移动后资源身份、额外文件和配置数据库阻止删除、发行资产标识。直接运行的程序均退出，已清理本轮独立复跑的程序、资源和数据副本。

## 原版与主线接入

- **Q1、Q2**。核对 `src/render/components/Qdrant/{Module.ts,Index.vue}`、fork 的 Version 与 Qdrant 模块、原生组合根和服务表。数据库第 13 项，五个顶层页签，运行时 Web 按钮，版本文字不另切换目标。探测在程序所在目录执行 --version，保留批次、成功指纹和按路径去重。同版多路径、跨进程热命中、失败重试和换包失效由上述集成回归覆盖。
- **Q4、Q6**。核对 3c11196e、4ce79270 以及 `043533fa` 的 `scripts/qdrant-test.ts`、`scripts/service-spawn-smoke.ts`。原版固定资源、按目录补齐和真实无参数启动均可追溯。当前传入绝对的 QDRANT__SERVICE__STATIC_CONTENT_DIR，在程序父目录启动，以实际进程组、监听和 /readyz 确认就绪，停止使用 SIGINT。旧版脚本本轮只读取，实测是新版调用链。
- **Q5、Q7**。用 cmp 确认 config.default.yaml 来源模板与原版 `static/tmpl/All/qdrant-config.yaml` 一致。仅启动补配置，已存在的默认文件保留。按安装、程序身份及文件摘要拒绝过期写入。两份日志绑定选中完整版本。原生共享文件层核对私有文件、句柄和路径身份，换代后旧游标不能清空新文件。原版 3fb3ea4a 固定指向 6333，新版以运行程序实占的 HTTP 端口为准，打开前再次比较 PID、目标及世代。
- **首轮窗口**。核对 J2pWjHez 的六张图、`tests/ui/verify-qdrant.py --service-only` 和 11 组通过步骤。1200 × 800 pt、英语浅色。选中 1.18.3 的停止与运行态、缺失配置、已保存 YAML、标准输出和错误日志。缺文件时保存禁用且文档入口可用。两窗口共用 58208 和 58209，第一次依次为 1.18.3 的 PID 6827、1.17.1 的 6863，重开后顺序反向为 6936、6962。两版都取得实际 dashboard 页面及各自的向量。保留 PID 状态条和原生搜索刷新。该轮未执行版本页。
- **视觉复核**。另查原版同数据 ipc 七图及其 DOM 日志。服务页两版数据、当前选择及运行按钮、配置文件、输出和错误内容一致。原版缺文件最终为空，因原版非严格读取回空字符串可能晚于本地化提示。原生保留该词典提示和五个文件按钮的禁用状态。原版 `src/render/style/index.scss` 在非当前行悬停时显示启动按钮，原生共享表常显。原生还有 PID 状态、选中底色、文件工具和编辑器缩略图差异。只核对模块区，原版探针不含完整左侧导航。
- **真实资源**。另从已校验 ZIP 仅解出 dist 并在临时安装中按原版命名为 static。1.18.3 PID 13129，仅回环 59476 和 59477，关闭遥测。/readyz 返回 200。HTTP 读取 /dashboard/ 后再请求 HTML 引用的 assets/index-C3k9zy-X.js 和 assets/index-BG9q9yEd.css。三份内容均与 ZIP 解包结果逐字节一致，脚本 5,114,844 字节，样式 133,476 字节。SIGINT 退出码 0，已清理临时副本。未在浏览器执行脚本。
- **Q3、Q4**。核对 [Static 验证记录](../evidence/macos/qdrant-static.md)、`github_release.rs`、`managed_zip.rs` 和模块的 `packages.rs`、`releases.rs`。仅接原版 Static，保留 tar.gz 后缀、URL、架构、一小时非空缓存和按真实程序复核。摘要来自 GitHub 版本标签的唯一匹配资产。下载、校验、解包、可执行文件版本、Web UI 准备和发布由一个 Transfer 持有。补资源失败保存主程序成功结果并通过 warning 通知。旧 ZIP 及 R-Nacos 的 .tgz、随包配置检查继续使用已有规则。清理前重复核对程序、收据和资源身份。含 config、storage、snapshots 或未知文件时在停服前拒绝，不能用纯净安装卸载测试推断已初始化数据库可直接删除。
- **共享验证**。检查主线 `qdrant-regression.log` 中 43 个跨桥类型、106 个模块操作、架构边界与负例，`qdrant-catalog-ui.log` 的 StaticController 发布警告、卸载页面及刷新失败回归。未另跑 NSH 或修改生成物。

## 受管发行包与完整窗口复核

- **Q3、Q4**。主线 Git 对象 releases.rs 8c04a94、packages.rs aebeb2f。对两份官方归档独立执行 shasum -a 256，ZIP 同上，1.18.3 arm64 的 tar.gz 为 `0cb040a261035c316779bd7b4cca2e6ab39faf62640d6918bbbe320e2a9a6547`。与 GitHub 资产摘要和 qd-archive.log 一致。核对 verified_tarball_install_discover_and_remove_before_initialization 的断言和结果，15.74 秒通过，预置缓存零下载、warning 为空，实际发现并移除、失效确认拒绝、安装世代 0 → 1 → 2。qd-bind-retry.log 对应主线 6 项单测及 5 项集成测试全通过。
- **Q1、Q3–Q7**。核对 verify-qdrant.py（920a605）、NG30otts 的 run.log 和九张截图。16 组步骤通过。相同窗口、主题及语言下，双版本停止、运行、缺失配置、⌘S 后的配置及两份日志与首轮一致。59971 和 59972，第一窗口 PID 14474、14544，重开后 PID 14623、14653。四次核验就绪、gRPC 端口连接、仪表盘入口及向量。两次停止均释放端口并清除 PID 文件。配置在停机时保存，运行中重启失败由独立服务测试覆盖。
- 对照原版 Static 图，首屏十个版本、单来源、链接、版本及安装列相符。外部同版运行时，本机包仍可安装。剪贴板内容与 1.18.3 官方 arm64 链接一致。预置包安装后可执行且仪表盘入口内容相同，配置尚未创建。勾选标记与 Uninstall 显示，服务页同时可见两处 1.18.3。输入短语末尾多空格时禁止提交，返回并取消保留目录。再打开时输入框为空，输入精确的 Force Delete，确认框显示受管目录。删除后归档摘要、当前外部选择与两个库的 raft_state.json 均保留。脚本没有在删除后再跑向量查询。
- **Q8**。核对 c9264299 与原版 Base 的配置和日志列表。主线 wire 覆盖扫描、偏好、停止时 Web URL 为空、拒绝附加 URL 和配置缺失不建目录。MCP 生命周期、指定版本安装、两份配置和两份日志的存在标记仍待独立端到端验证。

## 范围及保留项

测试限定回环并关闭遥测，原版模板保留 0.0.0.0 和默认遥测。未知数据库、身份不符或仅部分初始化的目录可能需要人工核实。此轮不验证外部旧库迁入、自定义存储、离线数据内容完整性、集群或 TLS。成功写盘后如重启失败，已保存内容保留。包含配置或数据的包不作自动删除，同路径人工删库后重装的恢复流程未验。

1.2.2 缺发布方摘要，安装会被拒绝。未验证客户端完整在线下载、应用代理、实际浏览器执行、Finder 和文件面板、托盘和启动组、运行中窗口保存重启、长期日志轮转、Intel Mac 或签名发行包。模块总体与 V1 验收仍按主清单追踪。
