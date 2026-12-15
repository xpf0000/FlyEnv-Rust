# ZincSearch 独立后置审查

`dotnet_review` 基于原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 ZincSearch Vue、fork 服务、共享启动诊断和文件消费者，核对 ZNS1、ZNS2、ZNS3、ZNS4、ZNS5 和 ZNS6 的 Rust 实现、双语 AppKit 实拍及两份真实官方运行。 [独立前审](zincsearch-pre.md) · [实机验证](../evidence/macos/zincsearch.md)

## 已核对

- 英文 1200×800、中文 900×800 通过正常侧栏和五个顶级页，七列服务表、独立 Env、Static 单来源、两路日志及运行中的地球均有实拍。与原版同尺寸对照，服务表分隔线约高 1 点，原生 Env 编辑器未显示原版 minimap，日志编辑器仍显示。beta3 的完整版本号和日志身份保留。 [原版实拍](../evidence/macos/original/zincsearch/README.md)
- 0.4.10 冷下载和 beta3 已校验缓存均通过受管收据核对、回环监听归属、端口占用后重试、HTTP 鉴权、真实写入与检索、同版本重开、双日志和活卸载。配置逐字保留，索引目录与日志仍在，确切进程和监听已退出。独立浏览器确实打开两版 `/ui/login`。 [AppKit 命令结果](../evidence/macos/zincsearch/appkit-results.txt)
- 发现复用既有系统、包管理器目录、PATH、自定义路径及探测缓存。官方程序在处理 `version` 前也会准备数据。新版以私有 cwd、目录和临时凭据运行命令，避免在候选安装旁写 `.env` 或 `data`，并对安装身份和指纹复查。官方旧版大写 `Darwin` 归档已在独立目录执行真实 `version`。 [发现实现](../../../crates/modules/zincsearch/src/discovery.rs) · [上游证据](../evidence/macos/zincsearch-upstream.md)
- 配置沿用 `zincsearch.env` 与 `.default`。日志按选择的安装和完整版本名分别取 `start-out` 和 `start-error`；清空确认检查当前文件身份。正常 AppKit 验证覆盖日志存在、缺失及工具状态。两版同窗换版、清空、Finder 定位和导入导出分别需要独立交互实证。 [文件实现](../../../crates/modules/zincsearch/src/document.rs)

## 风险和待验边界

- 跨版共用或包含同一数据目录时，候选程序可能在就绪前写入索引。后端以真实规范路径判断；实际 beta3 TLS 启动失败时，独立目录恢复原进程版本并读回索引，共用目录保持停止和原偏好。显式重开原包仍读回同一文档。共用目录的跨版本成功迁移待验。 [服务实现](../../../crates/modules/zincsearch/src/service.rs)
- 独立 reviewer `zinc_reciprocal` 用真实 0.4.10 复测 IPv4／IPv6 的正反向碰撞均保留原 PID，走过同址合法重启和真正 `TIME_WAIT` 后同端口重开。macOS 逐一核实和候选重叠的监听者，覆盖双栈通配。主验收再通过真实 0.4.10 从 IPv4 回环换到同号双栈，两侧健康响应均属新 PID。ZNS4–5 的本轮失败项复查通过。Neo4j 复用同一预检，后续保留真包独立复跑。 [双向回归](../evidence/macos/zincsearch.md#真实端口与切版失败复测)
- 失败通知取本次进程 stderr 的有界尾部。匹配配置密钥名的行被省略，匹配具体凭据值的位置被脱敏，保留同一行的出错文件及诊断。真实双流仍在各自版本日志。子进程接收 `ZINC_*` 和上游实际识别的 `GIN_MODE`。TLS 正常启动及 Intel 留待对应真实环境。 [设置实现](../../../crates/modules/zincsearch/src/settings.rs)
