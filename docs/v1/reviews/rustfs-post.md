# RustFS macOS 独立后审

固定原版 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。核对 fork RustFS、共享 ServiceStart、ModuleInstalledItem 与 d6feaa215 的 macOS 适用断言。测试使用两份官方 arm64 ZIP，先投放私有缓存，生产 VersionProvider 再通过 GitHub 正式发行元数据验证归档并依次完成检查、解包、发布和回收。单个归档不经系统包管理器重新构建。审查者 `rustfs_backend_check`。所有写入发生在私有数据根。

| 证据 | 实际结果 |
| --- | --- |
| RFS2 官方安装与取消 | 1.0.7 和 1.1.0-preview.1 的原始 ZIP 均经生产 VersionProvider 正常安装，其 Catalog 记录实际 managed/receipt 和完整版本。最初独立取消在预览包展开至 9,860,413/889,691,208 B 时发生，0.008 秒到达 Cancelled。未发布目录或收据，暂存清理，现存文件保留。同一归档直接重试成功并带收据正常卸载。两次附加回归分别在 10,150,510 B 和 11,298,650 B 时取消，0.015 秒和 0.008 秒到达终态。 |
| RFS3 配置 | 无安装时可读真正的空 `rustfs.conf`，default 返回空且磁盘没有 .default。真实 release 启动前后通过 ConfigProvider 保存原始配置，revision 变更，未知键中等号与注释原样保留。正常 UI 双态的视觉复测另立记录。 |
| RFS4 独立目录 | 仅对已经探测的 bin 赋值。未选版本共享组控入口可读取该 bin 的私有映射。选定目录使用带空格、中文和单引号的真实原子路径，进程参数为 `server .`，数据只进预期目录。运行中改映射后旧 S3 对象仍从旧目录读取且候选目录保持空。完整关闭再创建 provider 后原路径恢复。原版 Node 的路径求值在触碰文件系统前会消去不存在的中间目录与 ..。补齐后两份实际包都从所指的旧安装相对目录读取临时凭据和 TLS 证书。 |
| RFS5 服务与失败 | 两份实际包各自通过真实签名写读，未认证和错误签名 403。两个监听均由当前子进程独占，Console 导航 HTTP 302 /rustfs/console/ 到真 HTML 200。一个新 Console 端口被本次测试另一个进程占用时，配置重启保留旧 PID 与对象。无效 TLS 目录真正启动失败，同一安装的已有进程恢复并可用同一对象。 |
| RFS5 TLS、地址及诊断 | 预览版在基础实现以 TLS 启动时，生产 provider 返回 Running 后实际 /health/ready 返回 503。调整后对已经核对归属的同一 TCP 连接匿名检查 HTTPS readiness，两个版本均在 Running 返回后立即得到信任本地临时证书的 HTTPS 200 和真实 Console 302。官方相同标签的省略主机语法解析 IPv6 wildcard，两份官方包迁移后分别以两个 `[::1]:0` 输入得到不同且已核对归属的实用本地端口，S3 与 Console 均响应。密钥文件内容未出现在 argv 或两流日志中。原版自由文本还支持 Vault token、KMS master key、RPC secret，补长任务 stderr 的值和字段名过滤。 |
| RFS6 重开与卸载 | 两份实际包均由共享 Save restart 正常停旧进程，用配置禁用 Console 并保留对象。shutdown 后原端口关闭。新 provider 可继续按保存的路径启动，真正运行时走带两阶段版本标识的卸载，完成后包目录与监听消失，原卷、配置和两流日志保留，独立 runtime 暂存为空。原版全局 MCP 的跨模块实际集成不由此证明。 |

四项库测试通过。仓库内的真实预览包取消与重试回归见 [live_release.rs](../../../crates/modules/rustfs/tests/live_release.rs)。真实 provider 的 TLS、IPv6 与目录证据在[实机索引](../evidence/macos/rustfs.md)。Intel 运行、冷下载、显式 mTLS 联机及共享 MCP 用户入口继续验证。

[官方 1.0.7 地址函数](https://github.com/rustfs/rustfs/blob/1.0.7/crates/utils/src/net.rs) · [官方 1.1.0-preview.1 地址函数](https://github.com/rustfs/rustfs/blob/1.1.0-preview.1/crates/utils/src/net.rs) · [RustFS 状态检查](https://docs.rustfs.com/en/operations/status-check) · [RustFS 环境变量](https://docs.rustfs.com/en/reference/environment-variables)

## 独立视觉复核

审查者 `rustfs_native_check`，逐项核对 Rustfs 的原版 Index、aside、Config、Logs、公共 Conf 与两种主题。

最终正常入口的运行日志与 56 张原生实拍覆盖两种外观、空页和两份官方 arm64 包。预览版 EN/保存重启/ZH PID 为 37324 / 37390 / 37504、API/Console 为 59360/59361。稳定版 PID 为 37729 / 37803 / 37913，端口为 61060/61061。两份实包通过预检占用、签名对象写读、配置保存后真实重启、关闭 Console 后仅保留 S3、设备路径及对象内容重开、短日志与运行态卸载。最终进程已退出，记录无失败。浏览器按钮以正常 AppKit 点击并通过浏览器请求头验证真实跳转 HTML。浏览器标签继续验收，实际系统选目录由下方独立复测覆盖。

两种语言在真实照片中完整显示原 SVG 字标，在 30 点方框内按原图 1558:260 比例绘制，运行时绿，停止时保留共享前景色。中文暗色原版及 Native 约在 y686 停止绘制 Common 可滚动输入卡，保留至 y710 底栏的 24 点固定边距。Common 禁用源文字输入与卡体已有清晰色块区分，Native 测点 RGB 58/60/60 vs 48/51/69。原版 RGB 50/52/52 vs 53/58/78。实拍并非逐像素相同，原版分隔线、浮起阴影和部分字体边缘仍有区别。Console 左组和正文列均保留原有次序。英文 Data Directory x448.5 vs 原版 448，中文两侧均 x212.5。运行中长路径保持单行且末端 Edit 仍在卡头以内。绿色 globe 与原版两边误差分别不超过 0.5 点。[对应色值与像素记录](../evidence/macos/rustfs/native-final-paired.log)。本次发现的模块专属三项可见回归均复查通过。共享编辑器缩略图在独立工作包核对。

## 系统目录面板独立复测

审查者 `rustfs_picker` 从干净提交重建本地 ad hoc 签名包，对解包应用的两个独立 bin 实点原生选择和取消。两次重跑通过，确切配置和目录未发生额外变化。 [真实选择器与包](../evidence/macos/release-preflight-c1132eb.md)

## 2026-12-22 单目标独立后审

独立 reviewer /root/post 对 RFS1 导航、RFS2 安装、RFS3 配置、RFS4 卷、RFS5 服务与 RFS6 消费者审阅实际代码、历史原版、实窗和系统证据，复查末次长标签修正、坏行及 Console。结论 APPROVED。服务行两侧的数据差异不作同态判断。浏览器只确认系统连接及单独临时浏览器的登录页。未验证默认标签内容、认证后操作或任意跨版本迁移。实测和复测过程见[证据](../evidence/macos/rustfs-delta.md)。

core.entry RFS.core.entry 空根只预置两行目录，直接进入 Static。失效偏好首开自动选中 1.0.7，未点行即持久化并显示默认 data。
core.failure RFS.core.failure a666d213 前重开会跟随替换软链。storage 回归现拒绝跳转、同名新 inode、第二安装目录、probe 与被替换的 bin，拒绝时原设置字节不变，重新选择可用。
core.scope RFS.core.scope c39c72df 的 Rustfs/Index.vue、aside.vue、setup.ts 经服务表、fork 与 MCP 到真实进程。对照同组 MinIO，保留 RustFS 专用 Static、共享配置与独立双日志；使用私有 HOME 和回环端口。
ui.frame RFS.ui.frame Common 同一 CONFIG 输入，中文暗色 800 与 1440、英文浅色 1200 整窗分别 2、4、3 列。另测窄窗详情往返、1440 折叠还原。
ui.controls RFS.ui.controls 窄窗横滚后 alias 位移超过 20 点，操作与控制列位移均小于 2 点。选中行可见完整 RustFS 宽字标。Common 的 20 个复选框各出现一次。
ui.extras RFS.ui.extras 五页顺序为服务、版本管理、配置文件、日志、错误日志。版本页只显示 Static，行菜单 PATH 在 Alias 上方，配置页无恢复默认。
service.direct RFS.service.direct 失效偏好首开直接点行启动，PID 79009 独占 52087、52088，server . 的 cwd 为默认卷，健康、认证 S3 与 Console 可用，停机后两端口关闭。
service.transition RFS.service.transition 核实 launched.pid 和命令后暂停子进程两秒，启动按钮禁用。运行中错误配置保留 82222 与预览版选择，修正后直接切换 82294。
service.consumers RFS.service.consumers 组控指定 1.0.7 启动 77025，保留预览版选择，侧栏停机。侧栏启动 77930 后托盘停止并释放 51930、51931。真实 MCP 指定版本重启 78707 → 78729，未改偏好。
messages.error RFS.messages.error API 被占两次均收到一条顶部错误消息，含实际端口，y=16，首次水平中心约 600，旧通知关闭按钮为零。
messages.lifetime RFS.messages.lifetime 首次手关，再次等 6.5 秒自动消失。SIGTERM 结束 79647，手关退出消息后轮询 3 秒无重弹，再次启动得到 79907。
installations.first RFS.installations.first 两版空选择未点行自动落盘 preview.1；同根两版有效偏好保持稳定版；单版失效偏好回落稳定版；空根首开版本页。
installations.coexist RFS.installations.coexist 实际两版按 1.1.0-preview.1、1.0.7 降序共存，先后核验 PID 76489、76543 和相同 S3 标记。invalid 实窗中 exit 41 行保留红色路径且没有启动按钮，正常行仍可用。非零退出、伪首行和畸形版本由 releases 单测拒绝。
installations.path RFS.installations.path 私有 profiles 下 zsh -lic 首命中稳定版，env/rustfs 软链、rfslocal 别名文件与实际 --version 相符。实窗未向 PATH 注入 RustFS。
installations.rows RFS.installations.rows 真实行悬停编辑 Local 并按回车写入，菜单进入别名编辑并保存。ServiceTable、InstalledRows、InstalledAlias 对照固定列、坏行与操作对象。
versions.catalog RFS.versions.catalog 双行 Static 显示完整 preview.1；MCP list_online_versions 安装后重读 installed=true。公共 StaticVersions 区别空目录与刷新失败，排序单测覆盖复合后缀。
versions.change RFS.versions.change 无归档缓存下载官方 1.0.7，收据 SHA-256 为 4b8c7cf0…0813f。删除返回再取消仍有收据，确认 Force Delete 后目录消失。
static.initial RFS.static.initial 实窗 starting 显示下载中 0 B，2× 图 y=587 的轨道无蓝色填充；未知总量已收字节另由 StaticVersions 受控样本覆盖。
static.partial RFS.static.partial 实网 receiving 显示 3%，y=587 像素行蓝色连续 11 px，含两端轨道 412 px；完成帧 installed 为绿色勾选和卸载。
static.cancel RFS.static.cancel 切服务再返回取消，未发布目录，重试冷装成功。坏 ZIP 摘要不符后丢弃，重取时取消不改相邻缓存。
config.persist RFS.config.persist document 实测空种子无组及其他用户权限，外改 CRLF 拒绝旧 revision，重读不改 inode，只读失败保留原文，恢复写权限后保留 CRLF 和等号。
config.effective RFS.config.effective 运行时将 RUSTFS_ADDRESS 改为 bad:port，切换失败原进程继续监听。还原后切换，实际 52346、52347 与认证读取均成功。
logs.rotate RFS.logs.rotate 旧文件改名再生成含“日志”的新文件，刷新后取消清空保持内容，确认后新文件零字节、旧文件不变，Finder 选中 rustfs-1.0.7-start-out.log。
tasks.owner RFS.tasks.owner Packages 持有下载，重复安装被拒，跨页可取消。控制器卸载重挂与取消合并由 StaticController 覆盖；switch 宿主退出后 51780 与 51781 均无监听。
tasks.partial RFS.tasks.partial StaticController 夹具区分发布成功后刷新不全和安装失败；实机 MCP 拒绝缺少短语的卸载，服务仍运行，确认后回收且卷和配置保留。
files.write RFS.files.write 真实导入含 ap-south-1 的草稿并另存 rustfs-custom.conf，读回等于导入字节，原配置在显式保存前不变。document 另验同目录及跨目录导出。
files.collision RFS.files.collision 同名覆盖先取消保留 protected，确认替换后仅目标更新。后端拒绝受管配置、软链、目录与缺父目录，失败未遗留暂存。
panels.native RFS.panels.native 选择数据卷连续取消两次后确认，落盘 dev/inode 与所选一致，81311 在该卷运行。配置打开和另存各两次取消，再次打开核对目录。Finder 核验选中配置与日志。
cache.restart RFS.cache.restart 独立子进程三次均枚举两个测试版本，累计 --version 执行数依次 [1,1]、[1,1]、[2,1]，仅替换的预览版重探。
wire.contract RFS.wire.contract check-wire 自测匹配 82 个 DTO/枚举及 603 个方法。RustFS 实际 getDataDir 和 webUrl 样本，伪造 setDataDir 与附加参数均被拒绝。
console.browser RFS.console.browser 点击运行态地球后，86778 的 52741 端口新增两条 Chrome 配对连接；独立 Chromium 访问同端口跳转 /rustfs/console/auth/login/，标题 RustFS，密码输入框可见。未提交凭据。
volume.object RFS.volume.object 默认卷由 1.0.7 创建私有桶并签名写入 shared，停机后 1.1.0-preview.1 在同卷读回原字节；独立验证反向运行中切换，未推断通用降级兼容。

tool N/A Rustfs/Module.ts 注册对象存储服务，没有工具箱卡片。
interaction N/A Common 为配置字段与选择器，原版没有可继续编辑的转换结果，字段联动归配置断言。
dynamic N/A 原版无转换输出撑开和重置占位的工作流，卡片布局按整窗核对。
batch N/A Static 每次只处理一个版本，配置每次一份，无多输入批处理。
database N/A 原版为 S3 单卷对象服务，没有数据库接管向导，空卷及既有对象保护由卷与服务断言核验。
packages N/A Index.vue 仅 Static，已装扫描可发现系统二进制，未提供包管理安装入口。
upgrade N/A 原版没有 Homebrew 升级预览和执行入口。
sql N/A 无 SQL 连接档案和数据库备份恢复功能。
project N/A 不注册项目目录和项目解释器。
dependency N/A 配置内可选凭据与 KMS 路径不构成独立模块依赖选择页。
drawer N/A Console 由系统浏览器打开，没有应用内抽屉。
terminal N/A fork 启动后台服务，原版没有交互终端会话。

### 截图反馈 · 地球按钮

独立后审 icons_post 检查实现差异、原 36×26 失败记录、修正前后对照和四张实窗图，确认两个入口居中且均为 32×32，无阻断。后审时共享测试未能找到屏外导航，随后复用滚动定位，英文 800/960 和中文 960 的尺寸及对齐均通过。详见[增量记录](../evidence/macos/rustfs-delta.md)。
