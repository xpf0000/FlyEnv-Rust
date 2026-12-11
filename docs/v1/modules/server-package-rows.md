# Nginx、Redis 的系统包行

Nginx 与 Redis 的版本页接入公共 CatalogOperations。两个模块各自持有来源选择、安装列表和终端任务。成功安装或卸载、命令非零退出后，都独立刷新对应来源及模块安装列表。任务可在终端隐藏后继续；有活动任务或已接受的终端会话时，模块保留其所有者。

Nginx 的 Homebrew 目录使用固定的 nginx 公式。静态下载和原有 Homebrew 检查、安装、卸载及 shell 入口继续使用原有 provider。Redis 按基本公式及点分版本族读取；带 tap 的完整名称用于确认和执行。两模块都按自己的描述条件筛选 MacPorts 服务包，已安装但未激活的端口仍显示卸载操作。点击归属于来源、当前可用版本、已确认的管理器路径以及模块会话。

[原版入口与前审](../reviews/package-row-actions-pre.md) · [平台验证](../evidence/macos/server-package-rows.md)
