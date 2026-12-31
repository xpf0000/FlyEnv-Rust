# 服务治理 Linux 与 Windows 独立前审

前审人 governance_platform_pre。任务是完整迁移原版服务治理五个内置模块。本次先读原版，再把独立清单发给实施人，收到 Linux 和 Windows 接入计划后按起点反查。本文只记录这两个平台。源码核对允许继续实施，平台验收仍开放。

| 冻结项 | 核实结果 |
| --- | --- |
| 原版 | `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，master 干净 |
| Rust | `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f`，实施人确认任务初始 `dirty = {}`。独立平台审查开始时已有本轮其他改动，以下起点均按该提交的 git 对象读取 |
| 独立性 | 先从原版 `src/render`、`src/main`、`src/fork`、`src/shared` 及历史用例提取行为，交换后才核对 Rust 实现。未运行原版、实机、编译或耗时测试，未读写真实用户资料 |

## 从正式窗口到消费者

下文 Vue 文件以原版 `src/render/components` 为根，服务模块以 `src/fork/module` 为根。行为编号用于两端复验，不替代单目标门禁。

| 编号 | 原版入口、效果 | 验收时要抓住的偏差 |
| --- | --- | --- |
| GP01 | `src/render/core/AppModules.ts` 导入 `*/Module.ts`，`App.vue`、`Aside/Index.vue` 按 platform 过滤。Consul、Etcd、R-Nacos、Temporal、Temporal CLI 均无限制，归 `serviceGovernance`，排序号 3、3、4、50、51。均为服务和托盘项，默认模块内单运行。`src/render/core/Module/Module.ts::watchShowHide` 立即监听，可见时扫描，隐藏已安装模块时请求停止。`resetCurrentVersion` 保留版本与路径匹配的有效项，失效时选择首个有效项，常规刷新按需保存。两个 Temporal 共用 temporal 图标，区分 `temporal` 和 `temporal-cli` | 不能只注册服务桥。分别核对首次可见、设置显隐、侧栏点击与开关阻止冒泡、管理页、启动组、托盘、自动启动，以及无有效选择、已有多个版本、手选与失效重开 |
| GP02 | `src/main/configs/page.ts`、`ui/PageOptions.ts`、`Main.vue`。主窗常规 1200×800，最小 800×600，工作区宽低于 1280 或高低于 800 时对应轴尺寸乘 0.875。`Aside/Index.vue` 非 macOS 顶部工具区加 11 px，`ElConfigProvider` 从实际语言加载词典 | 中英文、明暗、窄宽与宽屏分别比较完整窗口。侧栏折叠再展开，长路径、多行错误、滚动末行后按钮可点。空表须处于生产祖先的语言环境。比对服务中间态、消息关闭与再次进入 |
| GP03 | 五个 `Index.vue` 都按服务、版本管理、配置、日志排列，Etcd 再有独立错误日志页。Linux `VersionManager/index.vue` 默认 Static，前三项还有 Homebrew，两个 Temporal 仅保留一个 Static 选项，Linux 无官网按钮、MacPorts、SDKMAN。Windows 显示标题、官网图标和刷新，只有静态表，无来源切换和公共任务页脚 | Windows 按顺序核对标题 `Consul`、`etcd`、`R-Nacos`、`Temporal`、`Temporal CLI` 及各自安装或 release URL。Linux 不应因只剩一个来源隐藏 Static 或继承官网。切换两模块后各自保留来源 |
| GP04 | `ServiceManager/EXT/index.vue` 菜单依次是添加环境变量、设置别名，Windows 再有删除。`VersionErrorTips.vue` Windows 用探测错误原文，五项均无 VC Runtime 专属表。`EXT/store.ts` 同时只取一次 PATH，20 秒超时，成功后 60 秒冷却，保存已成功且列表刷新失败只给警告 | 运行、停止、另一行及错误行分别展开。区分继承 PATH 与受管勾选，检查别名新增、修改、取消、删除。Linux 不得多出删除。Windows 路径刷新失败不应重放注册表写入 |
| GP05 | `EXT/store.ts::delVersion` 的 Windows 分支对随包项记录排除，对自定义目录移除配置记录并刷新，均有确认，不能物理删除外部目录。静态版本管理两端的已安装行也共用删除弹窗，普通确认只在文件管理器定位目录。其余走 `delDialog.vue`、`VersionDeleteOperation.ts`、`VersionDeleteController.ts`，受管目录要求精确 `Force Delete`，复查身份再停服，主进程删除前再次核验，提交后备注、已装和静态刷新分别结算 | 拒绝大小写错误、取消、替换目录、外部 PATH 目标及停止失败。重复点击同目录只删一次。成功后刷新失败仍是已删除。`scripts/version-delete-test.ts` 具有跨盘、大小写、非受管目录及部分成功反例 |
| GP06 | `Aside/Index.vue::doAutoStart` Windows 非交互 `groupDo(false)`，其他端等已有 Helper 检查。`src/main/Application.ts` Linux 托盘默认为 classic，Windows 为 modern。`src/main/core/mcpToolMetadata.ts` 五项均列入生命周期、查询、安装，均未列为数据库 | 不得因 Windows 自动启动突然要求 UAC。侧栏隐藏、已有特定启动组版本、未先打开各页分别核对。MCP 要验宿主真实请求。`MCPTools.ts::resolveVersionObj` 文件查询依次看显式版本、运行实例、首个启用版本或首行，只返回路径、名称和存在性。Podman 的 Consul、Etcd 表单只构造镜像配置，不能当作本机服务启停证据 |

### 路径、探测与安装

- **GP07 目录归属**　`src/main/utils/RunPath.ts`、`ServerPath.ts` 优先 `FLYENV_DATA_ROOT`。Linux 用 userData 同级 FlyEnv，Windows 便携根和安装根各自优先历史 PhpWebStudy-Data，再用 FlyEnv-Data。`app`、`server`、`server/cache` 分工明确。测试在独立临时桌面根复现旧目录，另以 `FLYENV_POC_HOME` 验证隔离。不要将真实桌面资料当作测试输入。
- **GP08 搜索**　`src/fork/util/Version.ts::versionLocalFetch` 对 Windows 扫自定义目录和 `where.exe` 命中的真实父目录一层，受管 app 两层。Linux 还扫 `/`、`/opt`、`/opt/local`、`/usr`、`which` 命中及 Homebrew、nanobrew 的 Cellar。Linuxbrew 含 `/home/linuxbrew/.linuxbrew` 和 `~/.linuxbrew`，即便没有 Brew 页的两个 Temporal 也按 temporal 过滤 Cellar。目录内依次查根、bin、sbin，命中即停该分支，真实路径去重。`versionFilterSame` 反向保留首次候选后按数值降序。`TaskQueue` 调用 `versionBinVersion`，取 stdout 和 stderr，失败行保留错误。`BinVersionCache.ts` 按真实路径、mtime 与大小识别，Windows 路径小写并统一斜杠，只缓存有效非空版本。跨进程测冷、热、同名替换、失败后重试和同版本多路径。枚举行数不能代替实际探测次数。
- **GP09 在线列表**　`Base/index.ts::_fetchOnlineVersion` 通过既有代理 POST `https://api.one-env.com/api/version/fetch`，30 秒。Linux 为 `linux` 和 `x86` 或 `arm`，Windows 为 `win`、固定 `x86`，包括 Windows ARM。每行沿用列表给出的 URL，`app/<模块>/<版本>` 独立安装。查询失败原版回落为空集合。刷新、安装、回表分段统计请求。`src/render/core/Module/ModuleStaticItem.ts` 复制行 URL，安装直接传已选行，不重查目录。`src/main/core/MCPTools.ts::installService` 反而先取清单并按指定版本选行，缺版本不安装。安装后刷新该模块，带已装列表通知前端，避免重复扫描。

| 原版模块与列表 app | Linux 程序、Cellar 过滤名 | Windows 程序 | 版本命令与匹配 | Linux 缓存后缀 |
| --- | --- | --- | --- | --- |
| `Consul` / consul | consul、consul | consul.exe | `version`，v 后数字 | .zip |
| `ETCD` / etcd | etcd、etcd | etcd.exe | `--version`，etcd Version 后数字 | .zip |
| `Rnacos` / r-nacos | rnacos、r-nacos | rnacos.exe | `--version`，rnacos 后可带 v，忽略大小写 | .tgz |
| `Temporal` / temporal | temporal-server、temporal | temporal-server.exe | `--version`，version 后数字 | .tar.gz |
| `TemporalCli` / temporal-cli | temporal、temporal | temporal.exe | `--version`，version 后数字 | .tar.gz |

- **GP10 归档**　Windows 五个主包缓存均为 `<模块>-<版本>.zip`。`Base.installSoft` 有缓存先报 100% 再尝试，坏缓存失败后清理重取，下载已知总量才报百分比。`ETCD._installSoftHandle` 在 Windows 先重建目标，两个平台都提升子目录。Temporal 两主包缺程序才尝试展平，用绝对路径执行 `--version`。Linux 设可执行权限，无 macOS xattr 动作。Windows `util/Zip.ts::zipUnpack` 还支持二次展开压缩 tar。验证有效缓存零包请求、坏缓存重试、下载失败、取消及已有健康版本保留。原版缓存解包成功与流式分支的文件存在判断不完全一致，保留 Rust 的可执行、架构与受管目录发布保护。
- **GP11 Linux 软件源**　`VersionManager/brew/setup.ts` 空列表且已发现 Homebrew 时才触发首次查询。Consul 首次 `addTap(hashicorp/tap)` 与查询并行，回调写 `consulBrewInitiated`，返回 2 触发重拉。`Rnacos/index.ts::brewinfo` 先查 tap，缺失先补 `r-nacos/r-nacos` 再查 `r-nacos`。Etcd 直接查 etcd。复制命令和实际变更分验，安装中内嵌终端、取消、完成确认后刷新、离页重入不重复执行。Windows 零 Brew 调用。
- **GP12 环境**　`Tool/path.ts` 与 `Tool/alias.ts` 使用环境目录链接、shell 配置和 alias 目录。`Tool/shellProfiles.ts` 分别更新 .bashrc 和 .zshrc，部分成功保留并报告失败项。Windows `Tool.win/path.ts` 在卷支持时用 junction，无法使用时按原策略回退真实安装目录，移除仅处理可证明受管的项。`Tool.win/alias.ts` 生成转发参数的 .bat，写 FLYENV_ALIAS 与 PATH，已写入时后续失败也通知环境变化。读取与一般服务启停不应为 PATH 操作预先申请权限。

## 进程、文件与面板

| 编号 | 原版依据、成功时点 | 双向反例 |
| --- | --- | --- |
| GP13 | `src/render/core/Module/ModuleInstalledItem.ts` → `Base.startService` → `src/fork/util/ServiceStart.ts::serviceStartSpawn`。模块合并并发启动，先停旧版本，成功才改当前选择。Linux 的 `Base._linkVersion` 对匹配 Cellar 的版本发起非阻断 brew unlink/link，Windows 跳过。再经启动前清理、创建 PID 目录和启动。默认工作目录是程序父目录，Windows .exe 直接隐藏窗口启动。追加输出和错误日志，早退诊断只取本次追加内容。默认存活 2 秒回 PID，R-Nacos 为 1.5 秒。五项均未请求 lowPortService | 旧错误日志不得触发提权或重复报错。启动前置等待、切换、参数与 IPC 共用 360 秒预算，终态成功须有有效 PID。占用端口、快速退出、迟到回调和跨页关闭后核对是否仍为该实例。Rust 原有 PID 和监听归属检查保留，不能把其他服务的 HTTP 响应判作启动成功 |
| GP14 | `Base._stopServer`、`shared/Process.ts`、`ServiceStop.ts`。登记 PID、模块文件和版本 PID 是候选。按本版本程序或目录确认根归属再处理树。补充名称仅适用 rnacos、temporal-server、temporal。Linux Etcd TERM，其余 INT，Consul 60 秒，其余 10 秒。Windows `WindowsTaskkill.ts` 当前账户一次按序结束已确认目标，无动态扩树或提权。普通交互新查原目标，10 秒上限，退出路径按成功命令收尾 | 共享 app 根、相同名字、PID 复用、不可读查询、另一个版本的文件不能授权结束他人。失败保留登记，可重试。Windows 退出命令回执不能当作已观测整树退出。Linux Consul 延迟 16 秒应成功，超时保留活进程身份 |
| GP15 | `Consul/aside.vue` 按 bin 提供数据目录，默认 `consul-<主版本>-data`。`Consul/index.ts` 仅在主配置不存在时同写 JSON 和 default，Windows 加 `raft_logstore.backend=boltdb`，规避 WAL 目录同步拒绝。`shared/network.ts` 优先物理 IPv4。运行时才出现目录与网页入口，当前主版本 JSON 有效 HTTP 端口优先，缺省 8500，路径 `/ui/` | Linux 不写 Windows 专属字段，已有主配置不补写覆盖。含空格目录、两个版本、取消选择及下次启动各验真实路径。Rust 若限制本机回环，记录与原版 bind 的差异 |
| GP16 | `ETCD/index.ts` 生成共享 `etcd.yaml` 与 default，原版客户端和 peer 默认监听所有接口，公布回环 2379、2380。仅传 `--config-file` 和配置路径。两个日志分别随版本，无面板 | 运行和停止都不能出现面板。验证老数据不被空目录替代，原有回环和数据保护见下文 |
| GP17 | `Rnacos/Config.vue` 打开缺文件时初始化 `rnacos.env`，默认恢复取语言模板。`Rnacos/index.ts` 直接启动读取已有 env，按首个等号分割，强制受管 RNACOS_DATA_DIR，传 `-e` 和 env 路径。`Index.vue` 面板另外读取 `rnacos.conf` 的 RNACOS_HTTP_CONSOLE_PORT，回退 10848，路径 `/rnacos/` | 同时准备不同端口的 .env 和 .conf，分别核对启动环境与浏览器对象。直接启动前不访问配置页。日志页切换输出和错误两路，MCP 另列实际 rnacos-*.log |
| GP18 | `Temporal/util.ts` Linux 补全绝对根，Windows 保留盘符，SQLite 双库写 YAML 时反斜杠转正斜杠。主进程 `--config-file <文件> start`。成功后异步从 `app/temporal-cli` 按目录字符串倒序找第一个实际程序，Windows 为 temporal.exe，三次尝试前各等 3 秒，already exist 算成功 | 未先访问 CLI 页、隐藏 CLI、目录 1.9 与 1.10、缺少 CLI、连续失败均不能推翻已启动的主进程。不能从 PATH 随机取 CLI 或强制安装 |
| GP19 | `Temporal/Index.vue` 运行时点击检查本地 UI，已装不查 latest。缺失请求 GitHub temporalio/ui-server 最新发布，精确匹配 `ui-server_<版本>_<linux或windows>_<amd64或arm64>.tar.gz`，Windows ARM 按本机架构取面板。`Temporal/index.ts` 使用独立 `app/temporal-ui/ui-server[.exe]`、version.txt、配置、PID 和日志。面板版本探测失败不阻断。启动参数 `-r <根> -c config -e temporal-ui start`，成功按 YAML 的 port 打开回环地址，默认 8233 | 无对应资产不猜 URL，Windows UI 包也不能改成 zip。进度 200 不算终态，加载时禁止双击，失败变红并可重试。复用面板先确认归属并登记。独立停不影响父进程，整体停先停 UI，失败不能把父服务记作已停 |
| GP20 | `TemporalCli/util.ts` 默认 conf 保留系统路径分隔符。`server start-dev` 后按配置顺序传非空键值，保留值内等号及 false。`TemporalCli/Index.vue` 运行中从当前版本 conf 读 ui-port，默认 8233 | Windows 带盘符和空格路径必须为单独完整参数。不得复用 Server 面板安装，也不得因端口相同混用两个服务的文件或 PID |
| GP21 | `Consul/Logs.vue` 读共享 consul.log。`Temporal/Config.vue` 在 Server 与 UI 间切换，`Logs.vue` 按 server-out、server-error、ui-out、ui-error 排列，未选版本只保留 UI 两项。Temporal CLI 页面只读当前版本 stdout，文件清单另列 stderr。`Conf/setup.ts` 对非 Windows 的 /etc、/private/etc、/opt/local 路径禁用直接编辑。保存不同内容成功后安排运行实例重启。`Log/setup.ts` 读失败可走原有受限读取，清空失败仅 Windows 再尝试受限写入 | 取消无落盘，保存成功和重启失败分开核对。错版、已轮转、外部链接不清空，普通权限失败不得擅自扩大可写目录。关闭页面释放日志观察 |

## 交换清单后核对 Rust 起点与处置

实施人计划优先恢复 Linux 正式入口、服务、包、面板及消费者。Windows 逐项接通已有安全能力，无法完成的路径保留缺口。以下为前审判断，均未签结。

| 关联编号 | 起点 → 可用实现 | 处置和独立复验条件 |
| --- | --- | --- |
| GP01–06 | `crates/application/Cargo.toml`、`src/composition.rs` 第 1181、1205、1231、1244 行，四个模块 crate 根和五个 `src/modules/*/Module.tsx` 均只启用 macOS。`src/core/AppModules.ts` 同时过滤展示及查找 | ADAPT。两端分别对齐依赖、manifest、注册和五个 TSX 声明。`PackageSources.platformSources` 能过滤来源，但 `VersionManager/Index.tsx` 只看 provider，Linux 需省略 homepage，Windows 传 title 并仅给 static。`ServiceManager/CommandMenu.tsx` 需核对有序动作。Linux PATH/别名路由及两端 MCP 见下列开放项 |
| GP07–12 | `platform/src/paths.rs::ServerPaths`、`discovery.rs::discover_for_version_sort`、`discovery/windows.rs::{search,probe,version_output,external_path}`、`version_cache.rs::Fingerprint` 可复用。`core/src/download/github_release.rs` 已含 Linux 请求和分架构缓存，`managed_zip` 仅 Unix，模块仍含 Darwin 文件名、请求和 Mach-O 判断 | REUSE 扫描、缓存、任务及配置根。ADAPT 逐模块平台 URL 与可执行格式校验，Linux 替换为相应架构 ELF。实施人报告 Linux ARM Etcd 来源为 tar.gz 而原版缓存名为 .zip。保留原名，在已验证该版本来源后按实际归档解包，留源响应和真实安装回执，禁止新查询、猜测镜像或放宽架构。两种来源错配须失败 |
| GP13–21 | `core/src/service.rs::OwnedService`、`platform/src/process.rs::start_group` 与 Unix 进程组可复用。起点 `retry_interrupt_stop`、`start_foreground_group` 仅 macOS。`core/src/web_panel.rs::owned_connection_at` 依赖已安装 lsof | ADAPT。Linux 以真实 PID、所属组和端点验证，实机确认静态归档、解压、版本探测、两个并存版本、旧目录、异常退出、面板重开和退出清理。缺少 lsof 时不可伪造归属或静默新增安装依赖。按 `AGENTS.md` 保留 Consul 回环 bind、Etcd 回环监听、既有成员和受管数据保护，对比原版默认产生的差异单列 |

### Windows 最小接入点与未结项

1. `platform/src/process/windows_service.rs` 有 Job、关闭回收、成员验证、`windows_listener` 和 `terminate_job`。`core/src/service.rs` 有 `stop_owned_job`。Tomcat 的 `start_waiting_batch` 合约要求受控批处理先等 stdin 再创建子进程。普通 `OwnedProcess::start` 返回无 Job 的进程并丢弃 stdout。五类 EXE 及独立 UI 需要保留双日志、环境、路径和 Job 的直接启动，避免启动后才出现未受控子树。现有监听验证只认 IPv4 回环，不能据此声称已覆盖任意绑定或 UDP。不能改成按名字杀进程。
2. `platform/src/windows_private.rs::{directory_index,file_index,file_identity,create}` 提供卷号与索引、单链接和重解析点检查及私有 ACL。`core/src/files/windows.rs::{read,save_desktop,log,clear}` 支持身份、修订、BOM、换行和清空保护。配置、PID、数据及安装目录分别接入，勿把普通 `checked_private_file` 的 Unix 链接检查当作 Windows 已验证。Consul Windows 的 BoltDB 文件与 Unix WAL 目录不同，需单独核实旧成员归属。写入失败不能放宽权限重试。
3. `core/src/download/{task,http}.rs` 的 Transfer、InstallContext、分块下载、staging、commit、publish 和 `shared/src/archive.rs::unpack_cancellable` 是跨平台能力。`download/mod.rs` 的 managed_zip 与 github_release 只按 Unix 编译。适配目录身份、单文件核对、受管旧目录、取消发布、Win/x86 目录请求和归档内 EXE 校验后，才能声明 Windows 版本页与卸载可用。只接 `windows_installations::Commands` 不能代替完整服务页。
4. `application/src/lib.rs` 的 commandEnvironment、setCommandPath、changeAlias 起点只有 macOS 和 Windows 分派，Linux 操作需独立复验。`Base._linkVersion` 的 Linux 全局链接副作用要与启动结果分别核对。不得把非阻断操作变成启动条件，不得借此扩大现有可写边界。`crates/modules/mcp/src/lib.rs` 与应用依赖只在 macOS 启用，核对五项 manifest 不能证明另两端外部 MCP 调用可达。未提供跨平台正式入口和真实结果前分别记开放。不得将技术缺口记为用户同意延期。

## 追溯与复查

独立审查运行两仓库的 `git status --short --branch`、`git rev-parse HEAD`，在固定原版用 `git log -- <路径>`、`git log -S <符号> --all -- <路径>` 和 `git show` 读历史。以 `git show 5bf84a76:<文件>` 和 `git grep ... 5bf84a76 -- <目录>` 核实 Rust 起点。原版历史用例均为阅读断言。

- `c1a4f9a7` 增加 where/which，`817241a3` 共用版本探测缓存。`45a02c4c` 保留非 Windows 包管理任务页脚，`5df76d07` 增加 Windows 压缩 tar 二次展开。
- `fdcd071f` 修复 Windows Consul BoltDB 和参数数组。`1e1782a4` 的 `scripts/consul-stop-test.ts` 断言 16 秒、立即退出和超时保留双登记，明确跳过 Windows。`f84aed13` 的 Windows 停止区分交互与退出。现存 `scripts/service-start-diagnostics-test.ts` 覆盖旧 stderr 不重复入错和早退。
- `476377c5` 修复 Windows Temporal 解包、绝对程序执行和已有 namespace。`885e2c2b` 删除前最后一版 `043533fa41973ca81e9bb3863a99314fb637bbe3` 的 `scripts/{temporal-module,temporal-cli-module,service-web-panel,bin-version-cache,linux-service-start,service-stop-snapshot-regression}-test.ts` 分别保留 Windows YAML 路径与启动参数、CLI 值内等号、面板配置来源、缓存失效、普通启动零 Helper 和 Windows 退出不轮询的断言。旧用例有些只检查文本，不能替代登录环境、进程和真实窗口验证。

后审应分别保留 Linux 与 Windows 目标构建结果、隔离测试、普通账户真实 OS 进程和端口证据、同数据双语言窗口及尚缺消费者。交叉编译、原版源码与另一平台的运行结果均不能单独关闭任一平台。
