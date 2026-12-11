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
