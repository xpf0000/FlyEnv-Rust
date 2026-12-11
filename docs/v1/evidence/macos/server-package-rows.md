# Nginx 与 Redis 的 Homebrew、MacPorts 行操作

macOS arm64。正常 App.tsx 的系统读取使用临时用户目录和临时 Homebrew 缓存。读系统安装记录、查看确认并取消；命令成功和失败的写入使用另一个数据根及私有管理器前缀。

| 本机来源 | 读取结果 |
| --- | --- |
| [Nginx，Homebrew](nginx-brew-row.png) | 可用 1.31.11，实际已安装 1.27.5。 |
| [Nginx，MacPorts](nginx-port-row.png) | 可用 1.28.0，此包未安装。 |
| [Redis，Homebrew](redis-brew-row.png) | 可用 8.12.2，实际已安装 8.6.0。 |
| [Redis，MacPorts](redis-port-row.png) | 可用 7.4.2，已安装的 7.2.1_0 未激活。 |

四幅图来自 1200 × 800 的生产窗口。逐行打开确认并取消，再核对来源、可用版本、已装版本和操作。另一个窗口中先明确选中实际 Nginx 和 Redis 可执行文件，逐行确认安装并卸载，通过私有管理器前缀启动真实 PTY。每次关闭终端后，来源行切换操作；私有文件和命令记录独立证明安装或移除。两种选择偏好文件前后一致。系统数据运行没有写入版本选择。两次启动之间遇到过 macOS 开发宿主进入应用前 SIGSEGV，单独重跑受控模式通过。

受控真实 AppContext 和 PTY 按四条路径安装再卸载。Redis 的两种目标为 fixture/cache/redis@7 和 redis7。退出后重读目录能获得实际标记；MacPorts 清理失败返回 23 并允许重试；旧版本行在包已安装时再次请求安装得到 catalogChanged。一个 Nginx 变更存续时，可以恢复到原来的 PTY；来自 Redis 行及 Nginx 旧底栏的并发包变更返回 busy。正常关闭回收会话。

```sh
cargo test -p flyenv-application --test server_package_rows --test mongodb_packages
cargo clippy -p flyenv-application -p flyenv-nginx -p flyenv-redis --all-targets -- -D warnings
python3 scripts/check-architecture.py --runtime
nsh test tests/architecture/Homebrew.test.tsx --target macos
nsh check App.tsx
python3 tests/ui/verify-server-package-rows.py --screenshots-dir /tmp/flyenv-server-package-rows
```

Linux 上的 Homebrew 尚未实机验证。系统提权交互、变更真实系统包、原版停服升级和自动更新策略均需各自的验收。[前审](../../reviews/package-row-actions-pre.md)
