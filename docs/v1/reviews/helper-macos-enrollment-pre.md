# macOS 帮助程序安装与打包资源独立补充前审

2026-12-28，审查人 `/root/pre`。关联 [原前审](helper-pre.md) 的 `setting.FlyEnvHelper` HLP01、HLP02 和 `surface.helper` HLP03、HLP04。这里展开 HLP02.forward、HLP02.reverse、HLP03.forward、HLP03.reverse 的资源与授权场景，不替换起点或重复登记同一行为。范围仅限 macOS。状态为开放，尚无本次实机验收。

先在 `../FlyEnv` 固定提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 独立提取 M1 至 M5，并将首轮清单发给实施人。随后才比对本子项的 Rust 源码和归档脚本。原版 master 干净，Rust 起点为 main 上的 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。本轮开始的 `/tmp/flyhelper.start` 有 111 行，相关终端、桥、文档等存量修改沿用原前审记录的摘要。该状态表未列出本文抽查的安装脚本、Go、宿主标识和归档脚本。补前审时其他帮助程序实现已在并行修改，本文的工作区记录是抽样时状态，不回溯认定这些实现已获前审批准。

## 独立清单与原版依据

### M1 桌面产物和对应平台

- `.github/workflows/macos-version-build.yml` 第 17 至 22、62 至 86 行分别打包 x64 和 arm64。`src/helper-go/build.sh` 第 11 至 15、41 至 58 行为 Darwin 编译整个包，Intel 用 Go amd64 和 clang x86_64，Apple Silicon 用 arm64。依赖 macOS SDK、clang、CGO 和 ACL、扩展属性桥，最低部署目标 12.0。拒绝将非 Darwin 的无 CGO 回退当作正式实现。
- `configs/electron-builder.ts` 第 37 至 44、80 至 111 行与 `build/afterPack.ts` 第 75 至 109 行规定，按**目标**架构把对应的 `flyenv-helper-darwin-amd64` 或 `flyenv-helper-darwin-arm64` 放到 `FlyEnv.app/Contents/Resources/helper/flyenv-helper`，移除 quarantine，设 0755。另带 `helper/flyenv-helper-init.sh` 和 `plist/com.flyenv.helper.plist`。同目录的 `helper/flyenv.sh` 有其他用途，未进入本次授权资源集合。
- 安装协议随应用封签。`scripts/helper-version-sync-test.ts` 对 `src/shared/AppHelperCheck.ts`、`src/helper-go/main.go` 和 `Info.plist` 的 `FlyEnvHelperProtocolVersion` 独立断言均为 50。产品版本 4.21.2 与安装协议分开。原应用 ID 为 `phpstudy.xpfme.com`。应用启用 hardened runtime，在 afterPack 后签名，`build/notarize.ts` 有凭据才走公证。`configs/electron-builder.mac.local.ts` 另有本地无身份构建。开发归档成功不能证明正式安装获准。

### M2 从真实入口取资源并验证身份

- `src/render/components/Setup/FlyEnvHelper/setup.ts` 第 7 至 35 行，设置手动修复先查健康。健康只提示成功，明确 `helper_binary_missing` 提示失败，其余失败才开终端。另一路在 `src/render/store/helper.ts` 由业务不可用通知触发用户确认，再调用安装 IPC。不能把每次调用、应用启动或打包变成一次隐式安装。
- `src/main/core/AppHelper.ts` 第 162 至 236、350 至 375 行，两条安装路径使用同一固定引导。传当前桌面账户 UID、GID 和 `realpathSync(dirname(global.Server.AppDir!))`，按参数隔离空格和引号。管理员命令采用 `sudo`、空环境、固定 PATH、`/bin/sh -c`。生产从运行中的应用取固定资源，开发从工作目录选择对应架构和原脚本，明确输出开发安装警告。正式包失败不会降级到开发模式。`src/shared/Sudo.ts` 的 GUI 路径使用 FlyEnv 名称、应用图标和临时 applet，等待真实返回码并清理。缺少结果码按取消处理。
- 固定引导设置 `set -eu` 和 `umask 077`，核实 `/`、`/private`、`/private/var` 和 `/private/var/root` 为真实目录，在最后一个目录下新建 `flyenv-helper-install.XXXXXXXX`。退出或收到 HUP、INT、TERM 时清理，创建文件前先移除新目录继承的 ACL。生产拒绝安装资源链中的符号链接，就地验证宿主 `codesign --verify --deep --strict --all-architectures`，然后检查封签协议。
- 宿主与私有 Helper 分别校验标识，后者为 `flyenv-helper`。两者都要求 Apple generic anchor、证书扩展 `1.2.840.113635.100.6.2.6` 和 `1.2.840.113635.100.6.1.13`，叶证书团队 `956BZQ2F2P`。私有目录只写三个常规文件的字节，避免复制无关锁定资源、Finder flags 或源 ACL。目录和二进制 0700，先对三个文件清除 quarantine，后对私有 Helper 做严格全架构签名验证。通过后才允许私有安装脚本接收二进制、plist、账户、数据根四项参数。

### M3 退旧、换授权、发布和注册

1. `static/sh/macOS/flyenv-helper-init.sh` 第 1 至 32 行验证 root、私有运行位置、三项普通文件、plist 格式、账户格式、绝对数据根。仅当缺失时创建 `/Library/Application Support/FlyEnv` 及其 `Helper` 子目录，使用 root、wheel、0755。保留既有目录的权限、所有者和 ACL。文件身份和写入能力仍须真实满足。
2. 第 33 至 53 行用 `launchctl print system/com.flyenv.helper` 检查旧注册。仅识别 `Could not find service` 和 `Could not find specified service` 两种缺失结果。存在时记录旧 PID，执行 bootout，每 250 ms 同时确认注册已消失且旧 PID 已退出。没有旧 PID 时仍要等注册消失。不得加五秒截止。查询异常或停止失败必须在更新密钥之前结束。
3. 第 55 至 64 行运行 `--install-darwin-policy`。`src/helper-go/unix_policy.go` 和 `src/helper-go/darwin_policy.go` 验证正整数非 root UID、匹配的主 GID、存在且规范化的非根数据目录。新建 32 字节随机 `client.key`，0600，通过 `darwin_acl.go` 只给目标 UID 所需的读 ACL。`policy.json` 为 0644，写入时清除新文件继承的 ACL。临时文件同步后替换，随后发布二进制和 plist，各经 `.new` 再替换，分别为 root、wheel、0755 和 0644。发布中的真实错误传播给调用方。停止旧服务后发生的失败可能已有部分写入，不能承诺整体回滚。
4. 第 65 至 72 行对已发布的二进制和 plist 再尽力移除 quarantine，然后依次 enable、bootstrap。脚本打印成功只表示已发布。`build/plist/com.flyenv.helper.plist` 的 label 为 `com.flyenv.helper`，唯一程序路径为 `/Library/Application Support/FlyEnv/Helper/flyenv-helper`，注册文件为 `/Library/LaunchDaemons/com.flyenv.helper.plist`。RunAtLoad 和 KeepAlive 均为真，输出和错误均到 `/var/log/com.flyenv.helper.log`。AssociatedBundleIdentifiers 与应用 ID 一致。常驻任务独立于窗口与桌面进程，桌面退出没有卸载语义。

### M4 进程退出、健康、反馈及回收

- `src/main/core/IPCHandler.ts` 第 916 至 930 行的终端路径先发进度，保留授权命令退出码，等子进程后按原码退出。`src/main/core/AppHelper.ts` 第 411 至 458、482 至 542 行的主进程持有本次操作直至真实退出、健康和就绪回调。普通图形安装可共享已有请求，手动安装与其他安装互斥。确认后的图形安装再查一次，若已健康则无需启动授权且实际安装标记为假，仍执行就绪回调。设置页单独的健康检查只显示结果。
- `src/shared/AppHelperCheck.ts` 第 16 至 36、227 至 324、342 至 358、387 至 410 行，macOS 先取 32 字节密钥，再经 `/private/var/run/flyenv-helper/helper.sock` 依次签名请求 `helper.version` 和 `helper.health`，每次 3 秒，核回应键和返回码。版本、policyVersion 必须匹配，policyUID 为当前整数 UID，healthy 必须为真，PID 为正整数。第 327 行的缺包内二进制预检只属于 Windows。macOS 不应在检查现有健康实例前因安装资源缺失而拒绝。
- `src/helper-go/darwin.go` 第 15 至 30 行的 health 走 `validateDarwinHealth`，核对启动快照与当前磁盘策略和密钥、密钥身份与 ACL、当前用户 0600 socket。凭据变更不能在旧进程中热更新。`src/helper-go/unix_socket.go` 使用私有中转目录发布 socket，退出清理须核对同一资源。`src/main/core/AppHelper.ts` 第 51 至 92 行只有不可达错误按 250、500、1000、2000 ms 封顶退避，30 秒截止，超时携带最后一次错误。身份、版本、密钥或健康数据错误立即失败。
- `src/main/Application.ts` 第 689 至 703 行的就绪回调尝试恢复应用目录，成功再发目录就绪事件。回调失败独立记录。`src/render/components/FlyEnvHelper/setup.ts` 第 67 至 105 行的手动安装等待主进程验证后直接触发一次 Hosts 补写，再报成功，保留可见终端。失败停止并销毁，处理中离开页面不重复启动。`src/render/store/helper.ts` 第 100 至 132 行另有 verifyHelperReady 方法，不能因此多补一次。GUI 成功同样独立补写。Hosts 异常另报，原业务不自动重放。
- `src/render/store/helper.ts` 第 15 至 99、134 至 196 行等待 IPC 的 300 秒只决定界面何时停止等待。用户取消不弹失败或重开终端。超时和 macOS 的签名、版本、ACL 拒绝只显示信息框，保留经格式化且至多 1024 字符的诊断。其他安装异常保留一次手动终端入口。`src/main/core/AppHelper.ts` 第 94 至 130 行从系统诊断提取受支持的错误标记，区分资源链接、宿主签名、私有二进制签名、协议和 staging 父目录错误。

### M5 历史修复与反例来源

- 用 `git log -- <path>`、`git log --all -S <symbol> -- <path>`、`git show` 追查。`96a8f0bf` 建立 macOS 权限边界、健康与安装测试，`02efa6f5` 调整安装引导和错误标记，`f2727a14` 修复 DMG 隔离标记导致的 bootstrap 5。`ba81269b` 明确业务只检查并通知，授权安装需要另行确认。`7507ccd7` 改为最少资源复制、等待实际退出及兼容既有目录。`6fe1e4df` 的身份共享变更主要针对 Windows，不能附加到 macOS。
- `docs/task/macos-helper-install-compatibility.md`、`docs/task/unix-directory-permission-audit.md` 解释为何保留管理员目录权限和 ACL，避免复制整包及固定五秒退出截止。历史文档中的旧协议号和旧签名产物不能取代固定提交。
- `scripts/macos-helper-installer-test.ts` 第 131 至 189、255 至 310 行覆盖三个文件加四个参数、带引号路径、无关锁定资源、开发安装、验签失败不执行、继承 ACL、旧 PID 第 28 次才退出、停止失败不换授权、发布失败、bootstrap 原码 5、既有 0775 和 0777 目录保持及新目录 0755。另核 `src/helper-go/darwin_directory_test.go`、`src/helper-go/darwin_acl_test.go`、`src/helper-go/unix_socket_test.go`。这些是测试源码，模拟 launchctl 的成功不能证明真实系统注册。
- `885e2c2b` 删除的两个断言文件最后见 `043533fa41973ca81e9bb3863a99314fb637bbe3`。`scripts/macos-helper-health-test.ts` 要求每次恰好 version 和 health 两个签名请求，错误策略版本、UID 不同或缺失、healthy 为假、PID 为零均拒绝。缺密钥或仅 31 字节时零连接。`scripts/helper-install-failure-test.ts` 第 27 至 30、85 至 99 行要求签名失败时标记、IPC、通知和诊断保持具体原因，含 `officially signed build`，三种确定性拒绝不转终端，取消静默，普通失败仍可打开终端。

## Rust 起点、工作区差异和建议

抽样时间约为 07:05 至 07:07 UTC。用 `git rev-parse <提交>:<路径>` 和只读的 `git hash-object <路径>` 比较 Git blob 前 12 位。变更中的文件以后审实际 diff 为准。

| 资源 | 固定原版 | Rust 起点 | 观察时工作区 |
| --- | --- | --- | --- |
| `crates/platform/src/helper/flyenv-helper-init.sh` | 293df30feb4e | 293df30feb4e | 293df30feb4e |
| `crates/platform/src/helper/com.flyenv.helper.plist` | d9142898bcf1 | d9142898bcf1 | d9142898bcf1 |
| `helper-go/darwin_policy.go` | 29151f06655a | 29151f06655a | 29151f06655a |
| `helper-go/unix_policy.go` | 631930b90b44 | 631930b90b44 | 631930b90b44 |
| `helper-go/unix_socket.go` | edbfb77c367f | edbfb77c367f | edbfb77c367f |
| `crates/platform/src/install-helper.sh` | AppHelper.ts 内引导 | a31567067ddd | d13d96dcb3a1 |
| `crates/platform/src/elevation.rs` | AppHelper.ts、Sudo.ts | 93839cbb3669 | 612f0af6a464 |
| `scripts/archive-macos.py` | afterPack、builder | 67c978e50ddb | 67c978e50ddb |
| `scripts/test-archive-macos.py` | 原版发布及安装测试 | 25dac491e387 | 25dac491e387 |

### 已有保护和可复用部分

- REUSE。原版退旧和发布脚本、Darwin 策略、通用策略和 socket 代码与 Rust 起点相同。保留目录兼容和文件级校验。`helper-go/darwin_acl.go` 的 Rust 起点额外包含既有站点专用能力，不能用整文件覆盖还原。`crates/platform/src/helper.rs` 起点已对密钥文件身份、socket、root 对端和两次请求的同一真实进程 PID 做校验，保留这些安全条件。健康检查不取得其他数据根的授权。
- ADAPT。`crates/platform/src/elevation.rs` 以运行文件反查包内 helper，脚本和 plist 用 `include_str!` 随宿主一同封签，在私有目录还原。宿主的固定内容可等价承载这两项资源。无需再开放外部脚本路径或由桥上传脚本。开发使用 `crates/platform/build.rs` 的本地离线构建或已固定摘要，在授权前、中转后和 root 私有副本复核，保留原有安全保护。正式包不得通过环境或失败重试切为开发源。
- ADAPT。`crates/platform/src/helper/maintenance.rs` 的新维护入口用互斥租约覆盖调用、健康和回调。`crates/platform/src/command.rs` 的 helper_authorization 独立于前端五分钟等待。`elevation.rs` 原有显式站点注册另有 120 秒上限和根授权语义，不能让该上限截断新增的公共修复流程，也不能借公共维护覆盖他根。`helper-go/darwin.go` 继续使用本仓库既有版本 51，`helper-go/version_native.go` 的 52 不适用于 macOS。校验新版本同步时保留 macOS 51、站点专用能力检查与现有更严的 PID 约束。

### 需要实施方处置和后审确认

1. **宿主关联**。`nsh.json` 的 ID 与正式引导验签要求均为 `com.flyenv.native.poc`。抽查时 plist 第 26 行仍指向 `phpstudy.xpfme.com`。照搬旧 plist 会失去与实际宿主的对应关系。建议 AssociatedBundleIdentifiers 绑定本仓库有效的宿主 ID，保持单一服务 label、Helper 标识、安装目录、socket 和团队要求。不得静默增加第二个守护进程或在读取设置时改写系统。
2. **归档与发行**。`scripts/archive-macos.py` 第 31 至 52、79 至 108 行的本地归档只接受 ad hoc 应用，嵌入 worker 后仍签为 ad hoc。单独传入已签名的 `--site-helper` 不能使外包通过生产引导。普通 `codesign --verify --deep --strict` 也无法证明特定身份。保留本地开发归档，明确独立的正式发行路径或所需签名阶段，在所有资源和协议已放入后再封签，核实应用及 Helper 的严格身份，避免在已封签产物上再次修改。不得为普通开发构建新设签名证书、网络或授权要求。
3. **目标架构与打包顺序**。归档脚本按 `platform.machine()` 选架构，原有 lipo 检查针对插件 worker。抽查时未对输入的 Helper 明确校验实际架构、常规可执行文件、标识及 Developer ID，`copy2` 可能带入扩展属性。开发和归档构建均未显式指定原版 Darwin 12 部署参数。建议核对宿主目标与嵌套程序、SDK、CGO 和最低部署目标，复制到打包暂存副本后去 quarantine 并设可执行权限，保留原输入和失败前已生成的归档。`scripts/test-archive-macos.py` 第 46 至 54 行只验签名结构和协议，后面的 runtimeInfo 属于 worker。
4. **私有副本和诊断**。抽查时 `install-helper.sh` 只有 EXIT 清理，未显式清除三个暂存文件的 quarantine。应覆盖 HUP、INT、TERM，保持原版私有目录和副本处理顺序。新引导有三类错误标记，但宿主、链接、Helper 独立诊断合成了通用签名错误，缺原版官方签名包指引。开发安装提示需准确反映现有摘要校验。`elevation.rs` 直接调用 osascript，尚未证实系统授权框是否展示原有 FlyEnv 名称和图标，须在实机观察。不要把脚本参数、密钥或完整命令带入诊断。

## 后续验证界线

正向从两类真实入口核对首次检查、用户确认、安装资源、授权原账户、停旧、发布、退出码、签名健康和一次补写。反向从归档内容、身份要求、命令及每一处写入反查调用方。建议先在隔离副本中替换外部命令做 M5 故障注入，再在获准的专用 macOS 环境分别核验下列结果。

- 解包 Intel 与 Apple Silicon 对应产物，核实应用、Helper、plist、协议和归档命名。错误架构、非执行文件、损坏签名、错误团队或标识、旧协议、资源链接均不能造成错误安装。分别保留本地 ad hoc 归档可构建和无法通过正式授权的证据。
- 使用原版同状态、同尺寸、语言、主题核对设置页、终端、授权提示、取消、三类诊断及超时。检验挂起期间再点、离页、重开、真实退出、迟到回执及退出应用，确保旧任务不会冒充新结果。健康实例加缺失包内文件时不重装。手动安装非零退出不做成功健康回调。
- 隔离演练初装、原服务慢退出、查询失败、拒绝停止、含继承 ACL 的现有目录、带 quarantine 的安装资源、发布和注册失败。核验每个错误前后的文件身份、未改资产、临时目录回收和原始退出码。完成后用新凭据校验实际进程与服务健康，核对桌面退出不卸载服务。

本次仅静态阅读源码、历史、测试与 Git 对象并编写审查记录。未读取日用机器的服务、系统配置或签名凭据，未构建、运行应用、授权、安装、启动服务、写入业务数据或运行回归。以上清单不能作为实测通过、正式签名可用或独立后审签结。
