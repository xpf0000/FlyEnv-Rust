# 帮助程序迁移复核

2026-12-28。原版固定在 `c39c72df`，Rust 起点为 `a8715b64` 及已有未提交改动。结果来自本轮工作区。**状态为 IN_PROGRESS**。三端共用的程序版本、平台身份和历史兼容边界见[工作包](../modules/helper.md)及[协议](../../../helper-go/contract/README.md)。

| 从哪里进入 | 已观察到的结果 | 还需要的证据 |
| --- | --- | --- |
| macOS 与 Linux 设置中的「修复」 | macOS 已登记且健康时只检查。Linux 进入维护终端。主动安装时禁止重入。失败后可关闭并重试，成功后保留输出 | macOS 新系统上的首次提权、真实拒绝、替换旧服务与发布中断回滚 |
| 业务请求报错后的安装确认 | 多个请求共用同一次确认。授权进度与实际进程分别结束。用户取消不会触发安装。超时后迟到授权、再次读取与退出见 [Linux 客机](linux/helper.md#等待系统授权与退出) | macOS 与 Windows 的真实系统确认，以及 Linux 其他桌面和架构 |
| 安装后的站点同步 | 读取最新站点记录、回执及偏好。系统 Hosts 和预览文件分别校验主域名、别名与双栈地址。独立补写失败保留安装结果 | 各平台私有文件与用户身份的联合验证 |
| Windows 首次提权和设置切换 | 首次选择、保存失败、过期请求、管理员直通、修复、切回 UAC 和停用失败都有分支测试。另有 [21 对授权状态截图](macos/helper.md#设置页和折叠侧栏) | [Windows 隔离账户复核表](windows/helper.md#在隔离-windows-账户复核)，含换账号提权、管道、服务、计划任务、NTFS、ACL 和注册表 |
| 特权操作调用方 | 端口、服务启动、系统 Hosts、证书、站点备份、环境与命令、登录项、PHP 和 Tomcat 分别由原功能入口触发。具体范围见[调用方与差异](../modules/helper.md#依赖帮助程序的正式入口补充) | Windows 服务、JVM 和实际系统信任等仍须实机检查。PHP FastCGI 管理与对应重启尚未完整覆盖 |

## 复测记录

宿主为 macOS arm64，Linux 使用无磁盘、无宿主挂载、无网络的 Debian 13 arm64 客机。命令在仓库根执行，Go 命令位于 `helper-go`。下表包含不同阶段的回归，有重叠的用例不相加。

| 复测 | 结果 |
| --- | --- |
| [同状态原版及原生窗口命令](macos/helper.md#同状态界面和操作) | 设置、提示和授权 66 对，180 个控件的 720 个坐标和尺寸值在各自的 1 或 2 逻辑像素容差内。窗口消息 27 对，另有三张末行。Windows 说明及断点 21 对，684 个坐标和尺寸值最大差 0.8671875 逻辑像素，28 行文字边界最大差 1。手工 Hosts 12 对，另查端口与系统环境窗口 |
| [安装终端](macos/helper.md#手动安装的终端内容区) | 三档原版 XTerm 与原生网格一致。12 对安装中及结束帧共 21 行，文字边界最大差 2.5 逻辑像素。另有 3 张原版拖选、12 张 AppKit 拖选、15 次 AppKit 私有粘贴板复制和 [GTK 实窗](linux/helper.md#桌面授权与安装后补写)。保留字形、光标相位、滚动条、浅色面板合成及选区混色差异 |
| `nsh check`、`nsh build App.tsx`、`tsc --noEmit -p tsconfig.json` | 通过。NSH 构建仍提示跳过不支持的 @font-face 规则 |
| `nsh test tests/ui/Helper.test.tsx --target macos` | 16 项通过。另测 TerminalProviders、MkCertTask、PhpCreate、PhpPortTerminal 共 7 项。启动、设置导航及注册表测试见下文 |
| `nsh test tests/ui/<用例>.test.tsx` | HelperSelection 2 项、WindowsHelper 20 项、WindowsCommand 7 项、WindowsSystemHosts 1 项通过。WindowsCommand 需要用例指定的平台。HelperSelection 依赖无窗口测试剪贴板 |
| `node --experimental-transform-types` 逐个运行 `tests/architecture/*.mjs` | 32 个脚本通过，其中 helper-messages 35 项。覆盖忙碌、关闭后迟到结果、取消、回放、软折行、输入和输出错误分流 |
| `python3 -B tests/parity/verify-helper-macos-installer.py -v` 及 `python3 -B tests/parity/verify-helper-macos-prompt.py` | 隔离安装脚本 18 项、授权小程序 7 项通过。使用真实编译签名工具和替身服务路径。日用系统只复核已安装 v51 的健康状态，未替换服务 |
| [本机 arm64 Release 归档](macos/helper-package.md) | ThinLTO、本地 ad hoc 签名。解包后校验应用、帮助程序、授权小程序和插件进程。三次启动均观察到首窗。正式提权仍需原团队的签名 |
| [Linux 系统与桌面命令](linux/helper.md#复测) | 真实套接字、sudo、系统授权代理、systemd、站点和前台服务已复核。GTK 从未安装到可用、重新维护、拒绝、超时、退出共 13 个独立场景，101 张截图 |
| `cargo test --locked --offline` 的所选应用、平台、Core、Tools、Hosts、PHP、Tomcat 库测试 | 分组 144 项通过，另以 avifenc、avifdec 单独通过默认跳过的 AVIF 回环。站点链接 5 项、二维码文件名 1 项及受控选择 5 项通过。Hosts 库全组 118 项通过，3 项隔离测试默认跳过 |
| `cargo test --locked --offline -p flyenv-application --lib legacy_site_backup` 及 `python3 -B tests/parity/legacy-sites/run.py` | 常规测试 7 项通过。使用固定版真实站点备份额外通过 1 项 |
| `go test -mod=readonly -count=1 ./...`、`go vet -mod=readonly ./...` | 通过。Windows AMD64、ARM64 交叉构建通过。`python3 -B scripts/test-package-helper.py` 的 3 项归档用例通过 |
| [Windows 检查命令](windows/helper.md#已执行) | Zig 辅助的 `cargo check --target x86_64-pc-windows-gnu` 覆盖应用、模块、原生扩展和桌面宿主。PowerShell 7 执行传输与授权模拟。没有实际改动 Windows 主机 |
| `python3 -B scripts/check-architecture.py --runtime --self-test`、`python3 -B scripts/check-wire.py --write --self-test` | 注册、边界和协议反例通过。匹配 84 个 DTO 或枚举和 650 个模块方法 |

正式应用通过 `python3 -B tests/ui/verify-helper.py --screenshots-dir "$D/app"` 从侧栏进入，见 [macOS 实窗步骤](macos/helper.md#设置页和折叠侧栏)。另跑 Appearance、Registry、Gate0。ShellNavigation 的版本页签断言在本机发现已装 Nginx 后失败。用独立数据根且仅对子进程隔离已安装版本目录后，两项通过。另在实际发现版本的条件下确认返回错误日志页签。未更改 Nginx 的选择逻辑。

## 尚未通过的检查

- `cargo clippy --locked --offline --no-deps --lib -- -D warnings` 按受影响的 25 个包分别用 `-p` 指定，另查 helper、helper_tomcat、helper_site_backup 三个应用集成目标，均通过。新增备份测试中的多余克隆已修复。应用全测试目标仍在 `crates/application/tests/wire/ai_cli.rs:255` 报多余借用。完整依赖检查还会在 Tools 与 llama-cpp 的既有代码中报错。
- `cargo fmt --all --check` 报告原有的插件清单 schema、caddy_service 测试、ai-cli 入口和 PHP 扩展 approval 文件的格式差异。`git diff --check` 通过。
- `ohmyrust doctor --json` 和 `ohmyrust deps --cwd "$PWD" --json` 通过。`ohmyrust audit --cwd "$PWD" --json` 退出 2。全工作区 87 项错误、268 项警告。在未提交差异行上标出 119 项，含独立测试模块的 74 处 unwrap、8 处 panic 宏及 37 项结构警告。该行范围也包括任务开始前的未提交改动。
- 三个库存 ID 的 `python3 -B scripts/check-migration.py --plan <ID>` 均能生成计划。六项行为记录已检查来源和嵌入输入，`python3 -B scripts/test-check-migration.py` 的 55 项通过。三个 `--target <ID> --self-test` 均缺正式验收文件。计划中仍有未关闭的来源判定。`surface.helper` 还匹配已经按 `module.hosts` 登记前审的 `hosts.unix-writer`。这项共享行为仍需联合复核。
- `python3 -B scripts/check-migration.py --self-test` 首先报告 `module.apache/apache.foreground-service` 的历史独立后审缺失或过期。未改动旧签收记录，也未将 `setting.FlyEnvHelper`、`setting.WindowsElevationMethod` 或 `surface.helper` 调整为已完成。
