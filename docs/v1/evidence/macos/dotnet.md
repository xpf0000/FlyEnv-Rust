# .NET macOS 入口、项目和 SDK

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，macOS arm64。对照[原版双语窗口](original/runtime-pages/README.md)和[迁移清单](../../modules/dotnet.md)。

```sh
TMPDIR=/private/tmp python3 -B tests/ui/verify-dotnet-projects.py --dotnet "$SDK_A/dotnet" "$SDK_B/dotnet" --screenshots-dir "$OUTPUT"
TMPDIR=/private/tmp python3 -B tests/ui/verify-dotnet-static.py --verified-cache "$APPROVED_SDK_ARCHIVE" --screenshots-dir "$OUTPUT"
cargo test --locked --offline -p flyenv-interpreters --test dotnet_live -- --include-ignored --nocapture
```

两个预编译包独立下载并比对同频道官方 SHA-512。安装和扫描命令只查版本。文件来自 Microsoft，测试使用临时复制目录，不写用户项目。10.0.405 的 233,688,102 字节归档解开是 5,630 项、674,801,454 字节。SHA-512 为 `4930fde3d05c805ea811953d18fdad639dc5b06d865a24a5cbfa19552ec136b5cd30795d73c9cac5df4ec7e3f8c9236df154d2edb3ee3adbee0156f674cf4543`，本地回执 SHA-256 为 `e9a9245d260d7d1b988906d5758749454d2b1448fd3cabee219cf753eedcec32`。8.0.428 的 210,034,414 字节归档解开是 5,559 项、622,022,273 字节，验证其 SDK 版本输出。

- 双语窗口 [项目七列](dotnet/zh-dotnet-list.png)、[14 项菜单](dotnet/en-dotnet-menu.png)与[六列服务](dotnet/zh-dotnet-service.png)通过。Sublime 后保留原版第二个 VSCode。9.0.303 和 8.0.409 为对照目录，1.0、1.1 频道同时展示 1.1.14，共用包回执。私有 PATH、备注、别名在重开时保持。
- 两套 .NET 同时运行，重启一个 PID，另一进程持续。退出回收两个进程及启动文件。中文冷启动先从侧栏起停，后进模块。项目跑 SDK 版本查询与前台休眠，验证进程所有权。[运行](dotnet/en-dotnet-running.png) · [日志](dotnet/en-dotnet-log.png)
- [Static](dotnet/zh-dotnet-static.png)、[精确 Homebrew](dotnet/en-dotnet-homebrew.png)、[Homebrew 错误保留目录](dotnet/en-dotnet-homebrew-error.png)、[MacPorts 空表](dotnet/zh-dotnet-macports.png)均实拍。MacPorts 未执行搜索和写命令。空表提示在表头下方居中。已装状态使用只读管理器夹具。
- 运行时进程回归覆盖 --version 失败、--info 在 stderr 返回可读 Host 且非零退出、缓存命中、未知输出隔离与复测。发布端严格限定 SDK 版本、频道、macOS RID、包 URL 和 SHA-512。包缓存重用仍取官方摘要，当网络不可用时只验证已有包的离线重开和删除。
- 正式窗口用预取的官方包完成[安装](dotnet/dotnet-installed.png)、[受管行](dotnet/dotnet-managed.png)、离线[取消](dotnet/dotnet-removal.png)和[确认](dotnet/dotnet-confirmed.png)卸载。目录删除后[服务列表清空](dotnet/dotnet-removed.png)，缓存保留。独立 Rust 实包复测 2 项、214.83 秒，坏缓存被废弃，真实下载后可取消，不留安装，随后两次缓存安装均传输 0 字节包体，伪身份被拒。
- 首次在线测试在 600 秒总时限结束，已接收 77,980,118 字节。新版流传输采用原版的持续读取模型，保留 30 秒读停滞保护、大小限制与取消。直连复跑退出 0，耗时 908.86 秒，覆盖实际取消、完整下载 233,688,102 字节、安装、重装零包体、重开与卸载。

检查通过的范围包括 Rust 模块、实例缓存、应用项目、Clippy、计划检查、NSH、类型和协议（63 DTO/枚举、232 方法）。Nginx 与 Redis 验证 HTTP 200、PONG、配置、日志、重开偏好及独立停止。继续核对实际系统安装、旧数据和 MCP，当前部分验收。

另在实际 .NET 项目运行时请求卸载，拒绝后保持可执行文件，停止后相同回执可卸载。实包补测 2 项通过，223.34 秒。MacPorts 缺失页使用生产组件的 AppKit 测试验证两个链接和提示，未改动本机 MacPorts。
