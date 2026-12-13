# ZincSearch 独立后置审查

`dotnet_review` 基于原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 ZincSearch Vue、fork 服务、共享启动诊断和文件消费者，核对 ZNS1、ZNS2、ZNS3、ZNS4、ZNS5 和 ZNS6 的 Rust 实现、双语 AppKit 实拍及两份真实官方运行。 [独立前审](zincsearch-pre.md) · [实机验证](../evidence/macos/zincsearch.md)

## 已核对

- 英文 1200×800、中文 900×800 通过正常侧栏和五个顶级页，七列服务表、独立 Env、Static 单来源、两路日志及运行中的地球均有实拍。与原版同尺寸对照，服务表分隔线约高 1 点，原生 Env 编辑器未显示原版 minimap，日志编辑器仍显示。beta3 的完整版本号和日志身份保留。 [原版实拍](../evidence/macos/original/zincsearch/README.md)
- 0.4.10 冷下载和 beta3 已校验缓存均通过受管收据核对、回环监听归属、端口占用后重试、HTTP 鉴权、真实写入与检索、同版本重开、双日志和活卸载。配置逐字保留，索引目录与日志仍在，确切进程和监听已退出。独立浏览器确实打开两版 `/ui/login`。 [AppKit 命令结果](../evidence/macos/zincsearch/appkit-results.txt)
- 发现复用既有系统、包管理器目录、PATH、自定义路径及探测缓存。官方程序在处理 `version` 前也会准备数据。新版以私有 cwd、目录和临时凭据运行命令，避免在候选安装旁写 `.env` 或 `data`，并对安装身份和指纹复查。官方旧版大写 `Darwin` 归档已在独立目录执行真实 `version`。 [发现实现](../../../crates/modules/zincsearch/src/discovery.rs) · [上游证据](../evidence/macos/zincsearch-upstream.md)
- 配置沿用 `zincsearch.env` 与 `.default`。日志按选择的安装和完整版本名分别取 `start-out` 和 `start-error`；清空确认检查当前文件身份。正常 AppKit 验证覆盖日志存在、缺失及工具状态。两版同窗换版、清空、Finder 定位和导入导出分别需要独立交互实证。 [文件实现](../../../crates/modules/zincsearch/src/document.rs)

## 风险和待验边界

- 跨版本共用或包含同一数据目录时，候选程序在确认就绪前可能已经改写索引。实际目录按规范化路径比较。自动恢复仅适用于同一可执行身份或彼此独立的数据目录。AppKit 当前覆盖同版本重开。两种换版失败有单独的后端回归。 [服务实现](../../../crates/modules/zincsearch/src/service.rs)
- 首轮服务预检仅用端口号判断旧进程占用。macOS 私有 socket 实证 IPv4 `127.0.0.1:P` 和 IPv6 `[::1]:P` 可由不同进程同时监听。修正先尝试保留实际候选地址，再针对确实重叠并已确认归属的监听允许释放旧端口。Neo4j 使用同一预检，保证多端口服务逐一验证。
- 启动失败附带本次进程 stderr 的有界尾部，旧日志和匹配凭据、密钥或令牌的行不进入界面通知。真实双流仍在各自的版本日志。子进程接收 `ZINC_*` 和上游实际识别的 `GIN_MODE`，动态加载器和 shell 环境变量留在宿主边界。TLS 正常启动及 Intel 留待对应真实环境。 [设置实现](../../../crates/modules/zincsearch/src/settings.rs)
