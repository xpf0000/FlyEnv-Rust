# 全局 Toast 图标居中

2026-12-23 macOS arm64。起点 7f899f66，修复 a18827a0。前审对照原版 c39c72df 的 src/render/style/index.scss 中 el-message__icon 与 el-message__closeBtn。用户指出红色圆内的叉偏下。旧实现把文字框居中，符号位置仍受字体基线影响。当前使用 Element Plus 原始 SVG 路径，图形和外圆共用坐标系。右侧关闭按钮同样使用方形 SVG。消息内容、计时、动画和服务逻辑未变。

## 实窗检查

macOS NotificationProbe 设为 480 × 400，分别触发 error、saved、pending，等待 550 ms 后截取窗口顶部。双行错误、单行成功与处理中提示的图标都与消息垂直居中。

![双行错误](toast-error.png)
![保存成功](toast-saved.png)
![处理中](toast-pending.png)

- `nsh test tests/core/Notification.test.tsx --target macos` 两例通过。分别核实普通消息和独立任务的图标与关闭按钮为 16 × 16 pt，纵向中心与提示框相差小于 1 pt。
- `python3 -Bu tests/ui/verify-nginx-log-errors.py --motion` 通过，覆盖失败、重试、关闭和动画。
- `nsh check` 和 `python3 scripts/check-architecture.py` 通过。未重新打包，Windows 和 Linux 未验。
