# Nginx 静态表直接消费复核

[历史 visual 评审](../../../reviews/version-static-post.md)与[既有逐行验证](../static-table.md)沿用。保留原始日志。当前版本表入口仅更改 MacPorts 安装标记，静态表列、按版本和 URL 分行、复制、排序与安装判定均未改。本轮缓存与取消改变，补验见[主记录](../module.nginx.md)，当前提交沿用已通过的 verify-static-release.py，之后的分组、MCP 和日志测试没有改变发行链。

PARITY module.nginx version.static-table version.static-table.forward fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010 生产窗口按行复制 1.28.0 的发行 URL，取消后重试，1.28.0 和 1.27.4 都安装成功。

PARITY module.nginx version.static-table version.static-table.reverse fb80b9bae2a52a4eb6cf94995d8c0c1f390a3010 卸载确认只清理选中版本，两份缓存各自保留原 inode 和内容，重装复用。
