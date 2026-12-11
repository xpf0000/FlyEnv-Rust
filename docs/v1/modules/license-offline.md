# 离线许可证和新增限制

设置的许可证页允许用户输入已有代码。应用核查原版发布公钥、PKCS#1 v1.5 类型 1 填充和机器身份，随后将有效代码写入独立私有数据根。状态读取只返回 active、inactive、invalid 或 identityUnavailable。解析失败不读取机器身份。持久化记录按私有目录和实例锁校验，读取及提交使用该目录的持有描述符。状态接口不返回供应的代码、原始设备标识和摘要。

Cron 和启动组在新建超出免费范围的项目时查询该权限。已存在的作业和组仍可读取、编辑和删除，缺码与错码保持原有新增限制，经过验签的本机代码可解除对应限制。账号绑定、在线状态与撤销、其他消费者和 Windows 私有存储仍待交付。

[原版独立调查](../reviews/license-offline-independent-pre.md) · [macOS 私有夹具](../evidence/macos/license-offline.md)

## 从旧版设置导入

在设置的许可证页选择“从 user.json 导入…”，再通过系统选择器选中旧版的 user.json 或其同名副本。macOS 和 Linux 的文件读取仅接受用户选中的普通文件，上限 5 MiB。应用只提取 setup.license，按现有发行公钥和本机身份重新验证，成功后保存至新版私有数据根。取消、缺码、文件损坏、验证失败或保存失败都保留原有许可与旧文件。文件路径、旧设置内容和激活码不会返回界面。[验收记录](../evidence/macos/license-legacy-import.md)
