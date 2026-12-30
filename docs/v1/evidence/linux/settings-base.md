# 设置 → 通用 · Linux

2026-12-29 在 macOS arm64 使用 NSH 0.8.1 运行 `nsh test tests/ui/GeneralPlatforms.test.tsx`。Linux 分支通过。测试挂载真实 General 组件，指定 Linux 平台与 1200 × 800 视口，使用隔离的偏好与剪贴板。

同日使用 rustup 目标、Zig 0.14.1 的 cc 与 ar 包装脚本和本地 aarch64 OpenSSL SDK，在 macOS 离线执行 `cargo check --locked --offline --target aarch64-unknown-linux-gnu -p flyenv-application -p flyenv-native --lib`。Linux arm64 两个库检查通过，警告指向本轮未改动的源码。此步骤未链接发行程序，未启动目标系统。

- SGB01、SGB18。没有 Homebrew、MacPorts 或旧版导入入口。下滚后有登录自启、服务自启及帮助程序，没有 Windows 提权方式。
- SGB06。点击复制后，夹具剪贴板从无关值变为已确认的代理命令。
- SGB17。经典选中，现代未选中。

由 macOS 上的 HelperCapture 分别渲染 800、1200、1519 点窗口。Linux 帮助范围提示、服务开关和安装中、结束状态等 15 组对照通过。终端分别为 61 × 18、97 × 24、125 × 30，与原版相同。安装时的终端处在可滚动的弹窗中，完整系统授权和实际托盘行为仍须上机检查。复测命令见[帮助程序与换源](../macos/settings-base.md#帮助程序与换源)。

以上为控件夹具。未在 Linux 桌面运行完整窗口、托盘、Helper 授权或 XDG 自启。复测时按[通用验收表](../../modules/settings-base.md)从侧栏进入并使用独立数据目录，记录拒绝授权后的状态、真实托盘和 XDG 重启回显。
