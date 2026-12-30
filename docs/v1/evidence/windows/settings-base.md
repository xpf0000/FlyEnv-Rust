# 设置 → 通用 · Windows

2026-12-29 在 macOS arm64 使用 NSH 0.8.1 运行 `nsh test tests/ui/GeneralPlatforms.test.tsx`。Windows 分支通过。测试挂载真实 General 组件，指定 Windows 平台与 1200 × 800 视口，使用隔离的偏好与剪贴板。

同日使用 rustup 目标、Zig 0.14.1 的 cc 与 ar 包装脚本，在 macOS 离线执行 `cargo check --locked --offline --target x86_64-pc-windows-gnu -p flyenv-application -p flyenv-native --lib`。Windows x64 两个库检查通过，警告指向本轮未改动的源码。此步骤未链接发行程序，未启动目标系统。

- SGB01、SGB18。没有 Homebrew、MacPorts 或旧版导入入口。下滚后有登录自启、服务自启、Windows 提权方式，没有 Unix 帮助程序。
- SGB06。复制前使用无关的剪贴板值，点击后读回已确认的代理命令。草稿与命令分离。
- SGB17。现代选中，经典未选中。

同环境的 `nsh test tests/ui/WindowsHelper.test.tsx` 和 `nsh test tests/ui/WindowsCommand.test.tsx` 分别通过 20、7 项。覆盖取消提权、失败恢复、命令环境及所选文件回执等分支。

由 macOS 上的 HelperCapture 分别渲染 800、1200、1519 点窗口。Windows 选择提权方式、登录和服务开关、问号提示及 UAC 与 Helper 切换的 30 组状态通过原版对照，另验 21 组侧栏及权限上下文。授权标题提示在两个宽窗中的横坐标为 297.5，原版为 297。复测命令见[帮助程序与换源](../macos/settings-base.md#帮助程序与换源)。

以上为控件夹具。未在 Windows 桌面运行完整窗口、托盘、UAC 或真实登录项。复测时按[通用验收表](../../modules/settings-base.md)从侧栏进入并使用独立数据目录，记录取消 UAC 后的状态、开关重启回显和真实托盘。
