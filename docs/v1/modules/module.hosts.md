# 站点 · module.hosts · macOS V1

2026-12-28 增量见[启动写入、系统 Hosts 与 FlyEnv DNS](hosts-startup-editor-dns.md)。以下签收状态和系统服务实测均保留各自原有的版本和环境范围。

## NOW · VERIFIED

[自动 SSL、系统信任和 DNS 面板验收](../evidence/macos/hosts-ssl-dns/README.md)从 `04ccca78` 继续，原版 `c39c72df`，代码及驱动 `c3ed971c`。macOS arm64 正式窗口保存自动 SSL 时，经同名 Helper 处理固定公开根，系统要求时才显示授权。缺少签发者标识的旧 Web 叶在保存时换发。问号悬停显示原版说明，点击可检查系统信任。DNS 抽屉分组展示监听、开关和规则。[英文对照](../evidence/macos/hosts-ssl-dns/native-help-en.png) · [中文对照](../evidence/macos/hosts-ssl-dns/native-help-zh.png) · [DNS 实机](../evidence/macos/hosts-ssl-dns/actual-trust-dns.png)

按授权保留同名 v51 和默认目录的根 `2360C698…E5AE7CCC`。系统信任该根签发的证书。另两张同名根、系统 hosts、原有分域设置均保留。三站均通过 macOS TLS 校验，Chrome 新配置访问截图中的站点成功。第三站无首页返回 403，临时文件返回 200 后已清理。该站重存时按原逻辑补记 PHP 8.7.0。再次保存不再申请授权，已启动的 Nginx 自动重启。

另外在隔离窗口放入一张未受信的同名临时根，确认诊断为同名异证。点击“显示文件”，Finder 的辅助功能没有稳定提供目录 URL，改查本次临时目录唯一的见证文件与选中项。确认选中的是 `FlyEnv-Root-CA.crt`，与干扰文件区分。已关闭测试窗口并清理临时目录。对比操作前后，站点登记和公开证书内容未变。没有导入临时根。首次自动化在浮层显示过程中立即跨区移动，未定位到按钮。分别在英文浅色和中文深色窗口等待浮层显示后移入“显示文件”和“复制命令”，两个按钮均可操作。未生成根证书时均显示本地化错误，未改变登记。

[独立前审](../reviews/module.hosts-ssl-dns-pre.md) · [独立后审](../reviews/module.hosts-ssl-dns-post.md) · [站点契约与证据](../acceptance/module.hosts.json)。CLOSED 6，DELTA 3，NEW 1。10 项行为，20 条双向与 21 条专项共 41 条断言。L1 复核当前目标，L2 覆盖 Helper、协议、平台、真实 Web 服务、MCP 与 MkCert。全仓默认迁移检查仍受原有 Apache 后审摘要失效影响，扩展检查全 wire 测试时另有原有 AI CLI Clippy 报错。Windows、Linux 与 L3 发行构建不在本次验收范围。本站关闭后停止。

## 前次站点变更重启与停服提示验收

[增删改后的重启与提示验收](../evidence/macos/hosts-restart/README.md)从 `ee88b365` 继续，代码与驱动 `322b634c`。正常保存或删除后直接显示站点列表。运行中的 Nginx、Apache、Caddy、FrankenPHP 和 Tomcat 自动重启，保留首站启动例外与真实失败重试。手工 vhost 成功时保留普通保存反馈。macOS arm64 验证了真实请求、PID、运行代际、撤销失败登记和手动更换实例。FrankenPHP 1.12.2 仍有[间歇退出 139](frankenphp-service.md)，已记录实测次数和恢复结果。Windows 和 Linux 未复测。

[前审](../reviews/module.hosts-restart-pre.md) · [后审](../reviews/module.hosts-restart-post.md)。CLOSED 5，DELTA 4，NEW 0。9 项均复核共享文件，4 项引擎行为更新双向证据，更新首次建站和运行实例联动两项专项。站点目标共 39 条断言。全仓检查仍在原有 Apache 目标的独立后审记录处停止。

## 前次 Nginx 接入验收

[原版 Nginx 主配置自动接入与默认端口实测](../evidence/macos/hosts-nginx-include/README.md)。从 `42860e25` 继续，`5c33d71c` 补齐原版两代工厂配置及启动后版本，`1f38d305` 保持默认 HTTP 80 与启用 TLS 的 HTTPS 443 按原版监听所有 IPv4 接口。**局域网设备可能访问，已登记站点下次应用时同样生效。** 其他默认端口仍走回环。两种旧配置恢复、运行中增删改、同端口旧站、占用重试、三站 PHP 和六个请求均已核对。未改动个人主配置或系统权限。macOS 以外及局域网其他设备未实测。

[主配置前审](../reviews/module.hosts-nginx-include-pre.md) · [默认端口前审](../reviews/module.hosts-nginx-ports-pre.md) · [独立后审](../reviews/module.hosts-nginx-include-post.md)。CLOSED 7，DELTA 2，NEW 0。增量覆盖 Nginx 站点和共享渲染的自动证书，更新双向 4 条和首次建站专项 1 条。9 个行为与 39 条断言通过。默认全仓迁移检查仍有范围外的既有审查差异，见实测记录。

## 前次站点 vhost 验收

[站点完整 vhost](module.hosts-vhost.md)。从 `98beb1cd` 继续，生产代码 `39f92ae6`，请求计数与原版缺段反例冻结在 `9eee6cd8`。CLOSED 5，DELTA 4，NEW 0。四种引擎均按 ID 编辑完整配置。Caddy 和 FrankenPHP 按 HTTP、HTTPS 各自维护反代，支持修复原版普通编辑遗漏的一段。用户明确允许手写配置，不再用旧指令白名单拦截。系统权限、导入隔离和文件归属仍按现有规则处理。

[增量前审](../reviews/module.hosts-vhost-pre.md) · [独立后审](../reviews/module.hosts-vhost-post.md) · [同状态截图、复现与限制](../evidence/macos/hosts-vhost/README.md) · [本次更新 8 条双向、5 条专项证据](../evidence/macos/hosts-vhost/checks.md)。站点库 84 项通过。仍为 9 个行为、39 条断言，保留其余有效证据。FrankenPHP 1.12.2 间歇退出以及全仓检查差异见 V09。未验 Windows、Linux 与发行包。下文保留首次迁移及主界面验收时的统计。

## 初次迁移与主界面验收

2026-12-27，macOS 15.0.1 arm64，NSH 0.8.1、Rust 1.100.1、Go 1.24.5。唯一目标为站点及其直接调用链。原版固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 从 `793c0b0c920765683e463c1531a9408cc0525482` 开始。主界面与系统接入从 815f8b58 继续。最终产品代码 d09f23ff，原生面板驱动及实测 6171eba9，验收工具 5f8537cb，关闭提交可用 `git log -1 -- docs/v1/modules/module.hosts.md` 定位。未提交起点已有的加载态、桥接和其他用户改动。审查摘要以验收时的实际工作区为准。

| 范围 | 验收结果 |
| --- | --- |
| FULL | CLOSED 0，DELTA 8，NEW 1。9 个行为均 VERIFIED，macOS 均 OS_VERIFIED。未通过、未执行或阻塞的目标断言为 0。 |
| 双向核对 | [正向 9、反向 9](../evidence/macos/hosts-main/behaviors.md)和[专项检查 21](../evidence/macos/hosts-main/checks.md)合计 39 条通过。13 组适用，另 13 组经独立复核排除。[验收清单](../acceptance/module.hosts.json)和[公共探针](../evidence/macos/module.hosts-probes.json)分别保留。 |
| DELTA | [Nginx、Apache 与系统 hosts 预览](../migration/host-sites.json)、[Caddy 家族 HTTP 和 HTTPS](../migration/caddy-sites.json)、[站点证书与信任查询](../migration/site-certificates.json)、[Unix hosts 写入](../migration/unix-hosts-writer.json)。保留已有真实流程、私有数据与兼容保护的有效证据，受影响项由下面的窗口和系统结果补验。 |
| NEW | [分域 DNS](../migration/module.hosts.json)依照[用户决定](../approvals/module.hosts-dns.json)与系统 hosts 并存，同一个 Go Helper 管理解析和刷新。 |

## 产品入口和本机结果

- [主界面与原版对照](../evidence/macos/hosts-main/README.md)、[添加编辑](../evidence/macos/hosts-editor/README.md)、[后续修正和实测](../evidence/macos/hosts-main/workflows.md)。从 Vue 原版核对项目分组、表格与树、搜索、行菜单、快改、空表和错误恢复，抽屉宽 500 pt。普通、旧格式、混合登记的“更多”均为原版六项。编辑保存应用 Web 配置，失败才显示重试。保留用户要求的 DNS 入口和已有刷新。原生字体、交互焦点、菜单底色、阴影和箭头有平台差异。旧登记缺 FrankenPHP HTTPS 端口时沿用原有 Caddy 值，未将停用的 0 激活为 443。
- [真实原生面板](../evidence/macos/hosts-main/panels.md)验证目录和证书、两种项目、备份和附件、重名回滚、遮罩与 Finder。两组下载的 300 像素 PNG 解码均与完整地址一致。打开、保存分别取消两次，检查成功后的目录和原件。
- [系统实测 NET10–18](../evidence/macos/hosts-main/network.md)覆盖安装、设置、改主名及别名、冲突、一次确认、手改、停用、退出、重开和恢复。先在临时根完成 v50 升级与回滚，后按用户授权保留同名 v51，绑定本机新版默认目录。服务 `com.flyenv.helper`、套接字 `/private/var/run/flyenv-helper/helper.sock` 和 `#X-HOSTS-BEGIN#`、`#X-HOSTS-END#` 不变。旧客户端仍需匹配 v51 鉴权与绑定。
- 在默认目录实测关闭系统写入后，系统查询、UDP A 与 TCP AAAA 仍能解析登记。关闭 DNS 后恢复既有 test 文件的 inode、内容与权限并释放监听。交付时本机 hosts、DNS、IPv6 均开启。仅本机这条规则经管理员单独备份授权，其他现有规则仍受冲突检查。新绑定根默认 hosts 和 IPv6 开启、分域关闭。未绑定根不自动提权。
- [本仓库 Go Helper](../../../helper-go/README.md)持有回环 1053、系统文件与缓存刷新。主域和别名按登记更新，.test 共用后缀，其余名称单独配置。HostModule 串行提交，公共安装和认证位于 crates/platform。关闭时排空请求并恢复托管资源，服务保留。与独立的局域网 DNS 模块分开。

## 验证及范围

[冻结前审](../reviews/module.hosts-pre.md) · [增量前审](../reviews/module.hosts-main-pre.md) · [早期后审](../reviews/module.hosts-post.md) · [独立终审](../reviews/module.hosts-main-post.md) · [实施记录](module.hosts-main.md)

- L1 站点库 72 项通过，含真实 Nginx 语法和 Vision。原生窗口覆盖中英文、两种主题、宽窄窗、未保存内容、并发修改、日志轮转及重写文件监听。36 个站点模板与 PHP 项目预设独立。重测动因、复现命令及最小范围见 MAIN01–30、PANEL01–08。
- L2 真实请求覆盖 Nginx、Apache、Caddy、FrankenPHP、PHP-FPM 及 Tomcat。修正首站启动、证书恢复、共享端口撤销、冷启动配置、项目切换和网络局部失败。验证 Cron 数字和字符串站点 ID、MCP 与 phpMyAdmin 建站的同步结果。见 WEB01–18、DATA01–05 和 NET01–18。原版夹具、模拟失败和真实系统结果分别记录。[早期 Helper 验证](../evidence/macos/hosts-v51/README.md)仅作历史参考。
- `python3 scripts/check-wire.py --write --self-test` 匹配 82 个 DTO 或枚举、634 个方法。`python3 scripts/check-architecture.py --runtime --self-test`、TypeScript、NSH 构建、相关 Rust 库 Clippy、Go race 与 vet 均通过。ohmyrust 检查 997 个文件，0 错误、226 警告。保留 Go 链接器和 NSH 字体警告。扩展到所有测试目标的 Clippy 在既有 wire/ai_cli.rs:255 报错。
- 目标门禁纳入两个读取者共享的重写数据，以及 elevation.rs 嵌入的安装脚本、启动脚本和 plist。仅指定站点行为在同时列出对应消费者时可登记，拒绝其他脚本、无关数据或单独资源。先复现安装脚本不能纳入摘要，再验证正反例。
- `python3 scripts/check-migration.py --target module.hosts --self-test` 通过，含 53 项门禁自测。默认 `python3 scripts/check-migration.py` 在 module.apache 的 apache.foreground-service 旧后审摘要失效处停止。按共享文件筛查涉及其他 12 个目标的 51 条历史记录，详见独立终审 L2。未替它们重新签署或作全仓通过声明。
- macOS 调试签名仅按本机授权实测。Windows、Linux、其他架构、正式签名、公证和 L3 发行验收不在本目标内。系统写入的再次实测需有相应授权。无活动工作包，完成后停止。

```sh
python3 scripts/check-migration.py --plan module.hosts --include config --include logs --include tasks --include messages --include batch --include dependency
python3 scripts/check-migration.py --target module.hosts --self-test
```
