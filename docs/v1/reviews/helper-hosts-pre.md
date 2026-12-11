# Helper 与系统 hosts 前置审查

原版基线为 FlyEnv c39c72d，原生基线为 6d86df9。以下覆盖 Host 和 Helper 的交集。W6 的签名安装、授权及低端口服务仍需独立验收。

| 原版入口与动作 | 验收边界 |
| --- | --- |
| Setup/FlyEnvHelper 与 AppHelper 的 install、repair、health、终端安装和重试 | 区分缺失、安装中、拒绝、不可达和版本不符。安装命令退出后仍要握手确认。保留平台签名与资源身份、权限确认、拒绝回执与退出清理。 |
| helper-go/contract/helper-contract.json、fork/Helper.ts、unix_dispatch.go | 按平台和固定方法授权。Unix 有读取快照、按 digest 全文替换、按结构化条目同步或清除托管块。Windows 有独立 broker 与确认流程。复用原 Go 接口，在 Rust 端封装业务方法，诊断只记录结果。 |
| Linux service.launchLowPort、getPortPids 与 killPorts | 端口枚举、用户明确确认后的归属复核、按服务授予绑定低端口能力是各自的操作。Linux launchLowPort 使用原用户凭据及 CAP_NET_BIND_SERVICE；原生已监管的普通用户子进程继续使用本身的启动/停止逻辑。macOS/Windows 需要各自的权限和真实系统回归。 |
| Host/Index.vue、Hosts.vue、UnixHosts.ts | 「打开 Hosts」直接读系统文件，读取成功后才有正文。原版抽屉可编辑、保存、定位；另一个「复制/打开」针对私有 app.hosts.txt。当前审定切片是只读当前正文、预览、刷新及错误重试。 |
| fork/module/Host/index.ts、fork/Fn.ts、shared/siteRuntime.ts | 从完整站点登记取主域名及别名；单站排序去重，站点间保留首次出现顺序。原版别名按行；原生新增站点也接受逗号、分号和空格。排除大小写无关的 localhost、其子域、127.0.0.1、::1。原版默认 IPv4 与 IPv6，每行 IP 和域名间五个空格。无关第三方映射不加入托管条目。 |
| helper-go/unix_hosts.go、unix_hosts_test.go | 系统快照含原文及 SHA-256，限 1 MiB、常规单链接。第一个完整标记块原位替换，后续完整重复块移除，残缺或嵌套返回歧义错误。保留外部空白、CRLF、无末尾换行及 BOM。无变化不修改文件。重新载入、重复开始和结束均须稳定。Windows SystemHostsBlock.ts 有独立平台规则。 |
| fork/module/Host/UnixHosts.ts、HostsSettingsController.ts | 手工保存与自动同步串行；失败保留草稿与原 digest，读取失败可重试。系统开关需要最终成功后才保存，DNS 刷新失败独立记载。应用退出与迟到写入归属需在真实授权写入段验证。 |

## 本段接入

现有 Hosts 专属路由从 Rust 的整份私有站点登记派生域名。已有 Nginx 编辑清单筛掉其它类型，直接复用其可编辑行会漏掉历史项目域。系统读取使用可信平台固定路径，普通用户按真实文件权限读取；macOS 使用 /private/etc/hosts，Linux 使用 /etc/hosts。Windows 从原版 ServerPath 的系统目录来源另行验收。UI 展示当前文件及预期结果，显式标明只读。标记歧义应保留用户查看原文的能力。已有第三方映射即使包含同一域名也原样保留。

原版 Unix 写入还验证原 inode 与 digest、保留属主/权限/扩展属性并原子发布。此段只在临时根做有版本条件的写入验收。产品不接收可写路径。实际替换与 DNS、授权降级、用户取消、签名包升级/卸载以及非本机平台单列 W6。普通私有配置继续使用现有 files/ManagedDirectory，外部系统文件使用独立固定路径读取边界。

## 已执行

- 在固定原版根运行 ./node_modules/.bin/tsx scripts/helper-contract-check.ts，退出 0。原版检查 39 个方法及 TS 调用；若干动态或未直接调用的方法有告警。
- 在原版 src/helper-go 运行 Go 1.26.11 的 go test -p 2 -run '^TestManagedHosts' -count=1 -v .，macOS arm64 退出 0。覆盖重复、歧义、CRLF、第三方文本、多轮移除/追加和未终止末行。系统默认 Go 1.23.3 低于 go.mod 要求，使用本机已安装工具链。
- 历史 96a8f0bf 固化 macOS 特权边界，6d56c61a 跳过相同系统写入，3e4f3833、02efa6f5 触及 Unix hosts 快照/合并。现场未请求授权、安装 Helper 或更改系统文件。
