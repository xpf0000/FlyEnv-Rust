# Qdrant · VERIFIED · macOS V1

原版 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 a95ca47a7f3d5bf465010d134373cee2cc6ee91d。生产提交 f94a1a4a、8988492e、176da696。冻结开发宿主和复现命令见[本次证据](../evidence/macos/qdrant-delta.md)。仅 macOS arm64。无活动工作包或未通过必需断言，本目标结束。

[行为清单](../migration/qdrant.json) 2 个 DELTA 均 VERIFIED，30 组断言 PASSED。没有整项 CLOSED 或 NEW，沿用下表已关闭的 9 组断言，其余 21 组补证。无包管理器来源、集群管理或独立数据库连接工具，依据[原版前审](../reviews/qdrant-pre.md)。Windows、Linux、Intel 和发行签名不在目标内。

| 归属 | 有效证据与覆盖 |
| --- | --- |
| qdrant.server-lifecycle | Q2.scan、Q4.repair、Q6.switch 复用[服务](../evidence/macos/qdrant-backend.md)和[旧后审](../reviews/qdrant-post.md)，覆盖同版本多路径、缓存、两版独立向量、失败恢复、过期请求和 Web 资源修复。Q5.missing 复用[窗口](../evidence/macos/qdrant-window.md)。其余 18 组见[窗口及边界](../evidence/macos/qdrant-delta.md)和 [MCP](../evidence/macos/qdrant-mcp.md)。 |
| qdrant.sources | Q3.catalog、cancel、digest、archive、remove 复用[Static](../evidence/macos/qdrant-static.md)和[旧窗口](../evidence/macos/qdrant-window.md)，包含缺摘要拒绝、损坏缓存、精确确认、同版外部库保留。补验[在线下载和失败恢复](../evidence/macos/qdrant-download.md)、[指定版本安装](../evidence/macos/qdrant-mcp.md)。 |

[增量前审](../reviews/qdrant-delta-pre.md)和[后审](../reviews/qdrant-delta-post.md)。[原版九组截图](../evidence/macos/original/qdrant/README.md)覆盖同状态业务区。服务表隐藏常规底栏，仅在运行中程序缺失时保留紧急停止入口。沿用原生编辑器和缺配置提示。注册仍为数据库第 13 项，五页、运行时 Web、仅 Static。Web 依据受管 PID 和实占端口打开，原版写死 6333。非当前行启动按钮已有公共 hover/focus 处理。窄窗保留横向滚动和右固定操作列。

## 旧库与所有权

使用已有安装前先停服并备份。服务页选中已探测程序，目录完整且尚未登记时，点击行内启动，核对路径并确认后登记本地 storage 和 snapshots，随后继续启动。取消不会登记或启动。标题旁的「登记已有 Qdrant 数据」仅登记，之后需手动启动。原版没有登记环节。QdrantModule 在 operation 和 files 锁内复核选择、程序指纹、配置摘要、目录身份、peer 及占用；原子写入私有记录。取消、失败或身份不符保留原目录。该操作不能替代备份或离线完整性检查。自定义存储、分层或复合路径配置、集群不自动接管。已登记目录丢失时须恢复原目录。含数据或配置的安装禁止自动移除。

OwnedService 按实例和世代控制进程及回收；Transfer 按安装目标和任务跟踪下载，退出取消。配置保存与重启、安装与资源补齐及刷新分别报告结果。证据有效性仅随相关调用路径变化复核。
