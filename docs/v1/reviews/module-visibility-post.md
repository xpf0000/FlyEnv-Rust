# Settings 内置模块显隐首段独立后审

行为编号 `settings.module-visibility`；独立审查 ui_pre。

复核源码 `76cba08` 及随后对首读、失败导航、卡片测宽的修订。核对原版 `c39c72d` 的 Setup/Module、Module.watchShowHide、分组 guard 和 A7.3 调度证据。通过内置 Settings 显隐首段。

- 普通内置服务在原版显示时 fetchInstalled，隐藏且有安装时尝试 stop。此处按 A7.3 保留运行 owner，观察已隐藏的活动模块，回显时复用实例。实施方通过正常 App.tsx 运行、隐藏、重显、再次隐藏并退出，四个检查点同一 Nginx PID 74852、HTTP 200，退出后 PID 与端口均消失。独立重跑 64 模块调度测试，首用 1 构造/1 扫描/1 状态，隐藏运行时每拍一次查询，最后活动结束后空闲定时器归零。
- 守卫按点击时的组成员和对象身份逐一等待。取消、被移除/替换或写盘异常保留已提交偏好。成功按磁盘回复整体更新导航；分类部分勾选表示至少一项可见。持久化按明确键写，跨平台、未知项目键仍在。原版 startup-group 的 stopForHide、插件及自定义 action 仍由后续真实 owner 接入。
- 独立用独占临时根及后台 AppKit 窗口复测。刻意写入坏 JSON，页面有读取错误与可操作的重试。恢复为部分勾选的 Site 分类后，锁住 module-visibility.lock 再点击整组，窗口显示真实 I/O 错误，hosts 仍关、mkcert 仍开，原文件逐项相同。释放测试锁后同一点击成功，hosts 和 mkcert 同步关闭，隐藏项从导航移除，Settings 可达，已有 future-custom=false 也在文件中。用相同根启动第二进程，整组和导航按磁盘恢复。
- 后审找到启动时 Bootstrap 虽挡住 initialize、Router 仍可提前挂载隐藏业务。修订后 AppShell 对首次加载延后挂载客户视图，读取失败使侧栏仅显示 Settings。用持久化隐藏 nginx 的干净业务根冷开，导航无 Nginx、无 nginx-tabs，数据根也未创建 nginx。坏文件恢复、写失败和再启动的整条链再次通过。另核对了 NSH Switch 实际的 accessibility.checked 字符串，验收脚本据此修正。
- `node --experimental-transform-types tests/architecture/scheduling.mjs`、`cargo test --locked -p flyenv-application --lib separate_groups_and_stale_clients_preserve_existing_preferences` 均退出 0。正常后台窗口独立驱动 `nsh run App.tsx --background --target macos --port <port>` / `nsh test App.tsx --attach=<port>`，用新根完成损坏、加载、写失败、重试、重开和隐藏默认项检查。真实 PID/HTTP 脚本见 `tests/ui/verify-module-visibility.py`。Windows/Linux 实机、首次选择和真实启动组守卫为独立工作包。
