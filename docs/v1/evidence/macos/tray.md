# macOS 托盘生命周期

2026-12-11，macOS arm64。由正常 `App.tsx` 从侧栏进入设置后选择 Classic，再启动应用数据根内的 Redis 8.6.0。使用正常窗口的关闭入口后，原生窗口报告不可见，未弹退出确认，受管 PID 94756 仍在端口 61772 正确返回 `PONG`。结束开发会话后端口不再响应。重开同一个临时数据根，设置显示 Classic。

独立 AppKit 布局夹具调用正式 Modern 面板函数，用临时条目验证实际尺寸 270 × 435 点并留存截图。放置测试覆盖显示器四边、负坐标副屏和更小的工作区。真实 AppContext 的 Settings/Wire 测试覆盖无字段的旧配置、两种有效样式以及旧客户端保存时保留现有样式。

```sh
python3 tests/ui/verify-tray-lifecycle.py --redis /opt/homebrew/bin/redis-server --panel-screenshot OUTPUT
node --experimental-transform-types tests/architecture/tray-placement.mjs
cargo test --locked -p flyenv-application --lib settings::tests
cargo test --locked -p flyenv-application --test onboarding
python3 scripts/check-wire.py --write --self-test
```

测试时桌面会话处于锁屏。系统状态栏图标点击、从状态栏返回主窗口、从真实托盘点选具名组、Classic 菜单及多显示器交互尚待独立复测。窗口关闭与应用进程实际停止的证据来自正常窗口；图像来自复用正式面板组件的布局夹具。[Modern 面板](tray-modern-panel.png)

## Classic 状态图标复测

原版 `c39c72d` 的 Classic 菜单为默认组、具名组与服务共用 `static/run.png` 和 `static/stop.png`。新版采用同一对位图，并保留 Modern 面板自己的模块图标。后审先从 AppKit 宿主发现了旧版菜单把模块名当作图像来源的警告。更新后重跑的两次普通窗口没有该警告。隐藏首窗后，真实 Redis 8.6.0 的 PID 12016 仍在 57988 返回 PONG，退出回收端口，重开保留 Classic。正式 Modern 面板也在单独的 AppKit 窗口恢复了 270 × 435 点布局。真实系统状态栏点击仍待解锁验证。

`python3 tests/ui/verify-tray-lifecycle.py --redis /opt/homebrew/bin/redis-server --panel-screenshot OUTPUT` 退出 0。两次早期构建遇到本地磁盘不足，回收可重建的旧编译产物后完整通过。

## 签名包内的真实系统状态栏

2026-12-12 在解锁的 macOS arm64 会话运行签名包 `eae1a62`。测试使用该应用 PID 所属的 AppKit 状态栏项和原生关闭按钮。主窗关闭后从屏幕消失，Redis 保持原 PID 且返回 `PONG`。Classic 的系统菜单与 Modern 面板各自完成隐藏主窗时的停止和重启，核对旧进程及监听已经消失、新进程使用同一私有目录并读回原数据。两者均从托盘恢复主窗，Modern 面板随之关闭。[包的身份与签名](release-preflight-eae1a62.md)

- Classic 回环端口 55533、55534。实际 `Redis` 和 `Show Main Window` 菜单操作通过，退出 0。
- Modern 回环端口 55231、55232。点击状态栏项打开 270 × 435 点 AppKit 面板，实际 Redis 开关与恢复主窗操作通过，退出 0。

两轮均使用 MacPorts 归档已有的 Redis 7.2.1 二进制和 Homebrew Redis 8.6.0。运行结束后，私有测试进程和监听均已回收。系统 VoiceOver 和多显示器交互继续验收。

随后同一包在回环端口 55849、55850（Classic）和 55941、55942（Modern）完成具名组复验，两轮退出 0。主窗隐藏后，从实际托盘点选 `Release Redis Archive Group` 启动组指定的 Redis 8.6.0，读回其 RDB，再点同一项回收服务。主窗口及持久化偏好继续选择 Redis 7.2.1。组存储和实例身份记录见[启动组实测](startup-groups.md)。

```sh
python3 tests/ui/verify-packaged-redis.py --app "$app" --redis-server "$redis7" \
  /opt/homebrew/bin/redis-server --redis-cli /opt/homebrew/bin/redis-cli --check-tray classic
python3 tests/ui/verify-packaged-redis.py --app "$app" --redis-server "$redis7" \
  /opt/homebrew/bin/redis-server --redis-cli /opt/homebrew/bin/redis-cli --check-tray modern
```
