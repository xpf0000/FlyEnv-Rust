# Neo4j 单目标增量验收

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 92518ba5。macOS 15.0.1 arm64 2×、NSH AppKit 开发宿主、Rust 1.100.1、Community 5.26.35。起点 main 领先 33，本轮不含原有 Homebrew、工具、主题和其它未提交改动。运行使用该工作树，不将其视为干净检出或发行包。当前服务与目录身份检查 a22d786d，配置后端和 Java 复用原路径；冷传输 f663bd2e 之后仅调整了受管 data 初始化与启前验证，不影响下载和发布。冻结宿主 SHA-256 为 3caffc792e59b78bd942ca69864098ddb1ace4088376ebac88745bee205fdf6b，Neo4j/Module.tsx 为 bfa4b22cfb3cb99ecd0c47f9d24f679bc8f2c07900c88f0a1585649aed43203a。预置目录的状态与真实远端归档分开。

- [旧实机](../../neo4j.md) 对应 2914ef44。保留两代官方版本、中文路径兼容、四路日志、Browser 真外开、双语选 Java、运行中卸载后数据保留的证据。新改动不改变版本策略、外开成功分支、日志对应表、卸载删除范围。新服务链和数据根另验。
- [绑定与重挂](../../neo4j-bindings.md) 和[外部安装与独立旧库](../../neo4j-consumers.md)区分版本夹具、真 JVM、同路径副本和完全独立建库。f7c5a3a6 对应 Java 绑定和双外部安装。原偏好没有 localForage 绑定导出。未对真实用户根执行导入。
- [公共回执](../../module.neo4j-probes.json) 8 套。最初 PATH 命中 rustc 1.86，另一次 ConfigScrollbar 冷编译超时。按 README 使用 rustup 且共享已预热的构建目录。SegmentCorners 第一次用新工具链时 Rust 代码变更导致 WebSocket 中断，单独以 --only SegmentCorners 复测通过。公共探针证明控件或控制器行为，业务效果另列。
- 第一次 Static 点击后成功取消、重试和撤销删除，日志出现热更新，舍弃冻结结论。将 App.tsx、nsh.json、src、assets、plugins、contracts、tests、rust-toolchain.toml 和 .nsh/rust/Cargo.lock 复制至临时目录，ext 软链指向当前 checkout 的 ext，沿用原绝对 CARGO_TARGET_DIR。漏拷 plugins 和 contracts 时导入失败，补齐后使用独立实例。每次驱动拒绝重建，测试目录、回环端口和密码均临时创建。首次服务链因虚拟化侧栏未滚到启动组而中止，补滚动。第二次因新增 Rust 测试时宿主重载中断，目录保护合入后冻结运行通过。
- 原版宽度扩展用 `python3 -B tests/parity/original-renderer/neo4j-probe.py --service-widths --screenshots-dir OUTPUT`。通过隔离 Electron 加载原版 Vue 和三版本数据，侧栏保留共享宿主几何，未操作原版系统服务。原版 wrapper 实测 134×24，Java 表头 160。
- 质量检查按影响运行。ohmyrust doctor、deps 退出 0。audit 退出 2，工作树 388 个既有 error，Neo4j 仅 service.rs 的 clone 密度警告。未执行工作区 gate、打包和其他架构验收。

## 复现

```sh
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export CARGO_TARGET_DIR="$PWD/target" CARGO_INCREMENTAL=0
cargo test --locked -p flyenv-neo4j --lib
cargo test --locked -p flyenv-neo4j --test cache -- --nocapture
cargo clippy --locked -p flyenv-neo4j --all-targets -- -D warnings
python3 scripts/check-migration.py --probe module.neo4j --include files --include panels --include dependency --include cache --include wire --output /tmp/module.neo4j-probes.json
python3 -B tests/ui/verify-neo4j-delta.py cancel "$OUTPUT/cancel"
for mode in service frames files logs reveal
do
  python3 -B tests/ui/verify-neo4j-delta.py "$mode" "$OUTPUT/$mode" --archive "$FLYENV_TEST_NEO4J_ARCHIVE" --jdk "$(/usr/libexec/java_home -v 21)"
done
```

以上 UI 命令在冻结工作副本运行。service 的启动、监测、切换由 InstalledController、Neo4jModule 和 OwnedService 持有。停止等实际 JVM 和两端口退出，启动失败不接管占用端口。Static 下载由 Packages 持有，取消终止且不发布，成功后独立刷新。8 个模块单测通过，缓存套件 2 个测试通过，Clippy 退出 0。缓存第二轮增加 PATH、别名和 Cellar 目录来源，未改变生产扫描器。

## 补测与边界

配置与初版裁剪 87253859，驱动 72a217ea。Module.tsx SHA-256 为 07b3a1abf7dca6866e0081e08c3f40989d7758cd5b5a18f6e14bc1e89b126ea9。宿主未改。前述哈希和服务实测属于 a22d786d。其后 TSX 仅为配置工具指定 config 及行内裁剪，未改 Java 候选、启停、文档保存和原生面板。按上面的循环另跑 commands、overlap。recovery 与 cancel 参数相同。missing 使用进程级隔离：

```sh
/usr/bin/sandbox-exec -p '(version 1)(allow default)(deny file-read* (subpath "/Library/Java/JavaVirtualMachines")(subpath "/opt/local/Library/Java/JavaVirtualMachines"))' python3 -B tests/ui/verify-neo4j-delta.py missing "$OUTPUT/missing"
nsh test tests/architecture/Installed.test.tsx --target macos
nsh test tests/architecture/StaticController.test.tsx --target macos
node --experimental-transform-types --test tests/architecture/config-restarts.mjs
cargo test --locked -p flyenv-core --lib download::task::tests
cargo test --locked -p flyenv-core --lib files::tests
cargo test --locked -p flyenv-core --test config_exchange --test log_rotation
FLYENV_WIRE_SAMPLES=/tmp/neo-wire.json cargo test --locked -p flyenv-application --test wire
python3 scripts/check-architecture.py
```

- UI 实例按顺序独立运行。旧图 rows-960 发现固定列被盖，单改 zIndex 和外层 overflow 未解决，改成裁到固定列左边界。overlap 首次承接折叠态，改成主动展开再断言。新版三行与原版比较按版本、有效性、主题、语言、服务状态与视口配对，具体路径、JDK 候选、备注与别名内容不逐字等同。详情和命令另用实际安装。5.22 在原版可能显示 EXT，新版不为未验证的程序开启 PATH 或别名，保留不支持提示及路径信息。运行时 Browser 的短暂等待按代码复核，未单独抓到瞬时画面。
- 日志与配置 Finder 分开以私有标记确认，关闭新窗口。原配置曾两次失败，传目标后通过。面板复开曾因测试传不存在文件和 AX 查询耗时失败，改用已有输入与焦点查找。commands 初断言误将安装根写成 bin，核对 slots 后更正。recovery 第一次读到空数组，改等写回非空再验。未改真实登录配置或系统 JDK。
- Installed 与 StaticController 各 1 通过，重启策略 3 通过。核心下载 4、文件过滤 5、交换 1 和轮转 2 通过。架构通过。模块 cargo fmt 和本轮 Rust 文件 rustfmt 检查通过，工作区 cargo fmt --all --check 在 composition.rs 等非本轮文件失败，ohmyrust audit 复核仍为 388 个 error。受管目录变动后补跑 managed_files_use_verified_distribution 通过。无跨桥字段、注册、发布资源更改，不执行跨平台、发行打包或全量 L3。真实机器未安装 Homebrew 或 MacPorts 版 Neo4j，Cellar 来源用临时布局。原版 localForage 绑定须在新页面重选。旧库仅用离线副本。默认 data 检查不会给外部自定义目录或跨进程替换提供永久身份保证。

最终生产 2111be14。后审在悬停时发现 Env 勾选透过固定列，只给选择裁剪的提供方按右侧剩余列宽截断触发器。对照 [点击前](before-click.png)、[冲突时](after-click.png)、[横滚后](popup.png)、[缺 Java](missing.png)、[Java 入口](java.png)、[命令](menu.png)、[实际目录](live.png) 与 [目标版本](target.png)。四档原版图为 original-en-neo4j-service-宽度.png，新版为 rows-宽度.png。

### 最终影响回归

2111be14 仅影响触发区。冻结副本与当前 4 个改动 TSX/TS 文件逐字节一致。复跑 overlap、commands、frames 通过。在 960 点按启动、悬停不再透出 Env、滚动后 Java 弹出正常。ServiceManager 未启用 clipTrigger 的行不增加裁剪层。BusinessProviders.test.tsx 通过，命令环境 command-environment.mjs 通过。上方公共探针追加 `--only InstalledAlias --only InstalledRows --only ServiceTable`，8、3、3 项分别通过。其余 5 套未受影响。

下列合并断言的 revision 是关联改动或复核点。dependency.cold 的真实连接、messages 与 service 来自 a22d786d，缺 Java 跳转在 87253859。static.cancel 的离页取消与重试来自 f663bd2e，实际空目录与坏归档恢复在 72a217ea。配置面板在 a22d786d，Finder 修复在 87253859，按 config 目标恢复默认值及保存于 overlap 复核。NEO1 的 UI 宽度及 NEO2 的 PATH 以 2111be14 为准。共享测试使用仓库现有实现，不据此认定任何其他目标已迁移。

## 逐项观察

- NEO1.core.entry · a22d786d 首开仅提供官方外部目录，Service 自动选中实际 bin，未点行，随后凭该选择写配置并连通数据库。
- NEO5.core.failure · a22d786d 占住 59113 后两次启动均失败，释放后同一行启动成功，PID 48621 持有两端口。
- NEO1.core.scope · 2111be14 固定原版、独立数据根和宿主，复用服务表、错误消息、配置、日志和 Static，只有 Neo4j 启用触发器裁剪。
- NEO1.ui.frame · 2111be14 英文浅色三行 2026.11.0、5.26.35、5.22.0 全窗比较 800、959、960、1440。侧栏 45 与 280，960 允许手动展开，另验 1200 和实际详情返回。
- NEO1.ui.controls · 2111be14 960 展开原位按启动显示端口错误，横滚后可展开 Java 并按 Esc。无兼容 JDK 时点安装按钮进入 java-tabs。
- NEO1.ui.extras · 2111be14 正常行菜单 PATH 在别名上方，主标签 Service、Version、Configuration、Log，版本仅 Static。停止与运行无重复服务页脚。
- NEO4.files.write · 87253859 导入 Input.conf 后导出至 Neo4j-Export，逐字节等于导入草稿。点击保存前实例文件始终保留原文。
- NEO4.files.collision · 87253859 同名 neo4j-custom.conf 预写 protected，取消保留，Replace 后与输入一致，配置源未变。
- NEO4.panels.native · 87253859 Open 与 Save 分别连取消两次，真实选择后分别重开到输入目录和 Neo4j-Export。Finder 以私有标记确认选中 neo4j.conf 和 neo4j.log。
- NEO5.service.direct · a22d786d Service 行启动真 JVM 48621，私有 HTTP 59112、Bolt 59113 均读到 52635，未认证 HTTP 返回 401。组重开 JVM 49394 读回同值。
- NEO5.service.transition · a22d786d 启动时切日志返回，同代无重复底栏。精确核对两监听与命令后 TERM，退出回收后允许启动组重开。
- NEO6.service.consumers · a22d786d 创建 Graph 组并按所选 bin 启动，隐藏主窗后点 tray-service-neo4j，10.744 秒后 JVM 49394 和两端口均回收。
- NEO1.messages.error · a22d786d 真实 Bolt 冲突时窗口顶部 y=16 仅一条英文 Neo4j 端口消息，旧 notice-close 为零，水平居中。
- NEO1.messages.lifetime · a22d786d 先手动关闭再触发，7 秒后提示为零。JVM 意外退出出现独立消息，4.2 秒后不重弹。
- NEO5.database.empty · a22d786d 新根首次仅配置初始口令，无预建图，第一次启动后才经客户端写入并读回 52635。
- NEO5.database.existing · a22d786d 独立 neo4j-admin 在应用根出现前导入 offline-52635，离线副本两次只查询均读回 offline-52635，备份树摘要不变。
- NEO5.database.guard · a22d786d 移走默认 data 后读配置和日志不再重建。缺失、替换目录和符号链接均拒绝，precious 摘要未变，恢复后读回成功。
- NEO2.installations.first · 2111be14 失效偏好自动回落 2026.11.0，空偏好单行直接选中，已有偏好 community two 保持，无安装进入 Static。
- NEO2.installations.coexist · f7c5a3a6 两套带空格路径的同版 5.26.35 均识别，指定 community one 启动而偏好仍为 community two，停错返回 superseded。
- NEO2.installations.path · 2111be14 私有 zsh 登录首命中解析回实际 bin，graphlocal version 返回 neo4j 5.26.35，应用 env 链接指向安装根。
- NEO2.installations.rows · 2111be14 800 点横滚 300 后 Alias 左移超过 20，Service 和 Action 位移均小于 2 点。备注 Enter 保存 Local，详情可关闭，别名落入私有目录。
- NEO2.versions.catalog · 72a217ea 空缓存触发在线目录刷新，74 条三段版本经数值降序去重核对，2026.11.0 至 5.23.0，索引 33 为 5.26.35，实际滚动点击该行。
- NEO6.versions.change · 2914ef44 中文 Static 二次确认卸载运行中的 5.26.35，安装消失，配置、非空图文件和日志保留，两端口释放。
- NEO2.static.initial · f663bd2e 真实传输 starting.png 首帧下载中 0 B，无填充。未知长度计数另由下载任务测试验证。
- NEO2.static.partial · f663bd2e receiving.png 显示 2%，2× 图轨道 412 像素已填 7 像素，即 206 点中 3.5 点。发布后 receipt 摘要匹配。
- NEO2.static.cancel · 72a217ea 下载离页再返回后取消，包目录不存在，重试发布且撤销删除后回执仍在。另将缓存写成 bad digest，重取归档与发布回执均匹配官方 SHA-256。
- NEO3.dependency.cold · 2111be14 首次未访问 Java 页，自动选 21 并连通 Bolt。缺兼容候选时跳转 Java，旧手选在缺失及重挂复验后保留。
- NEO4.config.persist · 87253859 原配置保留 import，默认副本不存在时禁用。草稿恢复后保存精确比对，双安装重开仅追加一次 run，旧 revision 冲突由文件测试覆盖。
- NEO4.config.effective · a22d786d 磁盘 HTTP 与 Bolt 对应真实监听 59112 与 59113，重开后两端口及认证查询仍有效。
- NEO4.logs.rotate · a22d786d neo4j.log 改名再写 rotated-日志，刷新后取消清空保留，确认后仅新文件为零，旧文件仍为 old file。
- NEO5.tasks.owner · a22d786d 服务切页保留任务，组启动与托盘停止同一实例。Static 取消后不发布，核心验证取消释放 staging 和迟到提交互斥。
- NEO2.tasks.partial · 72a217ea StaticController 在卸载视图后保留任务，发布成功后刷新失败单独报告，重试刷新不重复发布。
- NEO2.cache.restart · a22d786d 同根三次独立进程探针累计 [1,1,1]、[1,1,2]、[2,1,3]，只替换首个成功程序，失败项每次重试。
- NEO3.wire.contract · a22d786d 真实序列化 javaBindings、setJavaBinding、webUrl 参数和结果通过，未知 bin 与额外 port 拒绝，重渲染 Wire.ts 无差异。

### NEO1.ui.controls · Java 箭头补验

用户反馈下拉箭头偏低。Neo4j/JavaColumn.tsx 将依赖字体基线的 ⌄ 换成已有 Element Plus ArrowDown.svg，12×12 点图标与文字按行居中。基于 d5f85d23 的 AppKit 隔离副本按 frames 方式设置中文浅色 1451×948，使用三条版本夹具 2026.11.0、2026.07.1 和 2026.06.0。检查[三行实拍](java-arrow-zh.png)，点首行展开并等待 Java 21 候选，按 Esc 关闭，两个步骤通过。仅复验触发器外观和交互。

### NEO1.ui.controls · Java 箭头开合

原版 Element Plus select.scss 的 caret 从 0° 转至 180°，时长取 var.scss 的 0.3s，默认 ease。沿用上面的中文三行夹具，AppKit 实测打开、Esc 关闭、重开并选择候选后关闭。普通截图只捕获终态，另在隔离副本用 AnimatedValue.getValue() 采样，展开后约 50、140、350 ms 分别为 20.27°、119.95°、180°，Esc 收起后为 159.73°、46.59°、0°。采样代码仅用于验证。启用系统减少动态效果时直接设置终值，此分支未切换系统设置实测。
