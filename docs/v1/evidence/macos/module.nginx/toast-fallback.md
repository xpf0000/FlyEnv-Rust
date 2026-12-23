# 共享日志组件默认分支回归

仅核对 Nginx 在 a478082fa23af000bc1dcc1d8462e929a1dad203 增加可选回调后的兼容性。相对 d10b40da，PostgreSQL 模块和 VersionDocuments 未修改，未提供 onCleared，清空完成仍由共享组件触发原来的 logCleared。一份临时 PostgreSQL 17 配置用于测试，无服务启动、无真实数据库操作。原有完整工作流记录仍保留。

macOS arm64 执行 `python3 -B tests/ui/verify-log-default.py /opt/homebrew/opt/postgresql@17/bin/pg_ctl` 退出 0。App.tsx 正式页选中该版本，核对临时 pg.log 中的独立标记、取消、确认及磁盘内容。

PARITY module.postgresql postgresql.service-profiles S03 a478082fa23af000bc1dcc1d8462e929a1dad203 确认后所选 pg.log 变为空文件，显示 Log cleared，只有一个关闭按钮。

PARITY module.postgresql postgresql.service-profiles S01 a478082fa23af000bc1dcc1d8462e929a1dad203 取消后原字节保留且无提示，确认后未显示 Nginx 专用的 Success 反馈。
