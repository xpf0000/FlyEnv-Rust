# 站点与 Nginx

- Site 普通站点编辑和移除以私有清单中的 ID、修订和注册目录为依据。一个目录可由多个站点共享。
- Nginx 普通端口、TLS、指定 PHP-FPM 和跨页生命周期以真实协议验证。受管生成产物不能覆盖其他站点或同目录中的其他文件。
- 用户证书、系统 DNS 和证书信任、其他服务器和站点项目类型分别有自己的权限及验收。原版两种模板及历史修正见[前审](../reviews/host-sites-pre.md)。

## 系统 hosts 预览

站点页的「打开 Hosts」读取系统文件的当前快照。「站点条目」展示本产品根据完整站点登记生成的 IPv4、IPv6 行；「预览变更」展示整份文件中托管块的预期变化。刷新会重新读取文件和站点登记。系统文件保持只读。macOS 已用正常窗口验证，Linux 固定路径待实机，Windows 的系统目录与 broker 单列 W6。[原版 Helper 与 Host 前审](../reviews/helper-hosts-pre.md) · [macOS 验证](../evidence/macos/system-hosts-preview.md)
