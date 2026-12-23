# Nginx 配置工具栏

2026-12-23 macOS arm64。起点 1dd93f4c。独立前审对照 c39c72df 的 Nginx/Config.vue 和 Conf/tool.vue。按用户要求移除右侧搜索、检查与重载，保留左侧两种编辑模式、打开、保存、默认、导入、另存。Nginx 使用已有 fileCard，不再传入检查回调。未修改其他模块、后台校验与并发写入保护。

[实窗截图](config-toolbar.png)来自隔离 HOME。nsh check 和 python3 scripts/check-architecture.py 通过。python3 -Bu tests/ui/verify-nginx-default.py 验证三个按钮均不存在、默认文件动态读取、缺失时禁用、保存字节及 ⌘F 搜索。python3 -Bu tests/ui/verify-nginx-legacy.py 同时验证旧目录版本及两种日志。三个打包测试已更新控件定位并通过 Python 语法检查，未重新打包。Windows 和 Linux 未验。

PARITY module.nginx nginx.goal.restore nginx.goal.restore.forward ed55bffaba4b55acf93e7c5dfc0c89c01f242b8c 主文件为 143，载入默认副本后草稿为 147，往返日志页仍为 147，磁盘保持 143。

PARITY module.nginx nginx.goal.restore nginx.goal.restore.reverse ed55bffaba4b55acf93e7c5dfc0c89c01f242b8c 明确保存后主文件与默认副本一致，离页后外部改为 151，返回时读取到 151，未使用重载按钮。
