# 设置显隐实机验收

macOS arm64，正常 NSH App.tsx 窗口及临时数据根，用本机 nginx 1.27.5 在随机回环端口提供 HTTP。进入 Settings → Module 后分别操作站点项、部分选中的站点组及 Nginx。在另一进程持有该数据根的偏好文件锁时重试，确认磁盘未改、界面给出错误；释放后点击可保存。

运行 `python3 tests/ui/verify-module-visibility.py --screenshots-dir /tmp/flyenv-visibility-real` 返回 0。外部 HTTP 客户端检查隐藏前、隐藏期间、重新显示后、再次隐藏后均为同一 master PID 74852 和相同 200 响应。点击侧栏退出、确认后，独立检查 pid 文件删除、原 PID 已结束且端口拒绝连接。再用同根正常启动，Nginx 开关关闭，侧栏不显示 Nginx。宽图为 1519×934 点英文浅色，窄图为 860×640 点中文深色，均为 Retina 2× AppKit 进程内截图。[宽窗](settings-modules-wide.png) · [窄窗](settings-modules-narrow.png)

早期验证错误包括对尚未声明归属的目录预放测试配置，原生 owner 正确拒绝；用布尔比较检验 NSH 实际返回的字符串 checked 状态；未滚到屏幕内的设置卡；正常退出使连接先断开。最终脚本在 owner 初始化后才写临时端口，按控件可见范围和实际类型操作，并以应用外进程检查退出。启动组关闭真实成员、用户的插件、Windows/Linux 共用窗口与进程仍各自待验。
