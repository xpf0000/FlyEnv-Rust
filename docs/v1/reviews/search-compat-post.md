# 搜索服务启动兼容与错误提示独立后审

2026-12-31，macOS arm64。source_review 对 S1–S4 增量独立复核通过。核对 [shared_post 的前审](search-compat-pre.md)、原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c、Rust 5ec12a2dc5c313ba37e784bd0a81e39db5c18389 加[既有桌面插件接续](plugin-desktop-post.md)的实际差异。实现者通过临时目录运行，后审检查代码、失败样本、最终命令输出、同状态截图及[可复跑的启动记录](../evidence/macos/search-startup.md)。本次没有在用户数据上启动或改写服务。文件按钮 F1–F3 由 shared_post 另审。

## S1 · 旧索引的来源与运行期

原版 src/fork/module/Typesense/index.ts 35–114 和 c9414b56、4ce79270 按 INI 的 server、顶层及默认 data 选择路径，用原配置和日志目录启动，未产生 Rust 的发行标记。旧测试曾在占端口检查前报 Existing index has no verified release ownership。核对 typesense 的 plan.rs、plan/legacy.rs、legacy/boot.rs、legacy/state.rs 和 service.rs 后，补充的兼容范围如下。

- 只有 macOS 原版 server/typesense 私有树下的未标记非空目录可走旧索引识别。已有标记优先，跨版本、未知来源和不合规外链仍遭拒。日志要能在最后一次启动中，按同一主线程顺序辨认准确发行版、原 db 与 meta 绝对路径、非零监听及退出。新会话损坏不能退回旧一次。两个 RocksDB 的 CURRENT 须指向真实非空 MANIFEST，核 IDENTITY、时间和 Raft 的 log、meta、snapshot。仅有同名空目录不成立。
- 29.1、30.2 的实际自定义路径先复现未找到 state。两版各自把末级带空格的目录用于 db 和 meta，另把同级去空格路径用于 state。对照启动记录，只有同一完整会话后台线程重开原库，按顺序出现三条 storage.h 的去空格记录并由 raft_meta.cpp 加载对应状态，才可据此承认分离的旧布局。祖先转换、多解、同名冲突、旁目录多出内容、树可外写、外部链接均受保护。空索引不能拿走已有旁目录，已有标记也不放宽私有树和配对检查。
- 两版实启确实会重建 db 和其中的 IDENTITY。启动前检查原库，交接和运行中继续持有数据目录、分离父目录、state 及 meta/IDENTITY。对仍在运行的同路径，在停旧服务前复查，后续启动和恢复也重查。仅检查、端口冲突、认证错误、缺一路监听、取消、版本不符或提前退出都不能提前写入接续标记。启动成功需核受管进程、双监听、就绪观察期、健康响应及认证版本，复核路径与当前请求后才在原数据目录独占创建标准标记。原 INI、密钥和数据都不搬动。标记只记录发行版，运行期句柄在停止且不再恢复时释放。
- 核 type-guard、s1-guard、s2-mod、s2-actual、type-lifecycle 的不同断言。两版各有默认和分离布局，服务行和侧栏共 8 次读回旧文档，清日志再保存的 4 次重启均可查询。另 4 次在运行时把含原 state 的同名旁目录换成结构合格的新目录，重启被拒，旧 PID 与两个监听仍在，复原后原文档可查。仅换 state 或用相同字节重建 meta/IDENTITY 另有单测。普通失败恢复另核进程退出 41 后原方案以新 PID 恢复。真实本机 30.2 仅核只读证据，前后没有新增标记。

## S2 · 有空格的 OpenSearch 路径

原版 plugins/opensearch/fork/OpenSearch 下的 index、homebrew、startup 和 13fd3ec0、d6feaa21 按所选 wrapper、实际 home 和配置启动。实测 3.9.0 在 Application Support 目录把 java.io.tmpdir 后半段分成类名。no-jdk 弃用警告不能解释失败。复核 discovery.rs、discovery/jvm.rs 和 service.rs，安全路径保留，仅在临时路径有分词或通配风险时，为版本探测或服务单独分配 0700 目录，限定父级、所有者和写权限。检查可写父级、软链、非 sticky 和通配符反例。只向子进程传入相应 TMPDIR 与 OPENSEARCH_TMPDIR，保留 wrapper、HOME、配置、数据、当前目录和 PID 归属。

探测作用域及服务 Runtime 分别保存临时目录，子进程未收回时保留所有权，启动仍核启动后新增的 started、PID、进程组、home 与 conf，以及 120 秒期限。os-real-final 核准原版 0.1.1 插件、3.9.0 JVM 应答和同版 Dashboards，观察临时目录数 0 → 1 → 0 和进程回收。Homebrew 的 node@22 缺 libsimdjson.34.dylib，面板实测输入是本机 fnm v22.23.2，未安装或修复系统依赖。早期失败夹具在探测版本时先退出，修订后才测到服务行和侧栏启动失败，分别使用不同的临时目录且失败后都已释放。

## S3 · 终态和错误显示

原版 ServiceManager/setup.ts 116–118、core/ASide.ts 104、ServiceStart.ts 464–577 及 86ff55af、c1e56ebc 通过窗口报告终态错误。曾复现轮询先暴露一份、保存重启重复提示、相同文本的新一代错误被吞及旧轮询在提示后回填。逐项核对 Installations.ts、ModuleInstalledItem.ts、ConfigRestarts.ts 和 OpenSearch/Settings.ts。

- 有窗口处理器的生命周期操作在变化期间保留原始错误并等到终态展示。服务返回值按代次关联，命令拒绝则向随后第一次对应状态关联。操作后的刷新作废在途旧结果并合并新查询。检查与扫描、没有处理器的状态、后续独立退出和新一代同文故障仍可见。失去安装行仍能停止旧实例。
- 配置保存后自动重启以及开发模式的确认重启都核对了拒绝和显式失败。OpenSearch 保留原错误帮助函数与 finally 刷新，未增加 TLS、证书或启动动作。PHP 回调只使用错误参数。核 in-flight、statuses、unit-status、unit-restart 的保存重启 6 例和 unit-settings 的 14 项 OpenSearch 断言。
- os-error-final 的服务行、侧栏均用隔离启动器注入长诊断，核[实窗错误](../evidence/macos/search-controls/opensearch-failure.png)。两张 1200×800 中文浅色同状态原图相同，悬停 3.2 秒经过轮询后顶部仍只一条，底部无副本。另核关闭、移开后超时、按钮恢复及重试。实际 JVM 成功路径单独见 S2。

## S4 · 其余引擎与范围核对

Elasticsearch 保持发行版专属配置和本地开发保护。es-space 在含空格 TMPDIR 下用 9.4.4 验证 TLS、认证、写入、停止、重开后查询。Meilisearch 仍按 bin 选工作目录并检查 VERSION，ZincSearch 仍按首次等号解析环境项并保留 ZINC_DATA_PATH 及两种日志。两者分别以 1.51.0、0.4.10 在三种宽度实启并释放 PID。没有向其他模块推广索引认领或 JVM 适配。

搜索 42 条中本结论覆盖下列 26 条，关联 146 个既有场景键。其余 16 条没有本次启动差异。登记的场景数不代表本轮重新执行的窗口次数。

| 目标 | 核对项 |
| --- | --- |
| Typesense | typesense.installed-service、TS-UI、TS-REL。旧索引与保存重启按 S1、S3，版本来源未改。 |
| OpenSearch | OSP01 的真实包验证，OSP03、04 的扫描与状态，OSP06、07、08、09、11 的探测、启动及停止，OSP12、13、14 的配置重启，OSP16、17 的 Settings 同文件边界。 |
| Elasticsearch | elasticsearch.installed-development-node、elasticsearch.protected-local-profile、elasticsearch.static-release-archives。安装页仅引用同一表文件，归属和下载不变。 |
| Meilisearch | meilisearch.installed-service、ME-UI、ME-REL。目录、保存重启和版本表分别核对。 |
| ZincSearch | ZNS1、ZNS2、ZNS3、ZNS4。服务行、版本表、配置及运行期失败在各自入口核对。 |

另对 29 条语言间接项的 141 个既有场景键核对普通安装表。LanguageProjects、Maven、Gradle 等经 installationTable 进入 InstallationsController，不创建处理启停错误的 InstalledController。与起点逐字节比较，普通表及其控制器对应实现相同。27 条还关联 F 回执，Gradle 两条仅同文件，已将逐项结论交给语言后审合并。起点已有的 130 条无关失效记录不在本次范围内。

未据此验收其他平台、Intel、签名发行版、来源证据不足的库、用户实际旧库的写入及实启。后续复跑使用[隔离步骤](../evidence/macos/search-startup.md)，保持来源不明和跨版本拒绝的反例。
