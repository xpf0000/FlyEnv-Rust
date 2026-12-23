# 公共顶部提示的动画

原版 c39c72df 的 src/render/util/Element.ts 调用 ElMessage。Element Plus 2.14.4 的 theme-chalk/src/message.scss 与 base.css 定义以下动效。Rust 起点 4d7cf37f。

| 状态 | 实现与验收目标 |
| --- | --- |
| 成功、错误、处理中出现 | 从自身高度的负偏移滑入至原位置，同时淡入 |
| 手动、定时或任务关闭 | 从当前位置上移并淡出，退出时不拦截操作 |
| 堆叠位置改变 | 剩余提示上移，保留 16 点间距 |
| 减少动态效果 | 直接到达终态 |
| 悬停、按钮、文案 | 沿用原控件和计时逻辑，无新增选中、弹窗、拖动或持续动效 |

位移 400 ms，透明度 300 ms，CSS ease。只保留退出中的视图，不延长业务状态或重复写入历史。右下角活动通知不在此次范围内。

## macOS arm64 实测

实现 c69c75e1506c738dedbb25ecad273ab4bae0aadb。使用隔离数据目录，未修改用户日志。调试宿主已重载。没有重新打包，未切换系统减少动态效果设置，Windows 和 Linux 未测。

- `python3 -B tests/ui/verify-nginx-log-errors.py --motion OUTPUT.png` 通过。只读清空失败后手动关闭，恢复权限重试获得[成功提示](motion.png)，等待自动关闭。首次固定在 100 ms 采样有时只读到入场起点，改为每 32 ms 读取 UI 线程上的 AnimatedValue。错误高 44 点、成功高 42 点，四次过渡均在两个通道读取到起终点之间的值，核对目标、时长、通道身份和完成回执。仅测试宿主观察动画，静态图用于检查稳定位置。
- `python3 -B tests/ui/verify-log-files.py --screenshots-dir OUTPUT` 通过。两页各自清空、手动关闭、取消、切换及文件隔离通过。
- `python3 -B tests/ui/verify-nginx-permission.py OUTPUT.png` 通过。[长错误](motion-error.png)居中，手动和定时关闭、修复后启动、意外退出、再次启停通过。
- `python3 -B tests/ui/verify-mysql.py OUTPUT --scenario toast --mysql /opt/homebrew/opt/mysql@8.0/bin/mysqld`，8.0.46 隔离端口冲突回归通过。E8 管理抽屉和服务页分别仅一条顶部错误，顶距 16 点，手动关闭保留抽屉，服务页到时关闭。E7 启动失败后按钮恢复、进度消失，未产生服务 PID。仅复核公共组件消费者，未变更数据库模块。
- 通用测试宿主首次编译因可用空间不足主动中止。改用 native_window.live_window 连接 AppKit 的 PgAdminToastProbe.tsx，执行 PgAdminToast.test.tsx 的全部操作和断言，处理中提示手动关闭、结束、释放和错误叠加通过。堆叠位移动画与减少动态效果分支仅代码核查。
- `nsh check`、`python3 scripts/check-architecture.py` 通过。

PARITY module.mysql mysql.entry E8 c69c75e1506c738dedbb25ecad273ab4bae0aadb 管理抽屉和服务页分别仅一条顶部错误，顶距 16 点，手动关闭保留抽屉，服务页到时关闭。

PARITY module.mysql mysql.entry E7 c69c75e1506c738dedbb25ecad273ab4bae0aadb 启动失败后按钮恢复、进度消失，未产生服务 PID。
