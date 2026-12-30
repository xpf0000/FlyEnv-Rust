# macOS 正式启动接续原版搜索安装与插件的独立后审

2026-12-31，审查人 search_post。结论 APPROVED，限 [独立前审](plugin-desktop-pre.md) E1–E4 及其增补。原版为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 干净起点为 `5ec12a2dc5c313ba37e784bd0a81e39db5c18389`。我逐项核对了原版入口、起点到当前工作树的差异、新增源码和测试、运行回执及同一状态的服务页。插件平台其余工作、其他系统及签名发行包的验收状态保持原判。

## E1 用户配置与安装路径

原版 `main/index.ts`、`RunPath.ts`、`ServerPath.ts` 分别确定用户配置目录 U 与全局运行目录 R。普通 macOS 在 Application Support 和 Library 下分别优先选择已有的 PhpWebStudy，其次 FlyEnv。[平台路径](../../../crates/platform/src/paths.rs)与 [AppContext](../../../crates/application/src/lib.rs) 沿用这个边界。显式指定测试目录会改变本次启动所见的安装。默认窗口直接使用现有目录，不需要导入、复制或重装。

原始反例复查了开发预览与临时 HOME 下的正式启动，两者分开判断。前者的空根不能说明已有软件缺失。后者按原版布局放置安装时，改动前四个内置模块均能显示，等待 OpenSearch 导航超时。此时插件目录位于 R，Rust 起点在 U 下查询。

## E2 安装发现、选中与显隐

从原版 `Module.ts`、`Version.ts`、四个 fork 提供方和 OpenSearch 版本入口反查发现、偏好与注册。提供方仍按程序路径与实际版本探测。官方 OpenSearch 的插件版本、引擎版本、启用和显示是四个独立条件。启动时 [Composition](../../../src/app/Composition.ts) 只观察本地目录，取得授权快照后由 [Registry](../../../src/plugins/Registry.tsx) 按可执行项注册。没有增加市场请求、内置服务或内置 MCP 注册。

[隔离窗口复现](../../../tests/ui/verify-existing-search.py) 使用正式入口和一次性 HOME。两轮冷启各显示 Elasticsearch 一行、Meilisearch 一行、Typesense 两行、ZincSearch 两行、OpenSearch 一行。逐个二进制只出现一次，Typesense 29.1、ZincSearch 0.4.5 在新版共存时保持原选择。已对照两组各五张中文浅色服务页。原版 0.1.1 发布包用来核对官方摘要和清单，隔离组件使用占位入口、测试明文身份和 2.19.0 引擎夹具。

经授权的本机开发宿主服务页显示四个内置模块共六行以及 OpenSearch 3.9.0。只核对已提供的截图，未接触用户目录或系统凭据。个人截图不入库。此处核定范围为发现和读取，服务页的启动按钮不能证明实际进程已成功运行。

## E3 Meilisearch 工作目录

原版按完整 bin 查询 localForage 中的 `flyenv-meilisearch-storage-dir`。未指定时取 R 下的 `server/meilisearch/主.次`。[现有目录解析](../../../crates/core/src/user_config.rs)和 [Meilisearch 存储](../../../crates/modules/meilisearch/src/storage.rs) 保留原先的选择记录、显示与实际访问检查。读取旧目录名称不授予任意路径写权限，旧浏览器库忙时沿用已有保护。

两组隔离启动均验证目录栏，开发宿主的 1.51.0 也显示主次目录 1.51。集成测试覆盖旧布局复用、目录按需建立及配置失败后不创建工作目录。本轮未在用户索引上启动服务、写入数据或另验自定义目录的实际进程工作路径。

## E4 插件根、身份与写入

- **整套选择。** 原版 `PluginManager.ts` 把登记、身份、插件包与专用运行时数据放在 R。[目录选择](../../../crates/application/src/plugins/disk/desktop.rs)对正式实例固定一个插件根。R 与 U 均有资料时以 R 为准，U 原件保留。仅 U 有旧版 Rust 安装时保持 U。空插件目录本身不算安装。损坏、不可读或更换过的已绑定目录不能触发回落或重建。读取空目录不会主动创建插件安装。
- **授权范围。** 原版 `Application.ts` 延迟取得系统授权。已有安装使用原清单字节、插件 ID、版本和安装身份复核。仅真实默认账户、正常 R 且无显式重定向时，才可能通过系统接口读取已有受保护身份。非空 `FLYENV_DATA_ROOT`、便携设置、隔离 HOME、仅 U 兼容及嵌入上下文均无此权限。配置了自定义根仍可按根发现软件，受保护插件在无法校验时不激活。拒绝后同一实例不反复请求同一封装，重开可重试。身份及登记未以明文替换或重新签发。两份 Cargo 锁文件只增加已有依赖的直接引用。
- **错误分界。** 初审发现可见目录缺登记时本地目录和市场结果不一致，且仅 U 的旧登记在身份缺失时仍可改来源。复核 [扫描](../../../crates/application/src/plugins/inspect.rs)、[身份](../../../crates/application/src/plugins/disk/identity.rs)、[来源](../../../crates/application/src/plugins/state.rs)和 [反例](../../../crates/application/src/plugins/disk/desktop/tests.rs) 后确认正式 R 与仅 U 均按共享错误拒绝。单包清单原文变化只令对应包失效。窗口两例分别破坏身份、移除登记，OpenSearch 均不出现，内置 Meilisearch 仍能访问。测试复查原件、未选根、用户配置未知字段及未生成第二套登记。
- **显式安装与私有来源。** 无 R 的首次安装反例从 [stage_install 到 commit_package](../../../crates/application/src/plugins/changes/tests.rs) 使用生产暂存和发布路径。只读后 R 仍不存在，显式发布后入口、身份、登记均在 R，U 为空，无残留暂存目录，重开认出一项。另测第一次添加来源及目录替换。市场端到端授权、下载和升级沿用独立私有夹具。初审指出来源读写不应向显式私有环境新增身份文件前置检查，修订后私有来源读写在身份文件非 UTF-8 时仍可完成，身份字节未变。
- **停用及卸载。** 对照原版 `setEnabled` 和 `uninstall`，初审发现失效旧请求可能先停服务再失败。现在 [withdraw](../../../crates/application/src/plugins/changes.rs) 先核有效登记和目标安装，释放目录锁再停止，提交时重新校验。使用可计数的服务替身，坏登记、缺共享身份、空登记各试停用与卸载，六次均失败且停止计数为零，登记不变。恢复有效安装后停用只停止一次并持久化。已持有实例的明确停止入口和退出清理继续有效。
- **消费者。** 六个服务工厂、快捷键和 AI Memory 桌面偏好仍使用 U。专用 worker 的登记、捕获与验证均使用选中插件根的 `plugin-data/ai-memory`。OpenSearch 自身不要求该 worker。实际服务和终端请求仍经宿主权限检查，内置模块直接走自身注册表。对应 [OSP01 和 OSP27 后审](search-opensearch-post.md#桌面插件目录接续对-osp01-和-osp27-的影响) 单独核对了来源和签章。

## 回执与结论边界

核对 00:31:45 开始的验证批次。插件和市场单元组 73 项通过、无忽略，含专用 worker、目录替换、身份拒绝、首次安装、私有来源及停机反例。两份授权包用例通过，另行准备的 13 份清单通过目录核验。架构运行检查通过。

集成组的原文件读取、Node 用户配置、目录和版本缓存用例通过。搜索引擎组 12 项通过，四个在线目录及完整发行包两项按测试配置跳过。额外 Electron 工程和笔记夹具也未在此批次运行。未据此扩大到 v1 许可补录、全新安装身份生成方式、其他插件或签名发行宿主的系统授权。
