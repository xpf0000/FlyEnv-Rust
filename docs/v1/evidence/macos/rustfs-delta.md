# RustFS macOS arm64 增量验收

2026-12-22，Darwin 24.0.0，NSH 0.8.1 (98b97b1) AppKit 开发宿主，2×。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 c4e5cba7。两个仓库入场均查状态、版本和近五次提交，原版 master 干净。新版 main 已领先 59 次，已有工具箱、Homebrew、主题、文档等改动，未重置或纳入提交。实测使用当前工作区，非干净发行包。a666d213 固定卷身份，fcbf11b2 包含通知和实窗测试，a1e579b2 仅调整长标签，8f4bc1c9 仅补浏览器探针。各次成功实窗均拒绝热重载与第二构建。证据按对应生产实现归属，含提交前同内容工作区，非每项在最终 SHA 重跑。

[历史验收](rustfs.md) 中 c1132ebe 的两版配置保存重启、禁用 Console、日志、TLS、IPv6、预览包解压取消和停机重开沿用。服务命令、健康检查、两流、归档发布和配置解析没改。卷选择格式变化部分重新验证。原版结构来自 Rustfs 的 Vue、共享 Conf/common、ServiceManager 和 VersionManager，模板与事件见[独立前审](../../reviews/rustfs-pre.md)。[本轮实拍](rustfs/delta/) 内 original 为固定提交 Electron 的真实 aside.vue 和内容页，服务状态及 IPC 由夹具提供，未模拟整套侧栏。Common 使用相同 CONFIG。服务列表原版夹具稳定版在前且含 Local 与 PATH，实窗按真实版本排序，路径、备注、勾选和其他侧栏项不同，仅比较布局和交互。

## 可复现入口

在仓库根为当前测试 shell 选用 rustup stable 1.100.1。将两份[官方包](rustfs-upstream.md)分别按摘要核对，解出到临时 ASSETS/版本/rustfs，不设置全局 PATH。每个模式各一次独立应用根。web 需要 NODE_PATH 指向临时 playwright-core 安装，使用本机 Chrome。AX 面板和托盘按顺序操作。以下对应成功命令，退出 0。忽略测试中只运行列出的项。

```sh
export PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable
python3 -B tests/parity/original-renderer/rustfs-probe.py --screenshots-dir "$OUT/original"
# MODE = direct switch live group tray commands frames invalid exit install logs reveal picker files common zhcommon widecommon web
python3 -uB tests/ui/verify-rustfs-delta.py "$MODE" "$ASSETS" "$OUT"
cargo test --offline --locked -p flyenv-rustfs --lib
cargo test --offline --locked -p flyenv-rustfs --test storage
cargo test --offline --locked -p flyenv-rustfs --test document
cargo test --offline --locked -p flyenv-rustfs --test live_release invalid_cache -- --ignored --nocapture
cargo test --offline --locked -p flyenv-application --test rustfs_cache -- --nocapture
FLYENV_RUSTFS_ARCHIVE="$ASSETS/rustfs-1.0.7.zip" cargo test --offline --locked -p flyenv-application --test rustfs_mcp -- --ignored --nocapture
nsh test tests/architecture/StaticController.test.tsx --target macos
python3 scripts/check-wire.py --self-test
python3 scripts/check-architecture.py
python3 scripts/check-migration.py --probe module.rustfs --output docs/v1/evidence/macos/module.rustfs-probes.json
```

库五项原在包测试中通过。真实官方安装使用既有目录数据、实时 GitHub 元数据和资产，未安装系统包。MCP 为临时 HTTP 服务和本地一次性审批。面板由真实 AppKit 和限进程、限目录 Swift AX 驱动。服务和配置权限等反例分别见 storage、document，跨进程执行计数为脚本夹具。未连生产数据，未运行 Intel、其他系统或签名发行包。固定原版不提供独立 mTLS 客户端、数据库迁移向导或 RustFS 旧 Electron 数据自动导入按钮。旧数据覆盖私有副本、原格式配置和路径映射，不能证明任意真实部署可升级。

## 结果


- RFS1 · RFS.core.entry · fcbf11b2 · 空根只预置两行目录，直接进入 Static。失效偏好首开自动选中 1.0.7，未点行即持久化并显示默认 data。
- RFS4 · RFS.core.failure · a666d213 · a666d213 前重开会跟随替换软链。storage 回归现拒绝跳转、同名新 inode、第二安装目录、probe 与被替换的 bin，拒绝时原设置字节不变，重新选择可用。
- RFS6 · RFS.core.scope · fcbf11b2 · c39c72df 的 Rustfs/Index.vue、aside.vue、setup.ts 经服务表、fork 与 MCP 到真实进程。对照同组 MinIO，保留 RustFS 专用 Static、共享配置与独立双日志；使用私有 HOME 和回环端口。
- RFS1 · RFS.ui.frame · a1e579b2 · Common 同一 CONFIG 输入，中文暗色 800 与 1440、英文浅色 1200 整窗分别 2、4、3 列。另测窄窗详情往返、1440 折叠还原。
- RFS1 · RFS.ui.controls · fcbf11b2 · 窄窗横滚后 alias 位移超过 20 点，操作与控制列位移均小于 2 点。选中行可见完整 RustFS 宽字标。Common 的 20 个复选框各出现一次。
- RFS1 · RFS.ui.extras · fcbf11b2 · 五页顺序为服务、版本管理、配置文件、日志、错误日志。版本页只显示 Static，行菜单 PATH 在 Alias 上方，配置页无恢复默认。
- RFS5 · RFS.service.direct · fcbf11b2 · 失效偏好首开直接点行启动，PID 79009 独占 52087、52088，server . 的 cwd 为默认卷，健康、认证 S3 与 Console 可用，停机后两端口关闭。
- RFS5 · RFS.service.transition · fcbf11b2 · 核实 launched.pid 和命令后暂停子进程两秒，启动按钮禁用。运行中错误配置保留 82222 与预览版选择，修正后直接切换 82294。
- RFS6 · RFS.service.consumers · fcbf11b2 · 组控指定 1.0.7 启动 77025，保留预览版选择，侧栏停机。侧栏启动 77930 后托盘停止并释放 51930、51931。真实 MCP 指定版本重启 78707 → 78729，未改偏好。
- RFS5 · RFS.messages.error · fcbf11b2 · API 被占两次均收到一条顶部错误消息，含实际端口，y=16，首次水平中心约 600，旧通知关闭按钮为零。
- RFS5 · RFS.messages.lifetime · fcbf11b2 · 首次手关，再次等 6.5 秒自动消失。SIGTERM 结束 79647，手关退出消息后轮询 3 秒无重弹，再次启动得到 79907。
- RFS2 · RFS.installations.first · fcbf11b2 · 两版空选择未点行自动落盘 preview.1；同根两版有效偏好保持稳定版；单版失效偏好回落稳定版；空根首开版本页。
- RFS2 · RFS.installations.coexist · fcbf11b2 · 实际两版按 1.1.0-preview.1、1.0.7 降序共存，先后核验 PID 76489、76543 和相同 S3 标记。invalid 实窗中 exit 41 行保留红色路径且没有启动按钮，正常行仍可用。非零退出、伪首行和畸形版本由 releases 单测拒绝。
- RFS2 · RFS.installations.path · fcbf11b2 · 私有 profiles 下 zsh -lic 首命中稳定版，env/rustfs 软链、rfslocal 别名文件与实际 --version 相符。实窗未向 PATH 注入 RustFS。
- RFS2 · RFS.installations.rows · fcbf11b2 · 真实行悬停编辑 Local 并按回车写入，菜单进入别名编辑并保存。ServiceTable、InstalledRows、InstalledAlias 对照固定列、坏行与操作对象。
- RFS2 · RFS.versions.catalog · fcbf11b2 · 双行 Static 显示完整 preview.1；MCP list_online_versions 安装后重读 installed=true。公共 StaticVersions 区别空目录与刷新失败，排序单测覆盖复合后缀。
- RFS2 · RFS.versions.change · fcbf11b2 · 无归档缓存下载官方 1.0.7，收据 SHA-256 为 4b8c7cf0…0813f。删除返回再取消仍有收据，确认 Force Delete 后目录消失。
- RFS2 · RFS.static.initial · fcbf11b2 · 实窗 starting 显示下载中 0 B，2× 图 y=587 的轨道无蓝色填充；未知总量已收字节另由 StaticVersions 受控样本覆盖。
- RFS2 · RFS.static.partial · fcbf11b2 · 实网 receiving 显示 3%，y=587 像素行蓝色连续 11 px，含两端轨道 412 px；完成帧 installed 为绿色勾选和卸载。
- RFS2 · RFS.static.cancel · fcbf11b2 · 切服务再返回取消，未发布目录，重试冷装成功。坏 ZIP 摘要不符后丢弃，重取时取消不改相邻缓存。
- RFS3 · RFS.config.persist · fcbf11b2 · document 实测空种子无组及其他用户权限，外改 CRLF 拒绝旧 revision，重读不改 inode，只读失败保留原文，恢复写权限后保留 CRLF 和等号。
- RFS5 · RFS.config.effective · fcbf11b2 · 运行时将 RUSTFS_ADDRESS 改为 bad:port，切换失败原进程继续监听。还原后切换，实际 52346、52347 与认证读取均成功。
- RFS5 · RFS.logs.rotate · fcbf11b2 · 旧文件改名再生成含“日志”的新文件，刷新后取消清空保持内容，确认后新文件零字节、旧文件不变，Finder 选中 rustfs-1.0.7-start-out.log。
- RFS2 · RFS.tasks.owner · fcbf11b2 · Packages 持有下载，重复安装被拒，跨页可取消。控制器卸载重挂与取消合并由 StaticController 覆盖；switch 宿主退出后 51780 与 51781 均无监听。
- RFS2 · RFS.tasks.partial · fcbf11b2 · StaticController 夹具区分发布成功后刷新不全和安装失败；实机 MCP 拒绝缺少短语的卸载，服务仍运行，确认后回收且卷和配置保留。
- RFS3 · RFS.files.write · fcbf11b2 · 真实导入含 ap-south-1 的草稿并另存 rustfs-custom.conf，读回等于导入字节，原配置在显式保存前不变。document 另验同目录及跨目录导出。
- RFS3 · RFS.files.collision · fcbf11b2 · 同名覆盖先取消保留 protected，确认替换后仅目标更新。后端拒绝受管配置、软链、目录与缺父目录，失败未遗留暂存。
- RFS4 · RFS.panels.native · fcbf11b2 · 选择数据卷连续取消两次后确认，落盘 dev/inode 与所选一致，81311 在该卷运行。配置打开和另存各两次取消，再次打开核对目录。Finder 核验选中配置与日志。
- RFS2 · RFS.cache.restart · fcbf11b2 · 独立子进程三次均枚举两个测试版本，累计 --version 执行数依次 [1,1]、[1,1]、[2,1]，仅替换的预览版重探。
- RFS6 · RFS.wire.contract · fcbf11b2 · check-wire 自测匹配 82 个 DTO/枚举及 603 个方法。RustFS 实际 getDataDir 和 webUrl 样本，伪造 setDataDir 与附加参数均被拒绝。
- RFS5 · RFS.console.browser · 8f4bc1c9 · 点击运行态地球后，86778 的 52741 端口新增两条 Chrome 配对连接；独立 Chromium 访问同端口跳转 /rustfs/console/auth/login/，标题 RustFS，密码输入框可见。未提交凭据。
- RFS4 · RFS.volume.object · fcbf11b2 · 默认卷由 1.0.7 创建私有桶并签名写入 shared，停机后 1.1.0-preview.1 在同卷读回原字节；独立验证反向运行中切换，未推断通用降级兼容。

## 反例、复测与边界

- RFS4 旧代码确实跟随替换软链。初测把环境发现数写死为二，改为精确检查两个自建路径。第二次打开同根时触发 inUse，按生命周期释放旧 provider 再开。身份和失败保护通过。旧字符串首次读取只可核当下路径，此前已发生的同名实体替换无法追溯。
- RFS5 占用端口首轮等不到 message-error，定位旧通知。改用 messageError 并按代次报告退出。测试脚本包装会改变 executable，原监管正确拒绝；改查实进程收据再暂停。Rust 代码改动使 direct/exit 与 SegmentCorners 宿主中断，冻结后单独补验。配置和 Finder 首轮也检测到重建，最终 files、reveal 分别在 52498、52556 独立宿主完成，未采用中断成绩。面板脚本第一次在建窗前误调用 step，修正调用次序后验证。
- RFS1 补原版侧栏时 SVG 的 offsetWidth 无值，改读实际矩形，跨宽度前切回 Code 避免继承 Common。1440 从窄窗放大保留折叠，另从常宽进入展开状态。后审发现字段名截断，仅缩 gap 仍截断，改为宽度小于 270 点且键长至少 22 时减内边距。[修前](rustfs/delta/before-label.png) · [修后](rustfs/delta/widecommon.png) · [原版](rustfs/delta/original-zh-rustfs-1440-common.png)。800、1200 针对受影响卡片复测。
- RFS2/6 首轮 GitHub 返回 403 且剩余额度 0，待响应头指定重置后恢复。MCP 用例最初把盘标记误写为 .rustfs，实盘及旧实测均为 .rustfs.sys，修正后核对卸载保留。坏缓存重取验证到取消，正常冷装和历史缓存重试分别证实成功路径。
- 公共探针首轮七套误用 MacPorts rustc 1.86；仅选择 stable 仍被 PATH 首命中覆盖，测试进程前置 rustup 后通过。[八套结果](module.rustfs-probes.json)。RustFS 与应用新增测试 Clippy --no-deps -D warnings 通过。ohmyrust doctor 无 blocking，deps 列 32 个重复版本组。audit 改前和改后均报全仓 386 个错误，RustFS 只有 settings.rs 和 releases.rs 原有 RAW_BOOL_PARAM 警告。nsh check 两次均在起点已有 Neo4j/Module.tsx:76 ProcessStatus.generation 报 TS2339，未修改该模块。以临时 tsconfig 继承根 .nsh/tsconfig.json，include 仅 src/modules/RustFS 下 ts 和 tsx，使用相邻锁定的 TypeScript tsc -p 检查及实窗开发构建通过。

### 服务和版本栏地球按钮

macOS arm64，RustFS 1.0.7，中文浅色 Retina，ImageMagick。运行 `python3 -B tests/ui/verify-rustfs-delta.py icons "$assets" "$shots"`，其中二进制在 `$assets/1.0.7/rustfs`。启动服务后分两档悬停，再停止服务。原服务按钮实测 36×26，图标偏右。改用公共 32×32 按钮后，两个 20 点图标墨迹中心与悬停背景中心在两轴偏差均不超过 1 物理像素。

| 窗宽 | 服务控制台 | 版本主页 |
| --- | --- | --- |
| 1451 | [服务](rustfs/delta/rustfs-web-1451.png) | [版本](rustfs/delta/catalog-homepage-1451.png) |
| 800 | [服务](rustfs/delta/rustfs-web-800.png) | [版本](rustfs/delta/catalog-homepage-800.png) |

共享版本栏移除来源标签旁的 24 点宽度覆盖，影响复用此入口的模块。verify-shared-tables.py 仅跑布局及滚动部分，跳过写系统剪贴板，英文浅色 800/960 与中文深色 960 通过。RustFS 范围 tsc 和架构检查通过。全局 nsh check 仍报 Neo4j/Module.tsx:76 的 ProcessStatus.generation 类型错误，本次未改动该模块。
