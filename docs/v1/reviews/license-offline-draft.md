# 对照离线许可证首段草稿

独立原版前审 bfe2d3d 后，复核 2026-12-11 的 /tmp/flyenv-license-v1 工作区。以 Homebrew Node 22.23.3 运行 tests/parity/verify-original-license.mjs，实际原版共享验证函数通过仅测试用的临时密钥与身份，覆盖同机、错机、无效、无凭据、身份不可得。本机默认 Node 22.14 的 node:module 缺 registerHooks；升级后的 22.23.3 已可直接运行。[前审](license-offline-independent-pre.md)

草稿的 Rust 验证器使用固定发行公钥、PKCS#1 v1.5 无摘要前缀和机器摘要字节；读桥只回状态，测试专用密钥及身份无生产请求入口。新增组与当前范围的第二个 Cron 任务在持久化前读取共同的资格提供者，已有行的生命周期独立。已看到设置、组与 Cron 正常 UI 接入的后续工作；此阶段未执行许可证写入、机器身份命令或账号服务。

需在作者修订后复验以下两点。

1. 启用后的托管目录持有旧 instance.lock，后续 record_path 仅核对规范路径字符串。因此目录被同路径普通目录替换时，旧 lease 与读写对象不同。读取也需要将打开的普通文件身份与已核对的条目相连。无许可证数据即可验证文件夹换位及恢复，不应写入替换目录。
2. 原版先公钥校验收到的数据，再取当前机器身份。草稿先取身份，显然损坏的输入可能变成 identityUnavailable，并让本来能直接拒绝的请求访问设备信息。可用受计数的合成身份源验证垃圾串与错误长度在身份不可用时仍得到 invalid，且不调用身份提供者。

现阶段数据只在 license/offline.json，Electron user.json 的显式导入、Windows 首选注册表失败后的 PowerShell 注册表/BIOS 回退、Linux/Windows 真机、在线状态及 GitHub 与其它消费者均保留独立范围。
