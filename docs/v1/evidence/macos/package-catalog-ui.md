# macOS 平台来源表与 Redis 显式版本

2026-12-11，Darwin 24.0.0 arm64。前端基础提交为 `33e6ebf`，真实入口在主树集成 `6f6e71d` 并接入 Redis 偏好 provider 后验证。每次从临时 FLYENV_POC_HOME 启动。Nginx 使用 App.tsx，Redis 使用包含完整 AppShell 的 opt-in RedisHarness。Homebrew 关闭 auto-update 与 analytics，MacPorts 只查询本地定义。

| 真实来源与窗口 | 可用版本 | 本机安装 | 独立系统剪贴板读到的命令 |
| --- | --- | --- | --- |
| [Nginx Homebrew](catalog-nginx-brew.png) | 1.31.10 | 1.27.5 | `brew uninstall nginx` |
| [Nginx MacPorts](catalog-nginx-port.png) | 1.28.0 | 空 | 两行：`sudo port clean -v nginx`，`sudo port install -v nginx` |
| [Redis Homebrew](catalog-redis-brew.png) | 8.12.1 | 8.6.0 | `brew uninstall redis` |
| [Redis MacPorts](catalog-redis-port.png) | 7.4.2 | 7.2.1_0，Inactive | 两行：`sudo port clean -v redis`，`sudo port uninstall --follow-dependents -v redis` |

## 签名包的系统包管理器确认

2026-12-12 在 macOS arm64 签名包 `eae1a62` 从 Nginx 的 Versions 进入 Homebrew 与 MacPorts。两种原生表格均能刷新。Homebrew 显示可用 1.31.11，本机安装 1.27.5。点选卸载显示 `/opt/homebrew/bin/brew uninstall nginx`。MacPorts 显示可用 1.28.0，本机无该 port。点选安装显示 `/usr/bin/sudo /opt/local/bin/port clean -v nginx` 和 `/usr/bin/sudo /opt/local/bin/port install -v nginx`。分别通过原生 Cancel 取消，复查两套管理器的安装记录、Nginx 所选程序和私有配置。Nginx 工作流验证实际 HTTP 200，退出 0。[签名包记录](release-preflight-eae1a62.md)

`--check-package-sources` 需要 PATH 中已有 Homebrew、MacPorts 和 Homebrew 已下载的 API 索引。测试把索引复制到私有缓存，并使用真实管理器查询。最初空缓存通过普通 Homebrew 读取也超过 30 秒，包内原生表格在测试等待期内仍显示加载中。改用临时索引副本后完成验证，退出后回收副本。

两套模块各自刷新两个来源。Nginx 四个既有终端操作仍可见，Redis 只显示目录。逐项把 CLI 的稳定版本、keg/port 安装版本、inactive 状态与窗口的行核对。MacPorts 如实显示本机定义较旧。初轮 Redis Homebrew 将 redis@8.12 别名误报为缺项。真实 `brew search -q --formula '/^redis@[0-9.]+$/'` 返回三个版本名，`brew info --json --formula redis redis@8.12 redis@6.2 redis@8.2` 返回三条 canonical 记录，其中 redis 声明 aliases=[redis@8.12]。修复后按同一 tap 的 aliases 识别该匹配，基础包只出现一次。独立重跑两模块四个来源，最终 Redis Homebrew 图中可见三行，没有缺项告警。

普通 `nsh test --target macos` 的 app.clipboard 记录测试环境中的命令。首次只靠它通过后，退出测试的 pbpaste 无法读到命令。实机脚本改用独立端口的 `nsh run --background` 加 `nsh test --attach=<port>` 定向点击；每次先放入临时标记，点击后用 /usr/bin/pbpaste 比较完整文本，四次相等。未执行复制的包管理命令。锁屏环境截图使用窗口自己的 AppKit 渲染。

**Redis 选择。** PATH 中有 /opt/homebrew/bin/redis-server。全新根打开 Redis，自动落在 Version / Homebrew。Service 表显示本机行且未选中。点击版本，等待 UI 确认，切至 Nginx 再返回 Redis，选择仍在。检查 redis/preferences.json 保存该行二进制。在相同根另启进程，初始为 Service，真实行仍被选中。独立 fixture 覆盖拒绝保存、非可信列表行、旧 owner 的在途/待发起写入以及下一 owner 读取顺序。

| 命令 | 退出码及结果 |
| --- | --- |
| `cargo check --locked -p flyenv-native`；`nsh check` | 各 0，使用主树既有 target |
| `nsh test tests/ui/PackageCatalog.test.tsx --target macos` | 0，4/4。来源/错误/重试/保留、旧 provider、Windows 单 Static 及 Redis 异步确认 |
| `nsh test tests/architecture/Installed.test.tsx --target macos`；`nsh test tests/architecture/BusinessProviders.test.tsx --target macos`；`nsh test tests/ui/StaticVersions.test.tsx --target macos` | 各 0，1/1、1/1、2/2 |
| `python3 tests/ui/verify-package-sources.py --module nginx --screenshots-dir docs/v1/evidence/macos` | 0，两次真实 pbpaste 相等，来源跨页恢复，偏好文件字节不变 |
| `python3 tests/ui/verify-package-sources.py --module redis --screenshots-dir docs/v1/evidence/macos` | 0，两次真实 pbpaste 相等，跨页/跨进程选择和磁盘偏好一致 |
| `python3 scripts/verify-redis.py --screenshots-dir /tmp/flyenv-manager-redis-service-shots` | 0，显式选择后配置测试通过，Redis 62478 实际 RESP PONG，CONFIG GET timeout=23；Nginx 62499 HTTP 200，两个端口关闭 |
| `python3 scripts/check-architecture.py` | 0，前后端依赖边界通过 |

Windows/Linux 来源选择走 fixture；真实系统表、Windows Redis Static、包安装/移除权限及其余版本来源继续由各工作包验收。
