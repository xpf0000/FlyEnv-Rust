# Nginx 启动与重启日志权限

macOS arm64。生产开发宿主 App.tsx，1200×800。使用隔离根及普通账户。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 def1b833c7ae00cd2cd6a108125ec22c2a5e0468。[用户决定](../../../approvals/module.nginx-log.json)取消日志预扫和备份。未运行 sudo 或使用 root 样本。

- python3 -B tests/ui/verify-nginx-permission.py OUTPUT.png 三段退出 0。[错误提示](permission.png)来自行启动，读取同一消息的真实文本。普通账户 access.log 0400，失败后原 inode 和正文不变，无 .previous-。初测错误地要求 PID 文件不存在，nginx -t 可创建空文件，改验不存在或空字节。改回 0600 后启动、停止并清理 PID。
- cargo test --locked -p flyenv-application --test workflow startup_prepares -- --ignored 退出 0。增加运行中重启失败反例，状态仍为 running 且 PID 不变。未引用的 custom.log 0400 与只写文件保留原文。未在日志目录执行预扫，启动仅检查关键路径，实际错误经 service_error、Store.fail、Notification 展示。
- cargo test --locked -p flyenv-application --test workflow startup_protects -- --ignored 退出 0。以测试进程的活 PID 拒绝接管，返回 inUse。外链先由 checked_file 拒绝，首次误预期 ownership，改为精确断言 outsideRoot，外部文件和 PID 未改变。

PARITY module.nginx nginx.goal.log-prepare nginx.goal.log-prepare.forward 0ae767d1cdd27b4bdd3a8fdcfddab2b9a184b6e2 AppKit 提示同时含 access.log 和 Permission denied，重启失败原 PID 仍运行。

PARITY module.nginx nginx.goal.log-prepare nginx.goal.log-prepare.reverse 0ae767d1cdd27b4bdd3a8fdcfddab2b9a184b6e2 只读日志 inode 和正文均未改变，无备份，未引用只读文件未阻止重试启动。
