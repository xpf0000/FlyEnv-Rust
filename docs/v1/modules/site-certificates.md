# 站点证书签发与系统信任

固定原版 `c39c72d` 的 Site 表单有 HTTPS、自动 SSL 和指定证书三种相关操作。启用自动 SSL 后，原版在选择变化、域名或别名变化、证书或私钥缺失时重新签发。启用 HTTPS 但保留手工证书时，表单会要求两份文件。原版经 `Host.ts::updateAutoSSL` 在保存前调用 `SSL.ts`，返回的路径随后交给 Apache、Nginx、Caddy 和 FrankenPHP 的站点渲染。Caddy 实际配置还支持独立引擎的 internal 模式。

| 边界 | 原版与产品验收 |
| --- | --- |
| 私有签发 | 原版串行生成 `FlyEnv-Root-CA` 和每个稳定站点 ID 的叶证书。修复 #700 保留失败后队列及明确工作目录，防止首创 CA 与共享序列文件竞争。新版应验证首次生成、同名重用、多个新站并行、别名换代失败保留旧目录与有效证书、倒序完成和结束后恢复。证书 SAN 包含所有受验证名字与回环地址。 |
| 既有记录 | 保留旧 `autoSSL` 标志与 `ssl.cert`、`ssl.key`。从一份显式选择的旧数据副本验证公共证书与匹配的私钥。路径损坏或部分生成返回可重试状态，正常打开 Site 不重签、不读取用户另一应用的数据目录。 |
| 信任与授权 | 原版 Unix Helper 的 `sslFindCertificate` / `sslAddTrustedCert` 接收固定根和文件名。系统工具使用校验后的公开快照。Windows 取消后保留生成的私有材料，下次重新查实际信任。承继固定路径、权限拒绝、取消和重试，以实际指纹区分同名根，让用户明确确认系统信任写入。普通签发不需要系统信任写入。 |
| 原生交互 | 编辑抽屉中的自动 SSL 与手工文件选择按原版状态对照。签发与系统信任各自有状态，取消授权后私有证书仍可查。公开证书的查看位置与系统文件选择器逐项验证。 |

`96a8f0bf` 与 `02efa6f5` 的历史修补强化 macOS Helper 的固定资源与 Unix 公共证书快照边界。已用 Go 1.26.11 实跑固定原版的 `TestUnixCARejectsArbitraryPathsAndNames` 和 `TestUnixCARejectsInvalidPublicFileBeforeImport`，2/2 通过。两项均使用测试目录检查参数和公开证书格式。没有变更系统信任库或读取旧 CA 私钥。

Caddy 与 FrankenPHP 的私有高端口 HTTPS 及 Nginx、Apache 共用的自动证书均已在原生窗口实测。旧 CA 的显式迁移、系统信任授权、其他平台及自动证书的独立视觉后审继续验收。[Caddy HTTPS](../evidence/macos/caddy-sites-tls.md) · [Nginx 与 Apache 证书](../evidence/macos/site-auto-ssl.md)

## macOS 信任查询

站点编辑器提供「检查 macOS 信任」。Rust 在站点登记锁内读取应用固定位置的公开根证书，验证单一 X.509 CA 和固定名称，再用这份 DER 快照调用 `/usr/bin/security verify-cert -L -l -p ssl`。查询使用本地证书链，最多等待八秒。未生成、实际受信、未受信及验证失败分别反馈。Linux 和 Windows 返回不支持此查询。签发、复制路径、查询和 Helper 信任写入各自独立。生产 Helper 的授权和真实信任写入仍待交付与实机验收。

macOS arm64 的正式路由回归先因缺少操作失败。实现后以真实 Nginx 1.27.5 完成签发和 HTTPS，对测试根确认缺少 CA、真实 macOS 判定临时 CA 未受信、替换为链接时拒绝且保留外部字节，1/1 通过。TypeScript、Hosts Clippy 与 wire 39 类型、74 操作通过。正常窗口已验证未签发与未受信状态。实际受信结果和授权写入待验。[普通窗口](../evidence/macos/site-auto-ssl.md)
