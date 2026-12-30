# Windows 帮助程序验收

2026-12-28。原版 `c39c72df`，新版起点 `a8715b64` 和本轮未提交工作区。环境为 macOS arm64。**Windows 原生系统验收尚未完成**。本页区分真实执行、隔离替身和待验场景。

## 已执行

- `pwsh -NoProfile -NonInteractive -File tests/parity/verify-helper-windows.ps1` 同时执行 [安装诊断反例](../../../../tests/parity/verify-helper-install-errors.ps1)。PowerShell 7 运行真实的错误分流、任务读取与诊断函数。覆盖取消、拒绝启动、管道连接失败、已启动未收认证回执、退出码、第一条标记、大小写、空输出、中文、未知标记及任务诊断本身失败。目录重解析点和权限错误应先于任务访问，缺少及停止的任务分别报告，不尝试启动。模拟 COM 与文件属性不能证明真实 ACL 或 UAC。临时文件验证日志只读末尾 3072 字节，非提升子进程实发 0 和 1 两种回执。
- `cargo check --locked --offline --target x86_64-pc-windows-gnu -p flyenv-application` 使用 Zig 作为交叉 C 工具链，包含原生命令、环境、登录项、程序探测和系统 hosts。已编过 PHP、Composer、Gradle、Erlang 四种 Windows 安装行。仍有仅 Unix 注册的依赖警告。
- `pwsh -NoProfile -NonInteractive -File tests/parity/verify-helper-windows.ps1` 在 macOS PowerShell 7 解析模板、编译受支持的 C# 部分、验证私有命名管道交互、签名及拒签、回包丢失、实例结构、健康判断、修复、停用与目录恢复分支。系统注册表、计划任务、提升和系统身份采用替身。机器 PATH 用内存值验证空项、同名、大小写、并发修改及附带变量。未调用真实 UAC 或写注册表。
- `cargo test --locked --offline -p flyenv-application --lib -- windows_privilege command_env::priority command_env::windows_aliases` 的 16 项包括跨代次选择、取消、确认前禁止消费、同一回执不能用两次、NTFS 优先排序、路径冲突只重算一次，以及临时目录中真实批处理文件的创建、同名重试、外部篡改和删除。
- `cargo test --locked --offline -p flyenv-platform --lib -- discovery::windows windows_environment windows_link` 的 5 项覆盖文件名和目录层级、环境缓存失效、卷探测和联接缓冲区。实际创建 NTFS 目录联接仍待 Windows。
- `cargo test --locked --offline --lib -p flyenv-composer -p flyenv-gradle -p flyenv-php -p flyenv-interpreters -- windows:: discovery::tests::scans_binary` 的 5 项覆盖 PHAR、版本名、错误分布包和 PHP 配置。PHP 复用既有 php/CA 隔离目录下的 CA 文件，随包文件和原版 Windows 的 cacert.pem 字节相同。
- `python3 -B scripts/test-package-helper.py` 使用真实 Go Linux ELF、Windows PE 和替身桌面程序及许可证输入检查归档逻辑。Windows 实际桌面打包、签名和安装尚待验证。
- 选择、登录项、环境编辑器、端口对话框及 Windows 修复的同状态截图与复测命令见 [macOS 上的原生窗口记录](../macos/helper.md)。 另有[侧栏断点和管理员状态](../macos/helper.md#设置页和折叠侧栏) 21 对对照，覆盖停用按钮换行和管理员跳过修复。仍需在 Windows 的真实用户令牌与字体环境下分别复验。

## 手工系统 Hosts

`nsh test tests/ui/WindowsSystemHosts.test.tsx` 用模拟 Windows 环境及非 C 盘的系统路径，首读失败不建空编辑器，显示宿主返回的路径。重试通过后，拒绝写入保留草稿，确认成功的回执更新摘要，再保存不触发第二次受保护读取。与 Unix 的写后读取流程分开检查。Rust 的 `writer::windows::tests` 另检查替换句柄、正文未变、身份变更和回执丢失。

实机复测用隔离账户，分别按普通读成功但写被拒、读写都被拒、撤回首次选择、切换授权方式、确认等待时更换文件操作。核对系统驱动器、最终文件身份与正文、重试次数、实际授权次数和编辑器状态。只应改动原确认的文件。没有取得此处的实机结果。

## 资源和文件分支

- `pwsh -NoProfile -NonInteractive -File tests/parity/verify-helper-shell-runtime.ps1` 验证 PowerShell Prompt 安装、切换和恢复。PowerShell 7 在 macOS 上实际执行，执行策略使用替身。另用 Bash 5.3.9 运行 `bash tests/parity/verify-helper-git-bash.sh`，用受控 cygpath 检查带引号的路径、目录切换和清理。系统 Bash 3.2 的单引号替换与原版存在相同限制，保留原脚本。不能据此判定真实 Windows Git Bash 已通过。
- `nsh test tests/ui/WindowsCommand.test.tsx` 的假客户端覆盖 PHP 和 PHP-FPM 共享行操作、菜单、默认按钮、禁用函数、错误日志的取消和变化。PHP 受限文件测试用 macOS 的真实无权限临时文件、私有 CGI 替身与受控读写回执。先复现打开后保存多一次特权读、默认模板提前读取和关闭按钮被成功提示遮挡，再按工作包回归。检查主文件、默认文件、原始 BOM、UTF-16 两种字节序、普通权限重试及日志轮换。点击定位不读取受保护正文。首开配置不读取默认正文。日志自动观察不写 ini。
- `cargo test --locked --offline -p flyenv-php --lib -- windows:: disabled::` 上述 15 项通过。`go test ./...`、`go vet ./...` 在 helper-go 通过。用 `GOOS=windows GOARCH=amd64 CGO_ENABLED=0 go build` 生成 PE32+ x86-64。PowerShell 夹具另验 CGI 根、bin、sbin 和错误目录、角色、身份和消息体。系统 ACL 和 RunAs 仍需真实 Windows。
- 受限 PHP 文档正文上限 1 MiB。Helper 的整体 JSON 请求另有既存 1 MiB 上限，含路径、认证字段和 Base64 的写入上限略低于 768 KiB。编码后超过传输上限的写入在派发前报错。UAC 不经该管道。原版不受限的任意文件及通用提权命令没有据此开放，保留数据目录、安装身份、文件类型和现有覆盖确认的保护。

## 原生文件选择与首次确认

macOS arm64 上的 Windows 条件测试。CGI 用临时目录和真实文件权限，RPC 用受控回执，UI 的操作系统由无窗口测试器指定。下面的权限分支不代表已经在 Windows 桌面获得授权。

- `nsh test tests/ui/WindowsHelper.test.tsx` 20 项、`nsh test tests/ui/WindowsCommand.test.tsx` 7 项覆盖导入、图像、取消、无确定回执、仅一次安装提醒、PHP 文件续办与项目环境抽屉。先复现第二个 CGI 请求首个 CGI 的权限、取消 exec 后清空全部同名项，再核对读写使用点击的程序、重复值只减一项。测试抽屉从真实点击挂载。
- `cargo test --locked --offline -p flyenv-application -p flyenv-platform -p flyenv-php -p flyenv-tools --lib -- --include-ignored windows:: windows_registration windows_privilege windows_outcome image_compress:: disabled::` 检查回执长度、待选动作、安装身份、失效选择、日志、图像格式与实际预览导出。含 AVIF 反例，需本机有 avifenc 与 avifdec。
- `pwsh -NoProfile -NonInteractive -File tests/parity/verify-helper-windows.ps1` 还覆盖多级相对 CGI、非 ASCII 目标、新建和已有图像、签名、回执丢失及 UTF-16 文件改名结构。已用 Go 交叉构建 amd64 和 arm64 程序。受限读取最多 5 MiB，受限图片正文最多 6 MiB，既有文件还需能完整备份。Helper 整帧上限先于正文上限，UAC 使用私有管道，不受 Helper 的 1 MiB 限制。

## 在隔离 Windows 账户复核

使用干净快照的受控账户和真实打包程序。普通用户、已提升、已保存 UAC、已保存 Helper、首次选择及取消分别执行。检查 SID 和数据根、服务任务 ACL、命名管道、同源双备份、过期实例及开机登录触发。身份或来源冲突时不得用覆盖安装消除证据。确认不重放已经派发的写入。

对系统 hosts 先预览再确认，核对用户编辑、并发改动、退出清理和 DNS 刷新。用临时测试发行目录查安装行和别名，分别测 NTFS 与非 NTFS，确认原文 PATH、HOME、FLYENV_ALIAS、广播、新终端环境、冲突后刷新和启动项开关。检查只读操作及管理员模式不要求多余选择。最后恢复快照。

分别用默认根内的受管 CGI 和自定义安装测试文件对话框。单独限制 php.ini、php.ini.default 和 var/log 下日志的读写。比较打开、加载默认、编辑保存、禁用函数、清空、刷新及关闭。保留原始权限设置，逐项验证普通成功、短暂拒绝、拒绝后选择、取消、移除文件、替换同名文件、核对旧光标以及回执丢失。复核 NTFS 文件 ID、链接、重解析点和普通 ACL，记录恢复现场后的状态。

在新账户测试两个 PowerShell 配置文件和 Git Bash，逐一检查项目新建、编辑、快速修改、撤销、目录继承和临时环境恢复。另在快照中测试受管 CA 已存在、导入、拒绝、名称相同但指纹不同以及调用后丢回执。用证书存储区前后对照和实际 HTTPS 握手分别验收。

通过系统对话框选取已拒绝常规操作的文本和每种格式的预览目标。首次确认中替换文件、替换目录、改变普通访问权限或关闭窗口。确认不会对后来同名对象续写，未确认发布不会定位文件。再按两种提升方式检查原有同内容及新建文件的不同回执。复验旧开发包时重装配套的 v52 帮助程序，以排除更早的同版本开发产物尚未接收选定文件参数的情形。

### 根证书查询

复核原版 `src/fork/module/Host/SSL.ts:90–94`、`src/shared/WindowsHelperFallback.ts:2088–2098` 和删除前 043533fa 的 `scripts/windows-privilege-choice-test.ts:263–272`。本次新增的第一版精确指纹查询会对同名异证多弹授权，已改回按完整名称查询。保留实际导入和导入后读回的指纹保护。原版 Go 的一参数 Windows 查询在 `module/host.go:138` 返回不支持。普通读取权限失败才可能走此分支。

在 macOS arm64 用 PowerShell 运行 `tests/parity/verify-helper-windows.ps1`，内存库验证同名异证、不同大小写、额外主体字段、错误、缺失或变更指纹、重复导入和精确回读，独立管道验证单参数查询的签名与失败。Go 单测、vet、Windows amd64 构建及 Rust Windows GNU 应用交叉检查通过。未触碰真实机器根库，待真实 Windows 复验上述回执。

## 已装 Tomcat 和文件恢复

[独立前审](../../reviews/helper-windows-service-pre.md)、[后审](../../reviews/helper-windows-service-post.md) 与 [补审](../../reviews/helper-windows-service-followup-post.md) 覆盖 WTS-01 至 WTS-12。后审之后，已按原版补入同名端口判断、保留旧行 Web 列，PHP 普通轮询补上文件身份。脚本和样本见 [macOS 分支复测](../macos/helper.md#站点修复和同名端口)。

在 macOS arm64 上以 Zig 作为交叉 C 工具链执行 Rust 的 x86_64-pc-windows-gnu 检查。应用库和独立的 `--test helper_tomcat` 编译通过。还检查了 Tomcat、PHP、Hosts 的 Windows 条件分支。完整的 application 集成测试集编译受原有 wire 样本限制。language_projects 依赖未注册类型，qdrant 和 rnacos 引用 Unix，部分模块没有对应 Windows samples。未把这些模块的缺项算成通过。

`pwsh -NoProfile -NonInteractive -File tests/parity/verify-helper-windows.ps1` 通过 40 种业务、恢复、健康和安装结果，另查签名管道、受限 XML 和日志角色、C# 编译、模拟账户目录及管道服务端 PID 不匹配。真实 Win32 分支只在 Windows 执行。Go 的 `go test ./...`、`go vet ./...`、`GOOS=windows GOARCH=amd64 CGO_ENABLED=0 go build -o "$D/FlyEnvHelper.exe" .` 在 helper-go 下通过。没有在 macOS 运行这个 PE 文件。

还需在独立 Windows 环境执行以下操作。

1. 用标准账户 A 和同一设备的管理员 B，分别以普通、UAC、Helper 打开 A 的 server.xml、web.xml、默认副本、控制台日志、站点日志和已选 PHP 的 ini。确认用 B 凭据后仍只触及 A 的已选目标，取消、变更首选或等待时替换文件均未重发。再试 B 自身和已提升进程。
2. 对持续写入的 JVM 日志测试读取、清空、跨午夜、轮换、同大小同时间替换、硬链接、同名重解析点及写回丢回执。测试接近 768 KiB 和 1 MiB 的 XML，按实际传输结果分开记录。Helper 的签名消息上限包括 Base64，不以 UAC 成功代替。
3. 两个不同版本及含空格、中文的安装目录，从安装行、站点表单和正在运行的实例进入，验证版本识别、私有目录联接、低端口、Job 归属、前台启动与停止、启动中断、切换选择及保存重启。核查无关 JVM、普通用户进程和旧 PID 目录均不受影响。另测手工旧 base、非 NTFS 与不可用联接，记录现有保护的冲突。
4. 用独立根库检查首次签发、同名异证、其他站点补签和用户启动时补签，逐次核对公开根及实际 SNI，取消后确认站点已提交且业务没有重放。核对后台启动、重复领取、旧代次请求和未签发都不增加系统写入。最后对照同语言、同主题、同尺寸的原版窗口检查选择、取消、重试和失败文案。

## 站点备份与系统写入

[原版 B1 至 B6](../../reviews/helper-host-backup-pre.md) 和 [现有数据保护的处理](../../modules/helper-host-backup.md)。2026-12-28 在 macOS arm64 使用临时数据目录，未修改系统文件。本轮执行以下检查。

- `node --experimental-transform-types tests/architecture/site-state.mjs` 在实际 Hosts 模块控制器中覆盖 Windows 菜单顺序和空列表、文件选择取消、迟到结果、挂载前离页、格式错误与超限、注册后同步成功或失败，以及取消导出和保存成功。曾分别因第二项仍是复制映射、错误文案和未挂载时的残留预览失败，修复后通过。测试中的选择框和系统权限由替身返回。 另补了不销毁模块直接切页的挂载与晚到两例，以及登记成功后互斥、开关并发和取消丢回执的反例。 用旧 PHP 计数与新 Tomcat 状态交叉覆盖新增首项、删除末项。修正前先得到 disabled 意外为 true 的失败。
- `nsh test tests/ui/WindowsSiteBackup.test.tsx` 运行真实预览组件的三个用例，验证已有行禁用确认、单次取消、单次确认、取消丢回执后不能显示误成功和文件变化后不能二次提交。没有在 Windows 打开选择框。 `nsh test tests/ui/SiteToolbar.test.tsx` 3 项和 `nsh test tests/ui/SiteNetwork.test.tsx` 5 项通过。导入同步时两个开关均有加载图标，More 和打开系统 Hosts 仍可用。
- `cargo test --locked --offline -p flyenv-application --test helper_site_backup` 在 macOS 运行 4 项，经真实的站点提供方读写临时目录。取消、旁件变化、过期令牌、已存在的主文件和旁件、硬链接、受管目录以及 5 MiB 和多一个字节均检查。三种旁件按站点回读，单个超过 5 MiB 的旁件仍可预览，合计超过 8 MiB 时拒绝。另用 `cargo test --locked --offline -p flyenv-application --lib legacy_site_backup` 跑 7 项，包括 Windows 工具栏的八字段逐个缺失。用 `python3 -B tests/parity/legacy-sites/run.py --original ../FlyEnv` 单独通过原版生成的两种备份测试。 另对照完全空表与仅有待审核 PHP 或 Tomcat 的表，后者可导出，编辑器可见条目及重名表仍为空。
- 交叉目标 `x86_64-pc-windows-gnu` 检查 NSH Windows 桌面入口、`flyenv-native`、Hosts、PHP、Tomcat 和应用的 helper、helper_tomcat、helper_site_backup 测试编译。独立后审后又对含 `TomcatListing.has_sites` 和 `Catalog.hasSites` 的版本重跑四组检查，均通过。Windows 路径接收和凭据检查随目标编译，macOS 公共测试不能替代 Windows 的拒绝、重解析点或 ACL 验证。

Windows 复测须在隔离用户及独立安装中从 PHP 和 Tomcat 两个项目的 More 进入，含没有站点的菜单。取消、含中文路径、外部普通文件、同名重解析点、应用根内、权限不足和已更换文件分别检查。拒绝和丢失回执不得重复登记。用默认受管根另核写入关闭的清理、IPv4 与 IPv6、首次授权、无变化和被拒绝的情况，分开比较系统文件、预览、偏好和登记修订。独立数据根下同步无写入的结果不能证明系统已更新。
