# Nginx 配置与双日志显示 · macOS arm64 增量前审

独立审查人 pre-nginx-independent。原版固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 8ef3104956de04a10c6f2df6b0246e9233173885。用户反馈默认配置与日志不显示。本次从原版入口独立追至 Rust 读写及呈现，沿用 module.nginx-pre.md 的 NG06、NG07、NG08 行为标识。以下仅为代码核查及待验计划，未实跑窗口，尚不能认定屏幕空白的根因。

起点工作区有三项修改及一项未跟踪文件，SHA-256 如下。

| 文件 | 摘要 |
| --- | --- |
| .agents/skills/flyenv-migration/SKILL.md | 68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44 |
| AGENTS.md | 1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f |
| FlyEnv-Rust-单模块迁移-Goal任务书.md | 7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2 |
| FlyEnv-Rust-Bidirectional-Parity-Goal.md（未跟踪） | b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315 |

## 固定原版与起点差异

- NG08 初始化。原版 src/main/utils/ServerPath.ts 的 MakeServerDir 调用 NginxConf.ts 的 SetupNginxConfig。每次初始化检查 NginxDir 下 common/conf/nginx.conf，缺失时异步解压 macOS nginx-common.zip，替换 #PREFIX#、#VHostPath#，主文件及 nginx.conf.default 写入相同结果。主文件在而默认副本缺失时不补。Rust crates/modules/nginx/src/lib.rs 的 with_discovery 创建 common/conf、logs、run 等目录，仅在未标记初始化且主文件缺失时调用 install_factory。已初始化旧根丢主文件是明确差异。修复须保留已有文件、私有根、链接及受管站点保护，先核实删除后的既有保护约束。
- NG06 配置。原版 src/render/components/Nginx/Config.vue 与 Conf/setup.ts 直接读取该主文件，不以选版为前提。缺主文件有提示，缺默认副本禁用恢复，点默认仅换草稿。Rust src/modules/Nginx/Files.tsx 复用文档控制器，src/components/Conf/index.tsx 对已加载的普通文档重挂载时可能沿用旧值。外部修改后重进的陈旧内容风险需单独复现，不能据此推断初次显示失败。
- NG07 日志。原版 src/render/components/Nginx/Logs.vue 依次读 common/logs/error.log、access.log。Log/setup.ts 区分文件缺失、已有空文件及已有内容，监听变更并在卸载时释放。包内只有日志目录，默认没有示例监听站点。Rust src/components/Log/index.tsx 以 exists 决定显示缺失文案还是实际文本，定时刷新。以 Rust 数据根下 nginx/common 为前缀核实实际写入位置，区分不存在、空文件、读失败与有内容但界面不可见。保留私有路径检查，不引入原版提权回退、日志备份、预造日志或额外监听。

## 双向待验

1. 新隔离根不选版本冷启，核对磁盘主文件与默认副本、编辑器首屏有效指令和实际窗口截图。复用同一根重启，分别检查主文件缺失、仅默认副本缺失、手改主文件和链接冲突。确认不会覆盖手改内容或向根外写入。
2. 配置页切走后外改文件再进入，分别观察干净文档、未保存草稿。核对默认、重载、保存前后字节及实际显示，排除重挂载丢稿或仅浏览即写盘。
3. 双日志分别测缺失文案及禁用、空文件可操作、不同正文、追加与换页。用隔离站点产生真实请求并核对日志落点及界面，检查卸载后无串页，不把没有请求时空白的访问日志当作读取失败。
4. tests/ui/verify-nginx-default.py 已核对默认副本、恢复、重载、保存和缺副本禁用。tests/ui/verify-nginx-log-errors.py 使用手写双日志核对只读、清空失败与重试、卸载隔离。两者的文本树及文件断言不足以证明原生编辑器实际可见。补同状态截图，检查视口尺寸、字体与前景背景，先定位读取、状态或布局层再决定改动范围。

## 用户确认沿用旧数据文件夹后的增量前审

用户明确要求使用旧版数据文件夹以兼容已下载版本。仍以上述两仓起点为准，补查 NG02 发现、NG04 静态包与 NG06–08 文件归属。未在用户真实目录执行写入或启动。

### 原版如何定位

- macOS 的 src/main/utils/RunPath.ts 中 DetermineRunPath 先取非空 FLYENV_DATA_ROOT 并按当前目录 resolve。否则从 Electron userData 上两级找 PhpWebStudy，存在即采用，否则取 FlyEnv。常规安装对应 ~/Library/PhpWebStudy 与 ~/Library/FlyEnv。两者同时存在时只选前者，不能按模块或文件是否存在混选。
- src/main/utils/ServerPath.ts 中 SetupGlobalPaths 将运行根 R 下的 app 作为 AppDir，server 作为 BaseDir，server/nginx 作为 NginxDir，server/cache 作为 Cache。配置与双日志位于 R/server/nginx/common 下，原版虚拟主机目录为 R/server/vhost/nginx。选中其他来源的二进制也不改变此公共前缀。
- src/fork/module/Nginx/index.ts 的 fetchAllOnlineVersion 按 R/app/nginx-V/sbin/nginx 是否存在标记安装，归档在 R/server/cache/static-nginx-V.tar.xz。allInstalledVersions 经 src/fork/util/Version.ts 的 versionLocalFetch 扫 AppDir 两层，另查自定义目录、系统、PATH 和 Brew，去重后用 -v 探测版本。目录有文件和可启动是两项不同断言。

### Rust 读写边界与回归计划

- crates/platform/src/paths.rs 的默认数据根为 ~/Library/Application Support/FlyEnv-Native-PoC，显式 FLYENV_POC_HOME 要求绝对路径。crates/platform/src/discovery.rs 的 legacy_roots 已把 FLYENV_DATA_ROOT 和两个默认候选的 app 都纳入发现。crates/modules/nginx/src/scan.rs 为所有来源返回同一私有 prefix 的配置和日志路径。download.rs 的静态安装状态、发布与删除使用私有 packages。故发现旧二进制不足以证明已用旧配置、旧日志或已正确标记静态包。
- crates/shared/src/managed.rs 拒绝认领无标记的非空目录。nginx/src/lib.rs 在独占锁内回收私有 packages 的 .transfer- 和 .uninstall- 条目。R/app 与 R/server/cache 由各模块共享，不能照搬私有目录清扫或关闭全局归属检查。旧根读写应限于确认范围，保留路径及链接校验、修订冲突、文件身份与卸载确认。实例锁不能证明旧版进程已退出。发现、读取和浏览不得触发重装、清理其他模块、迁移删除或接管未知进程。
- 用隔离 HOME 分测双根并存、仅 FlyEnv、显式覆盖、含空格路径及独立 FLYENV_POC_HOME。各根放不同配置、日志与版本哨兵，核对服务页、静态页、配置默认、双日志、实际启动前缀和写入落点。补同版本异路径、旧包不可执行、目录替换、外链、旧进程占用与共享目录无关文件不变。显式测试隔离根不得导致向真实用户目录写入。保留原 PoC 数据，未获删除或批量迁移授权。
