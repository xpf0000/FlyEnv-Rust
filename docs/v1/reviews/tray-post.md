# 桌面托盘与主窗口独立后审

行为项 `application.tray`，审查人 visual，macOS arm64。原版 `c39c72d`，原生正常窗口 `e45faf8`，Classic 菜单修订 `bbc25b4`。已核对原版显示器与退出策略、原生控件选择和操作目标。系统状态栏鼠标与 VoiceOver 交互待解锁后实测。[正常主窗口与面板证据](../evidence/macos/tray.md)

- 在固定原版执行 `./node_modules/.bin/tsx scripts/window-presentation-test.ts`，36/36 通过，涵盖异步显示取消、显示器变化及全屏。新版以 `node --experimental-transform-types tests/architecture/tray-placement.mjs` 独立复验四边图标、负坐标副屏和受限工作区。已存布局图为正式 Modern 面板组件，大小 270 × 435 点。
- 对原生 Tray.ts 的实际模块注入私有菜单接收器、16 个具名组及 2 个服务。初版在 More 内丢失具名组与服务间的分隔线；原版 TrayManager 先放分隔线，再从第 16 个可执行项切入 More。`bbc25b4` 同一检查通过。顶层保留 15 个控制及显示主窗口、退出；More 的第 16 组点击回送自身 ID。设置未就绪时只暴露显示与退出；销毁 owner 会清除 Tray。此检查执行实际菜单生成和回调，使用内存接收器。
- 核对安装的 NSH 0.8.1 macOS 平台代码。Classic 未设置 onClick，原生 NSStatusItem 持有菜单；Modern 配置 onClick，主键事件携带图标框，副键或 Control 点击由 AppKit 显示菜单。WindowRequest::Focus 调用原生 show(..., true)。主窗口关闭走 hide；主动退出复用应用的确认与服务收尾。同一运行下的隐藏窗口、Redis 原 PID 的 PONG 及重开 Classic 偏好已有正常 AppKit 记录。
- 独立只读查询会话得到 `CGSSessionScreenIsLocked = true`。真实系统状态栏图标点击、VoiceOver 展开 Classic 菜单、系统菜单点业务控制后回到主窗口、跨真实显示器和 Windows/Linux 桌面仍待实测。Modern 缺少图标框时使用原生菜单作为回退，原版另有光标定位路径。

在 `bbc25b4` 独立重跑正常入口与面板夹具：隐藏主窗口后 Redis 8.6.0 的 PID 3242 继续在 51822 回应 PONG；重开同根保留 Classic。使用正式面板函数打开真正的第二个 AppKit 窗口，测得 270 × 435 点（540 × 870 像素）。系统菜单级别的未验项仍如上。
