# Consul

macOS 以固定原版 c39c72d 的[服务 C1–8](../reviews/consul-pre.md)和[版本库 CS1–8](../reviews/consul-sources-pre.md)为准。

## 已安装服务

- 通过普通侧栏、服务表、启动组进入同一模块实例。安装发现使用应用共享环境、目录批次和成功结果缓存。识别真实 consul version，按程序路径保留同版本的不同实例。原版 292a6cb0 要求按本次启动目标决定数据目录。
- 主版本共享 JSON、默认模板与默认数据目录。日志是单一 consul.log。保存需匹配文件修订和实例，重启结果与保存结果分别处理。运行时才显示 Web、目录和编辑入口。按 34b874db 点击时重读配置，回环 HTTP 端口无效则使用 8500。只有原生选择器能提交目录。按程序保存偏好，当前实例不迁移文件。
- 沿用 OwnedService 监管。启动前核实程序、配置和数据归属。通过真实 PID、服务端和客户端监听与 leader 验证启动。切换失败尝试恢复旧计划。遵循 1e1782a4 的 60 秒停止上限，SIGINT 后等待同一实例退出，超时保留登记。停止单行需核实目标身份。程序被替换后，只能单独停止仍有登记的旧实例。
- 当前覆盖本机单服务器、回环、私有目录。原版物理网卡绑定和其它集群设置、已有数据库导入、系统链接、MCP、托盘逐项联动和 Intel Mac 尚未验收。[后端](../evidence/macos/consul-backend.md) · [普通窗口](../evidence/macos/consul-window.md)

## 版本管理

按 Static、Homebrew、MacPorts 显示。Static 仅解压官方 macOS 预编译归档，校验摘要、程序和安装身份。Homebrew 使用 hashicorp/tap 与单一 consul 公式。MacPorts 按原版名称、描述及 /opt/local/bin 中的实际版本判定。版本缓存和删除保护复用已验证的公共能力。安装、卸载和必要构建交给对应管理器。禁止自动更改系统 tap、链接或停用无关软件。
