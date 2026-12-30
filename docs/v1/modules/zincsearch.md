# ZincSearch

依据固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 macOS 实现。入口从 `src/render/components/ZincSearch/{Module.ts,aside.vue,Index.vue,Config.vue,Logs.vue}` 追至 `src/fork/module/ZincSearch/index.ts`、共享版本管理、服务、配置、日志和 MCP 消费者。

| 编号 | 迁移行为与验收 |
| --- | --- |
| ZNS1 | 搜索引擎组、排序 4、28 点侧栏图标内缩 4 点。按 Vue 组件迁 Service、Version、Configuration、Log、Error Log 五个并列标签。无选择初次进 Static，服务空表沿用生产语言上下文和七列表头。配置与两种日志单页省略内层卡头。对照英浅色 1200×800、中文深色 900×800。 |
| ZNS2 | Static 和官方发布页。原版目录键 `zincsearch`，mac/arm 与 mac/x86 各 14 项。匹配发行 tag、准确架构、文件名和官方 SHA-256，保留旧包 `Darwin` 大小写及预发行后缀。核验归档和真实 `version` 后才发布。查找已存在的 Homebrew/MacPorts 等安装、自定义目录及 PATH，复用缓存与失效规则。版本探测需要私有工作、数据目录与一次性引导凭据，原安装不产生 `.env` 或 `data`。 |
| ZNS3 | `zincsearch.env` 和对应 `.default` 属于模块目录，无安装可进入。保留共享默认、保存、导入、定位和文档。逐行 trim，跳过整行注释，按首个等号切分，移除边缘引号，最后的同名键有效。保留模板的回环 `127.0.0.1:4080` 和首次建库凭据，既有索引继续使用原凭据。凭据仅在私有文件和正式子进程环境中传递。无监听地址回到模板回环地址。 |
| ZNS4 | 两个顶级日志分别按所选版本读 stdout/stderr，验证无安装、缺文件、空字节、真实内容、换版、刷新及确认清空。直接启动并监督私有 PID，用当前子进程已拥有的 HTTP 监听和 `/healthz` 确认就绪。两套官方程序各验证真实认证、写入、检索、停机和重开。正常退出也可在 stderr 输出，沿用真实流。 |
| ZNS5 | 运行时显示绿地球、20 点图标、10 点左距及 600ms 的 `ZincSearch UI` 提示。只外开当前归属实例的根 URL。处理自定义端口、IPv4/IPv6 及通配地址映射到回环。点击直接交给系统浏览器。上游根路由的 `302 ./ui/` 属于 ZincSearch 程序。 |
| ZNS6 | 原版公共服务、托盘和退出消费者沿用统一模块接口。MCP 原版允许生命周期、版本查询/安装、公开文件路径，无数据库连接信息。卸载确认后回收确切运行实例和受管安装，保留配置、索引与日志。实测隔离的旧资料副本保留选择与备注。稳定版和 beta 的实际索引分别验证，未做跨版本共库及回滚。 |

前审核对发现，目录中的 28 项官方 SHA-256 均可查证。三个 beta 的资产元数据含摘要。其余条目按同 tag `checksums.txt` 的精确文件名取摘要。0.4.10 和 0.4.9 的 macOS 文件名用 `darwin`，0.4.8 至 0.4.0 用 `Darwin`。上游 0.4.11 资产没有预编译 macOS 包，原版目录也未收录。上游 beta3 支持 TOML，同时非空环境变量仍优先，保留原版 `.env` 工作流。旧共享探测的 `1.0.0` 与完整 beta 身份可能产生歧义，只有唯一可信匹配时才恢复旧选择。 [独立前审](../reviews/zincsearch-pre.md) · [原版窗口](../evidence/macos/original/zincsearch/README.md) · [官方程序复跑](../evidence/macos/zincsearch-upstream.md)

本轮补齐原桌面根下 app/zincsearch/V 发行布局、server/cache、共享环境文件和双日志的选择，核对冷启动、目录与菜单、组控和 MCP。浏览器尚持有已关闭连接时，复核无冲突监听后允许重开。主动监听仍阻止抢占。只为本模块启用此分支。beta 探测保留版本后缀和发布身份。启动失败诊断过滤凭据，环境编辑器及日志仍显示文件内容。

探测失败行保留原版错误提示、备注和更多操作。不将无法识别版本的程序加入新的启动组候选。已保存的路径仍在时，启动失败按组内的继续策略处理。未验证的程序不能启动、抢占当前服务或改写环境。配置保存后如需重启，按每次成功写入等 800 毫秒，手动操作与换代会取消旧请求。

[本轮范围和复现](../evidence/macos/search-engines/README.md) · [窗口与系统结果](../evidence/macos/search-engines/zincsearch/checks.md) · [逐项反查](../evidence/macos/search-engines/zincsearch/parity.md)
