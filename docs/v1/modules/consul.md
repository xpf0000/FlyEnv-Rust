# Consul

2026-12-31 按[服务治理分组](../reviews/governance-pre.md)复核正式入口。[Consul 实测](../evidence/macos/service-governance/consul/checks.md) · [双向记录](../evidence/macos/service-governance/consul/parity.md)。旧验收的目录、版本快照和未验项以[本轮范围](../evidence/macos/service-governance/README.md)为准。

macOS 以固定原版 c39c72d 的[服务 C1–8](../reviews/consul-pre.md)和[版本库 CS1–8](../reviews/consul-sources-pre.md)为准。

## 已安装服务

- 通过普通侧栏、服务表、启动组进入同一模块实例。安装发现使用应用共享环境、目录批次和成功结果缓存。识别真实 consul version，按程序路径保留同版本的不同实例。原版 292a6cb0 要求按本次启动目标决定数据目录。
- 主版本共享 JSON、默认模板与默认数据目录。日志是单一 consul.log。保存需匹配文件修订和实例，重启结果与保存结果分别处理。运行时显示 Web、目录和编辑入口。只有导入的既有目录尚缺授权时，停止状态仍提供项目原有的目录授权入口。按 34b874db 点击时重读配置，回环 HTTP 端口无效则使用 8500。只有原生选择器能提交目录。按程序保存偏好，当前实例不迁移文件。
- 沿用 OwnedService 监管。启动前核实程序、配置和数据归属。通过真实 PID、服务端和客户端监听与 leader 验证启动。切换失败尝试恢复旧计划。遵循 1e1782a4 的 60 秒停止上限，SIGINT 后等待同一实例退出，超时保留登记。停止单行需核实目标身份。程序被替换后，只能单独停止仍有登记的旧实例。
- 当前覆盖本机单服务器、回环、私有目录。按版本从原版 app 树选程序，验证过独立 agent 写入后按原存储重开、受管 PATH 与别名、MCP 服务调度及托盘控制器。未扩大到物理网卡、跨库接管、多节点集群、系统全局链接或 Intel Mac。[后端](../evidence/macos/consul-backend.md) · [普通窗口](../evidence/macos/consul-window.md)

## 原版单机目录

配置与启用共用旧版路径识别。原版初始化对 `server/consul` 使用 0777，原生文件层会拒绝读取。在用户核准的 Unix 兼容范围内，仅首次遇到准确的原版布局、当前用户、原安装与模板、可解析的主配置及可信子树时，使用已核对的目录句柄把这一级从 0777 收紧至 0755。不递归改权限，不改 JSON 或模板，已有私有绑定及其他不可信目录沿用原保护。

原址重开 `consul-M-data` 要求主版本、启动记录、节点、锁和 Raft 存储相符。进程选主并通过实际监听检查后才在宿主私有目录登记。保留 Consul 对离线过久节点的拒绝，单次启动失败时等待本次进程退出并传出 `server_rejoin_age_max`。产品不删除或搬移元数据。详见[首次重开与反例](../evidence/macos/service-governance/existing.md)和[Linux 实测](../evidence/linux/service-governance-existing.md)。

## 版本管理

按 Static、Homebrew、MacPorts 显示。Static 复用 consul-V.zip，检查本机程序、版本和安装身份，保留本地摘要。桌面布局为 app/consul/V。Homebrew 首次查询时独立处理 hashicorp/tap 与 consul 公式。保留 consulBrewInitiated，用户拒绝时无 tap 写入。MacPorts 按原版名称、描述及 /opt/local/bin 中的实际版本判定。版本缓存和删除保护复用已验证的公共能力。安装、卸载和必要构建交给对应管理器。禁止自动更改系统 tap、链接或停用无关软件。

控制台按目标主版本 JSON 的 `ports.http` 计算。Unix 私有 agent 等待实际监听和选主。已覆盖 16 秒延迟中断、60 秒超时保留两处登记、恢复后再次停止和进程退出后的端口释放。
