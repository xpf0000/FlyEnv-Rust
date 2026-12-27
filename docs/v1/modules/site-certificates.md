# 站点证书签发与系统信任

固定原版 `c39c72d` 的 Site 表单有 HTTPS、自动 SSL 和指定证书三种相关操作。启用自动 SSL 后，原版在选择变化、域名或别名变化、证书或私钥缺失时重新签发。启用 HTTPS 但保留手工证书时，表单会要求两份文件。原版经 `Host.ts::updateAutoSSL` 在保存前调用 `SSL.ts`，返回的路径随后交给 Apache、Nginx、Caddy 和 FrankenPHP 的站点渲染。Caddy 实际配置还支持独立引擎的 internal 模式。

| 边界 | 原版与产品验收 |
| --- | --- |
| 私有签发 | 原版串行生成 `FlyEnv-Root-CA` 和每个稳定站点 ID 的叶证书。修复 #700 保留失败后队列及明确工作目录，防止首创 CA 与共享序列文件竞争。新版应验证首次生成、同名重用、多个新站并行、别名换代失败保留旧目录与有效证书、倒序完成和结束后恢复。证书 SAN 包含所有受验证名字与回环地址。 |
| 既有记录 | 保留旧 `autoSSL` 标志与 `ssl.cert`、`ssl.key`。从一份显式选择的旧数据副本验证公共证书与匹配的私钥。路径损坏或部分生成返回可重试状态，正常打开 Site 不重签、不读取用户另一应用的数据目录。 |
| 信任与授权 | 原版 Unix Helper 的 `sslFindCertificate` / `sslAddTrustedCert` 接收固定根和文件名。系统工具使用校验后的公开快照。Windows 取消后保留生成的私有材料，下次重新查实际信任。macOS 按用户决定由正式表单保存自动申请信任，仅保留系统要求的授权。普通私有签发可独立完成。 |
| 原生交互 | 编辑抽屉中的自动 SSL 与手工文件选择按原版状态对照。签发与系统信任各自有状态，取消授权后私有证书仍可查。公开证书的查看位置与系统文件选择器逐项验证。 |

`96a8f0bf` 与 `02efa6f5` 的历史修补强化 macOS Helper 的固定资源与 Unix 公共证书快照边界。已用 Go 1.26.11 实跑固定原版的 `TestUnixCARejectsArbitraryPathsAndNames` 和 `TestUnixCARejectsInvalidPublicFileBeforeImport`，2/2 通过。两项均使用测试目录检查参数和公开证书格式。没有变更系统信任库或读取旧 CA 私钥。

Caddy 与 FrankenPHP 的私有高端口 HTTPS 及 Nginx、Apache 共用的自动证书均已在原生窗口实测。[Caddy HTTPS](../evidence/macos/caddy-sites-tls.md) · [Nginx 与 Apache 证书](../evidence/macos/site-auto-ssl.md)。本轮只验证 macOS 当前数据根，不迁入旧 CA 私钥，未实测 Windows 和 Linux。

## macOS 自动 SSL

站点新增、编辑、快编和 park 的正式保存请求可携带 `trustCertificate`。启用自动 SSL 并成功登记后，Rust 根据这次提交的站点 ID 和修订号定位受管叶，重新查验真实证书链、域名与钥匙配对。手工证书或外部父站不能指定受信根。旧客户端、批量导入、启动和非交互调用不会发送该标记。既有 macOS Web 叶缺少原版的签发者标识时，下次保存换发，后续普通保存保持证书不变。

系统已信任时直接完成。否则核实绑定和已配置的用户及管理员策略，用同名 v51 Helper 的 `host.trustSiteAuthority` 传入单一 SHA-256。Helper 从绑定根的 `hosts/certificates/authority` 自行读取并验证固定公开根。仅在系统已导入同一证书、Helper 明确遇到无交互错误且无已有信任规则时，图形会话才请求系统补完信任。拒绝或结果未明不会自动重放。信任出错由 `certificateError` 单独反馈，已提交的站点仍生效。用户下次主动保存会重新查询实际结果。

实测保留用户授权的根 `2360C698…E5AE7CCC`。系统信任涵盖它签发的证书。先前两张同名根保留。三个站点均通过严格证书链和 macOS 主机名验证。主站用 Chrome 空配置直接打开。[实测、截图与限制](../evidence/macos/hosts-ssl-dns/README.md) · [授权边界](../approvals/module.hosts-ssl-dns-macos-ca-trust-install.json)

## macOS 信任查询

站点编辑器的问号悬停显示原版说明、复制命令和显示文件。点击或键盘激活可复制公开路径和「检查 macOS 信任」。Rust 在站点登记锁内读取应用固定位置的公开根证书，验证单一 X.509 CA 和固定名称，再用这份 DER 快照调用 `/usr/bin/security verify-cert -L -l -p ssl`。验证使用本地证书链，最多等待八秒。未生成、实际受信、未受信及验证失败分别反馈。另查系统钥匙串中是否有完全相同的 DER。两项结果独立展示。Linux 和 Windows 返回不支持此查询。复制命令不会执行命令，查看说明与诊断不会安装证书。

早期 macOS arm64 的正式路由回归以 Nginx 1.27.5 验证签发、HTTPS、缺少 CA、临时 CA 未受信、链接替换时拒绝且保留外部字节。[早期普通窗口](../evidence/macos/site-auto-ssl.md) · [本轮普通窗口的受信结果](../evidence/macos/hosts-ssl-dns/actual-trust-diagnostic.png)
