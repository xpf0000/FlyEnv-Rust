# 站点、Nginx 与 Apache

- Site 普通站点编辑和移除以私有清单中的 ID、修订和注册目录为依据。一个目录可由多个站点共享。
- Nginx 普通端口、TLS、指定 PHP-FPM 和跨页生命周期以真实协议验证。受管生成产物不能覆盖其他站点或同目录中的其他文件。
- 用户证书、系统 DNS 和证书信任、其他服务器和站点项目类型分别有自己的权限及验收。原版两种模板及历史修正见[前审](../reviews/host-sites-pre.md)。

## 保存后何时重启

新建、编辑、快编、批量生成子站或删除登记后，站点页会重启已在运行且空闲的受管 Web 服务。只改备注或未给该站配置相应引擎的端口也适用。普通编辑和删除保持已停止的服务停机，首站沿用已有的启动规则。保存成功直接显示列表，应用失败时保留错误和重试入口。修复失败登记时，如果恢复了同一运行实例正在使用的配置，会保留该进程。[实测和恢复条件](../evidence/macos/hosts-restart/README.md)

## 原版 Nginx 主配置

在 macOS 上保存站点时，首次需要加载站点配置的 Nginx 会为已识别的原版出厂主文件补入 `include flyenv-sites.conf;`，并保留 `vhost/nginx/*.conf`。若此前只登记成功，使用新版本启动或检查 Nginx 也会载入这些站点。正常情况无需手工编辑或重新建站。外部配置、主动移除引用和写入冲突仍受保护。原版文件和启动变体的识别范围见[主配置验收](../evidence/macos/hosts-nginx-include/README.md)。

按[用户决定](../approvals/module.hosts-nginx-ports.json)，默认 HTTP 80 和启用 TLS 后的 HTTPS 443 使用原版 IPv4 通配监听，局域网设备可能访问。非默认端口沿用原有回环设置，手写指令保留。系统 hosts 或分域 DNS 的开关不限制端口监听范围。

## Apache 虚拟主机

站点编辑页可单独填写 Apache HTTP 与 HTTPS 高端口。Apache 和 Nginx 共用站点登记，分别生成自己的服务配置。不同主域、别名以及 PHP-FPM 安装可指向同一个目录。删除登记只撤下该站点。Apache 为每次运行保留独立的证书快照，并按站点 ID 写入访问及错误日志。在同一路径替换证书后，重新保存该站点即可加载新证书。[原版前审](../reviews/apache-host-sites-pre.md) · [macOS 实测](../evidence/macos/apache-host-sites.md)

## 系统 hosts 预览

站点页的「打开 Hosts」读取系统文件的当前快照。「站点条目」展示本产品根据完整站点登记生成的 IPv4、IPv6 行；「预览变更」展示整份文件中托管块的预期变化。刷新会重新读取文件和站点登记。系统文件保持只读。macOS 已用正常窗口验证，Linux 固定路径待实机，Windows 的系统目录与 broker 单列 W6。[原版 Helper 与 Host 前审](../reviews/helper-hosts-pre.md) · [macOS 验证](../evidence/macos/system-hosts-preview.md)
