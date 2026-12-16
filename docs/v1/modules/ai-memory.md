# AI Memory 0.1.5 的 macOS 原生适配

固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，路径相对 plugins/ai-memory。沿用[原版回归入口](../reviews/plugin-ai-memory-pre.md)，只操作隔离数据，保留原版协议与存储，不访问开发者真实记忆。

| 范围 | 源码与待验收行为 |
| --- | --- |
| 安装与进程 | plugin.json、fork/index.ts、MemoryWorkspace.ts，b7f9eea2。API 2 的专属进程独占 dataRoot，拒绝重复初始化。维护排空已入场任务，新调用排队至维护完成。未初始化、关闭或恢复无法继续时拒绝调用。公开五个 flyenv_memory_* 工具，后台管理和维护方法单独授权。与 PH15–25 核对版本更换、路由撤销和文件审计。 |
| 范围与项目 | core/validation.ts、fork/ScopeCoordinator.ts、ProjectRegistry.ts、ProjectMerge.ts，1fdef17b。全局与项目严格分离，路径规范化和真实目录标识、候选、显式创建、移动和重新关联，目标已有记录时确认合并，冲突、中断、失败恢复及旧 ID 可读。多范围锁顺序与失效租约。 |
| 写入与回执 | fork/RegularFile.ts、AtomicFile.ts、RecordStore.ts、Deletion.ts，bd29ebda、682356aa。store 按范围键和请求生成 SHA256 的 UUID v8，摘要去掉 scope 与 project_path 后按原版递归排序编码。保留历史版本、来源、乐观修订、幂等、同号不同参数冲突、未知结果重试。删除恢复不能复活旧正文，墓碑无内容。检查链接、并发换文件、同步失败和重开。 |
| 检索与资源 | core/limits.ts、schema.ts、search.ts、fork/ScopeCache.ts、MemoryEngine.ts，487d242f、9bc08553。中英文 NFKC 及停词、元数据权重、置顶近期、归档过滤、可选跨范围、快照绑定游标、过期重查和省略标识。16 KiB 正文、256 KiB 单记录、8 MiB 范围读取、4 MiB 缓存、4 路读取、8/32 KiB 默认及最大回复。验收 tests/experiment、evaluation 与 search-pagination。 |
| 页面 | render/Index.vue、MemoryUniverse.vue、neural、controller.ts、manager.ts、MemoryEditor.vue、MemoryOperation.vue、markdown.ts，21b039f3、f5b14e21。按组件迁移四页签、三维星图及渲染失败降级，定位、筛选、查看、编辑、修订冲突、归档与删除，保留过期回复和待决写入防护。用原版与原生英中窗口复核。 |
| 连接与调用 | render/MemoryConnect.vue、connect-*、MemoryCalls.vue、fork/rules-installer.ts，2dd7cfa9、d2fb77f6、8a718e02。六个自动客户端及手动接入，保留已有配置及非托管规则，区分语言、重复操作、失败和可重试结果。按工具和归属展示审计，不记录原文。 |
| 维护 | render/MemorySetup.vue、MemoryProjectPaths.vue、MemoryProjectConflict.vue、maintenance-*、fork/memory-backup.ts。互斥备份和恢复、校验目录与文件、操作 ID 和结果查询、失败后恢复、重启、缓存失效和页面关闭。 |

[独立清单 AM01–30](../reviews/ai-memory-pre.md) 全部纳入上述范围，原版测试只证明参照行为。

- AM01–03 以当前声明为准，允许 macOS，原版仓库内 registry 的空 URL 不可用于下载。隔离本地包与真实可用的远端源分开取证。维护及管理方法不注册为工具。
- AM04–11 部分成功且有数据的 search 可用，部分删除仍为错误并保留恢复语义。以原版持久回执做双向兼容检查。
- AM12–19 采用当前星图和四页签。历史夹具的分页与包含全局选项不再是当前控件，保留协议分页。按插件归属的诊断与持久审计分别验证。
- AM20–24 写入配置、启动服务、工具可用性与规则安装分别记录成功和失败，跳过真实依赖失败的后续步骤。只在隔离客户端目录测试。
- AM25–30 重关联与恢复期间排队，确认合并前核对目标和 mergeRevision，拒绝过期确认，保留成员记录、回执和失败恢复。

## AM01–11 进度

[进程、存储和官方包验证](../evidence/macos/ai-memory-engine.md)。受信清单为 c39c72d 的 plugin.json，将 fork/index.ts、render/Module.ts 替换成实际发行包的两个 .mjs 相对路径。只接受正式来源、已启用、无冲突、安装身份及完整声明相符的包。应用通过受限 plugins.memory 路由派发专属进程，前端未取得通用 worker 入口。调试环境从明确指定的本地路径加载自有进程，发行归档使用 Contents/Helpers。锁由子进程持有，宿主确认退出后才能替换。

输入按到达次序校验和解析项目，入队后最多四组独立范围可并发，同范围及合并组按顺序执行。搜索只缓存当前元数据，按插入顺序回收，成功写入更新单条，目录身份变化、删除或不确定结果清除对应缓存。AM12–30 与 MCP 集成仍需逐项验收。

### 维护与规则

[AM23–24 和 AM26–30 实测](../evidence/macos/ai-memory-engine.md)补充了双向恢复、项目重连、合并保护和原版六客户端规则路径。维护和重连由数据根的专属进程排队，主进程持有安装代次。操作编号和参数匹配时返回已有回执，超时后查询原结果。恢复期间保留锁，提交后才清空旧缓存。桌面端只允许追加随应用交付的双语规则，不接受客户端提交任意规则正文。用户显式点击后才写入选择的目标。原生保存面板、跨页维护和完整退出流程仍需复验。

### AM12–25 页面

由[固定原版界面](../evidence/macos/original/ai-memory/README.md)的组件和控制器迁移到 src/plugins/AIMemory。普通侧栏根据本地安装核验结果注册，启动不拉取市场。控制器、项目和页签状态跨页面保留，切换详情清除上一条的重试归属。接入页调用由 MCP 模块提供的接口，启动、启用、客户端配置与规则安装分别处理失败。见[窗口与回环证据](../evidence/macos/ai-memory.md)、[实现后审](../reviews/ai-memory-page-post.md)和[视觉复核](../reviews/ai-memory-visual.md)。仍需验证未知结果、故障降级、系统面板与长时间动画性能。
