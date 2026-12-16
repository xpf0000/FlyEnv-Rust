# llama.cpp 官方插件独立前审

审查者 llama_pre 从 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 干净的 master 独立提取。FlyEnv-Rust 起点 `f4ef9e5bb83be3cb98ccd6221399d37f2e0328cd`，工作树另有 OpenSearch 改动。本次仅阅读源码、历史与测试，核对现有发行件散列。待主清单比对及复核，以下均为待验断言，未运行程序。

路径相对原版 `plugins/llamacpp`。发行目录 `dist/plugins-release/registry.json` 对应 official 为 true，`llama-cpp-0.2.11.flyenv-plugin` 实测 SHA-256 为 `918c1f29e69bc6a2ef0aabfe82b294796c989ad87d77c916ae70bbf2d74248c3`。版本以 plugin.json 和 6f461534 为准，README 标题仍为 0.2.10。macOS 仅原版 arm64 Metal 静态变体适用。没有本地源码构建、Brew/Port、Intel 静态变体、额外推理聊天入口或托盘。Windows 目录共享锁重试、Linux 和 CUDA 伴随包不适用。

## 行为和可区分的回归输入

| ID | 原版入口与责任方 | 操作及应验结果 |
| --- | --- | --- |
| LCP01 | plugin.json、render/{Module.ts,aside.vue}、宿主 AppServiceModule | 验包启用后按 llama-cpp、ai、70、ai.svg 展示。ServiceSwitch 含运行、禁用及解释，点击不导航，侧栏、组操作和主页共用 startExtParam，不带启动输入的停止仍可执行。对照 Kafka aside 和 89f834c4。停用撤销新入口，回收本代任务及自有服务。 |
| LCP02 | render/Index.vue、AppModuleSetup | mt-3 单选页签依次服务、版本管理、模型、设置、日志，初始化合并、checkVersion、记住页签。设置保留挂载，离开设置或切路由执行 canLeave，移除守卫。配置直达指定模型，关联带入投影键，同仓库跳到模型库、填仓库、搜第 0 页再展开。 |
| LCP03 | Index.vue、ServiceManager、controller.ts | 工具左侧只在已知运行时显示文本或已传投影标签及投影路径、模态提示。配置、黄色截断已选文件、480 宽弹层，过滤可用独立主文件，禁忙、同项忽略。显示实际 /v1，IPv6 带方括号，已保存不同则列下次地址。复制及失败提示。 |
| LCP04 | render/runtime/Index.vue、controller、fork/release.ts | 公共 Manager 静态页仅稳定、预发布两档，加载禁切。GitHub ggml-org/llama.cpp releases 经代理，30 秒，每页 100，稳定最多 20 页至首个匹配页或空，预发布只首屏。带或不带标签的 llama-bin 压缩包按系统架构筛选，频道各自内存缓存，合并在途、显式刷新，失败可重试。 |
| LCP05 | fork/LlamaCpp/index.ts、shared/runtime.ts | 从 llama-cpp/runtimes 子目录 flyenv-runtime.json 取 release、相对 executable 或 llama-server、后端及 note，坏 note 回退 flag 再 CPU。无目录为空。版本行按目录名合并本地及在线，并补仅本地项，显示后端、大小、进度，卸载先确认。验证缺失、坏清单、越界二进制，禁止任意路径执行。 |
| LCP06 | fork/runtime.ts、fork/LlamaCpp/index.ts | 仅官方 GitHub HTTPS、标签和文件名匹配，拒绝凭据及畸形散列。独立 staging，验已知大小和 SHA、解压定位、--version 探测保留末 64000 字符、写清单、备份再激活。缺可执行、退出非零、信号和错误输出保留末尾诊断及旧包。回滚失败报双错及备份位置，成功后清理错不改成未装。卸载拒根或越界。 |
| LCP07 | controller.runtimeOperations、runtimeMutations | 安装按目标去重排斥，异目标可并行。启动中拒变更，变更中拒启动，同目标正在运行先停，停失败保留文件。跨页显示每行进度，刷新已安装串行并核对目标，刷新失败显示操作已完成及刷新问题。终态释放，不重放安装。 |
| LCP08 | render/models/Index.vue、controller.modelView、src/render/util/ModelSize.ts | 卡片默认本地，另有模型库，刷新、扫描警告、登记重试、搜索清空与 Enter、空查询热门提示、加载和两种空态、库分页。表头及行 59，名称弹性，类型 160、大小 140、库进度 150、库已装 100、操作 190。名称提示 600ms，本地点击在 Finder 显示。主文件大小沿 Ollama 分别以 max(70% 显存,15% RAM) 和 max(显存,30% RAM) 分色。 |
| LCP09 | controller.searchModelLibrary、getHubModelFiles、fork/models.ts | 匿名 Hub，filter=gguf、下载量降序，空查去 search，limit 20、skip=页号×20，满页显示下一页。按查询页和仓库修订缓存、合并请求、保留分页查询及展开。模型页挂载先核对本地，再预载尚未载入的库。手刷成功失效全部查询页及仓库文件，新搜索成功重置展开，换页后旧成功和旧异常都不能覆盖当前页。 |
| LCP10 | fork/models.ts、shared/modelFile.ts | 校验 repo 和 revision，递归树按 Link 翻页，只接受同源同路径，拒绝环。显示全部 GGUF、许可、LFS 大小及 SHA，区分主、投影、draft/MTP、分片、辅助和未知，提示不替代文件检查。代理明确启停，429 独立提示，瞬态无响应连接错误最多重试两次，200/400ms，取消打断等待。 |
| LCP11 | controller.modelOperation、src/main/core/ForkManager.ts、fork/LlamaCpp/index.ts | 单个下载按操作 ID 和文件键跨页保留。下载与取消必须同 owner。拒绝取消恢复运行并报告，接受后等待真实终态，取消中禁重复及迟到进度。流进度间隔至少 200ms，末字节变化强制上报。终态移除监听和临时任务，允许重试。 |
| LCP12 | fork/models.ts、tests/modelPaths.test.ts | 仅安全 GGUF 路径。按仓库、修订、相对父目录哈希隔离 hub-files，同名不同路径互不覆盖。自定义根链接取真实路径，拒子链接逃逸。独立 .part，已存在拒覆盖，验长度、散列和取消，改名后检查文件，临时 .flyenv.json 再发布。摘要中取消、sidecar 失败回收本次产物。 |
| LCP13 | controller.performModelDownload、retryModelRegistration | 完成文件及 sidecar 后按 localPath 替换目录记录。持久化失败为 partial，仅重试登记，不重下也不自动承认旧配置指纹。当前 V2 只同步已保存选择，首个下载不自动选服务模型，辅助文件不自动绑定。 |
| LCP14 | fork/models.ts、localModelIdentity.ts、localModelFiles.ts | 默认 llama-cpp/models 或用户指定绝对目录。深度 12，候选 5000，子符号链接跳过，单项失败列原因。合法匹配 sidecar 恢复来源，错位、损坏、无记录可按真实路径散列前 20 位加 local 修订及相对路径识别本地文件。 |
| LCP15 | controller.scanLocalModels、tests/catalogue.test.ts | 初始化、进入模型和模型设置、刷新时合并扫描，批量核对已登记文件。缺失从可选、已装和列表消失，保留配置及记录，恢复可见，不切服务。单项权限错和目录扫描错保留可用同级。串行写入，迟到扫描不得复活已删或覆盖新下载和替换，失败离开检查中。 |
| LCP16 | fork/gguf.ts、modelReferences.ts | 只读元数据和张量目录，16 MiB、2 秒，限制字符串、数组和计数。区分预算未知与截断损坏。元数据可识别任意文件名投影，不单独启动分片、投影和辅助文件。外部未验证投影须明确允许，投影不能当 draft。 |
| LCP17 | shared/modelFile.ts、fork/modelReferences.ts、profiles.ts | 模型键为仓库、修订、相对路径三元组。优先同仓库不可变提交证据，不自动认定 main 一致。受管引用核对真实根、当前 sidecar 或本地身份，复查大小、已有散列和 mtime。外部投影、draft、模板只引用可读绝对文件，禁止自动复制或删除。主文件同尺寸变更需显式确认沿用，辅助文件变更要重选。 |
| LCP18 | controller.deleteModel、profiles.collectModelReferences、fork/LlamaCpp/index.ts | 确认删除，先列其他模型所引用的投影、模板、draft 和额外参数依赖。后端拒绝启动中、未知运行依赖、活动依赖或越界。仅清目标及 sidecar，目录记录和配置串行清理，若已删文件而写记录失败只补清理。删除所选配置后回退其余首个配置键。进程退出后释放保护。 |
| LCP19 | controller.init、render/profiles.ts、tests/storage.test.ts | flyenv-llama-cpp-models 及 flyenv-llama-cpp-settings-v2。仅 no found、expire 或空缺可初始化或迁移旧 flyenv-llama-cpp-settings，保留旧值。已有独立主文件逐一创建配置，继承合法选择或首项，默认回环 8080、上下文 8192、线程 4。已有损坏 V2 或存储错误不覆盖，失败可重试。 |
| LCP20 | ProfilesRepository、settings/{Index.vue,useSettingsDraft.ts} | 分服务及模型修订，排队克隆、写成再发布，过期草稿拒绝，兄弟修改保留。服务和模型单选切换、切模型、切页和离开提示保存、放弃、继续编辑，放弃重置且不再询问。恢复默认只改草稿，迟到选文件不得污染新目标。 |
| LCP21 | settings/ServiceSettings.vue、key.ts、fork/config.ts、prepareLaunch.ts | host 限 localhost 或 IP，端口 1–65535，非 localhost、127.0.0.1、::1 要求私有 key 文件。选择或清除自定义模型目录。新密码可见切换，随机 32 字节转十六进制，16–512 可打印字符，独占写 secrets 下 0600 文件、父 0700。回填路径、清密码，预览日志不回显明文。 |
| LCP22 | settings/ModelSettings.vue、settings.css、tests/vue.test.ts | 编辑 B 不切服务 A，单独设为服务模型。检查目标运行时独立，只有当前模型且运行时一致才显示保存并启用或重启。无主模型空态、文件替换警告。标签在上、说明跟随、表单宽至 880，双列间距 24，设置容器至 640 单列，文件及长项整行，按钮在下，底部操作。 |
| LCP23 | settings/sections/OptionFields.vue、shared/{launchOptions,validation}.ts、fork/launchArguments.ts | 基础资源及别名、GPU 层和设备、batch/ubatch、并发、Flash Attention、KV、加载、连续批处理、context shift、split 和主 GPU、采样默认值按原描述表逐字段转。跟随默认不传，保留合法 0、false、-1，校验范围、组合和枚举。后端值隔离，休眠项不清空，Metal 数字索引转 MTL 名，逗号列表去空格，空值省略。 |
| LCP24 | ModelSettings.vue、sections/{ChatSettings,SpeculationSettings}.vue、fork/prepareLaunch.ts | 投影未设、纯文本、单文件三态，额外参数来源可显式移入表单。投影设备、卸载和图片 token 仅启用时生效。模型内置、命名、本地模板，Jinja、JSON kwargs、思考预算和格式。投机默认、禁用、draft、MTP、ngram，校验上下限和 tokenizer，MTP 可与投影共存并提示加载待验。 |
| LCP25 | fork/capabilities.ts、launchController.detectRuntime | 真实 bin、版本、flag、大小、mtime 作键，合并 --help，失败逐出。冷启动上限 60 秒，输出限 200 万，设备 --list-devices 10 秒、缓存 30 秒。别名、负项、参数个数、折行值列表和 b10545 缩进说明不覆盖线程定义。旧版不支持项保留草稿，实际使用时报错；设备失败保留能力及错误，迟到结果丢弃。 |
| LCP26 | sections/ExtraArguments.vue、shared/extraArguments.ts、fork/prepareLaunch.ts | 分词兼容引号路径、JSON、重复及多值，规范短别名和正反开关，拒绝与表单冲突、模型来源、认证、监听、路由及日志覆盖。额外投影、模板和 draft 同样核对依赖。继承 EnvSync，列非秘密 LLAMA_ARG_*、MTMD_* 来源，阻止隐式模型、辅助依赖或纯文本冲突。执行以 argv 为准，不执行显示命令。 |
| LCP27 | settings/CommandPreview.vue、launchController.preview | 300ms 防抖、离页清定时器，按输入及运行时快照核对回包，问题自动展开。预览和本次运行分离，核对 POSIX 命令、cwd、argv 详情、环境来源、复制、错误与未验证告警。无实际运行记录不能显示成已生效。 |
| LCP28 | launchController.apply、ModuleMutationGate、controller.withLaunchInput | 同种同键共用在途结果，竞争变更拒绝，unknown 阻止新变更。不可变快照先预检再保存，通用 start 或 restart，启动参数限定 bin，完成清覆盖。预检失败不停止旧服务，保存失败不启动，停失败不续启。已保存而应用失败显示 partial，状态复核失败为 unknown。成功不另查配置标识。 |
| LCP29 | Index.vue、controller.switchModel | 运行中换主模型先确认，取消无作用。刷新旧状态、必要时建目标配置、有运行时先预检，运行时停成功才持久化新选择再按快照启动。失败尝试恢复旧选择，仅已停旧服且确认现已停止并有旧快照时恢复一次，合并恢复错误。 |
| LCP30 | fork/LlamaCpp/index.ts、fork/config.ts、宿主服务监管 | 启动重验输入，受管 cwd、env、argv、llama-server.pid 和敏感日志。/health 以文件密钥鉴权，单次 1500ms、间隔 500ms、总预算 60 秒，2xx 才发布成功。失败收自有进程，清理错误不能宣称已停。停止确认退出再清 PID、活动状态和通知。历史进程列表快照不能证明退出。 |
| LCP31 | fork/observation.ts、getLaunchState、launchController.restoreLastSuccess | 成功后内存记录已知启动、依赖和上次成功。通配地址转回环观察 /props 后备 /v1/models，单次 1500ms、总 5 秒，数组、布尔对象、vision 转 image 和 architecture.input_modalities。401、超时仅提示未知，迟到不污染新进程。区分 stopped、unknown、running-known、running-unknown。确认已停且同 bin，展示旧命令经确认重验后恢复，不写正式配置。 |
| LCP32 | render/logs/Index.vue、fork/LlamaCpp/index.ts | 公共 Log 与工具栏，卡头 stdout、stderr 单选。按版本去空格的启动日志，优先已存在 stderr，再首个存在项、首项或空。切版本清旧、卸载递增代次，晚到列表不覆盖当前，验证跟随、清空和错误。 |

## 核查依据与移植处置

- REUSE 原版组件层次和按键、状态顺序。对照共享 ServiceManager、VersionManager、Log、AppModuleSetup、ServiceSwitch、Ollama 的 ModelSize 和 Element Plus 语言上下文。取原版同数据中英文、明暗、常规尺寸及有效最小宽 800 的服务弹层、运行时行、模型树、进度、设置草稿与日志证据，后审复拍并核焦点、输入法、回车、取消、重新进入及主题。尚无本次截图结果。
- ADAPT 以 Rust 接受可信插件请求、执行文件与网络操作、持久化和监管，跨页操作归模块。保留缓存和并行边界，版本探测以命中次数及改动失效验证。真实测试仅隔离数据、回环和临时凭据。分别留官方运行包、有效小 GGUF 启动、模型切换、失败回收、注销和重开证据。假进程只验证故障分支。
- 现存 `tests/*.test.ts` 16 文件，grep 到 72 个顶层 test 声明。运行时看 runtime-install，目录看 catalogue、download、files、modelPaths，设置看 profiles、settings、storage、vue，启动看 advanced、arguments、capabilities、controller、fork、launch、observation。宿主 `scripts/renderer-operation-boundaries-test.ts` 577–616 要求模块持有请求、运行时逐目标进度、目录合并、终态解绑、启动克隆与代次，运行时页、主页及指定设置页无直连 IPC。模型页另直接请求 Ollama 的 pcReport，并于卸载解绑，需保留硬件数据消费和迟到保护。
- 历史用 `git log -- plugins/llamacpp`、`git log --all -S` 跟踪 cancelModelDownload、catalogueFlight、runtimeMutations、b10545、V2 键及 observeRuntime。结合 050f5077、d14bb457 运行时，9827c6a9、dab5512f、d97eb9db 模型选择和生命周期，2dbdbe13、bd24cddc、c15a9af3 页面及下载，d2656b08、13e9222c 冷帮助，e1c1e24a 设备名，735c8518、4df3fe1c、be084cfc、edb77cf9 分模型配置及目录，76857069、95d534ba 目录竞态、同尺寸替换和路径修复核对。
- 885e2c2b 删除的专项脚本最后在 043533fa，按 `git show 043533fa:scripts/llamacpp-plugin-contract-test.ts` 核静态分页、拒越界、重复操作、代理、下载、取消、缓存、健康超时、停止及安全提示。另查同前缀 fork-affinity-test.ts 取消同一 worker、runtime-probe-test.ts 非零或信号退出保旧包、诊断保尾且少于 65000 字符。windows-extract-test.ts 限 Windows。旧 testFirstDownloadSelectsModelAndDeleteMovesSelection 的首次下载自动选择与当前 V2 不符，依 LCP13、19 处理；旧停止辅助函数的时序按当前 Base 退出确认继承。
- 尚待主清单逐项交换与复核，未宣称前审通过。未实测原版或 Rust。

## 交换后复核

2026-12-16，llama_pre 复读[主清单](../modules/llamacpp-plugin.md)和原版固定提交，核实主清单直接引用本表。用正则展开七个区间与上述 ID 对照，LCP01–32 顺序相同、各覆盖一次。主清单和本表共同作为验收依据。初审后的三处歧义已核实修改。

- LCP07 按 controller.beginRuntimeOperation、fork 的 runtimeMutations 与 043533fa 的 testControllerRejectsDuplicateRuntimeInstall，跨页共享进度，同目标重复安装拒绝，异目标安装并行，刷新排队。卸载经 ModuleMutationGate，同种同键的在途复用只适用于该门控的操作。
- LCP21 明确为私有 API 密钥文件。ServiceSettings.saveKey 先写文件并更新草稿，随后保存服务配置才持久化文件路径。测试只用临时生成值。
- LCP30 保留原版带密钥的非回环监听。原版观察将通配地址映射到回环，健康检查原先直接用配置地址。主清单将通配地址的本机检查统一映射为回环，属 ADAPT，保留用户监听配置。隔离测试仅在回环启动。
- LCP13、19 依 V2 当前入口裁决旧版首下载选择冲突。LCP28 的保存后应用失败保留保存结果；LCP29 的一次恢复仅限模型切换满足条件，LCP31 手动恢复须先确认。

**独立前审通过。** 此结论取代交换前的待复核状态。产品实现、原版及迁移后实窗、真实 macOS 结果和独立后审另验。
