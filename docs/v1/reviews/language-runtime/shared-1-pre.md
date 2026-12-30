# 语言和运行时公共行为独立前审

review_shared 已从[固定原版](shared-original.md)独立提取行为并[核对起点及实施边界](shared-scope.md)。涉及的补充审查以[补查结论](shared-supplement.md)为准。本表登记待验证的正反向断言，实施后的系统结果另行核验。

### LPL1

起点观察。Projects.tsx、ProjectStore.ts 已有检索与表格。原版现有采样 53.195 表头和 49.195 行高与 ProjectRow.tsx 的 53/49.2 接近。跨页筛选与滚动需要实测。

- LPL1.mac.forward 正向。放三行含非服务，中英文、浅深、窄宽窗比对列序、链接 300、端口 100、版本 160、服务和操作各 110。输入前后空格、大小写、清空并切页返回。
- LPL1.mac.reverse 反向。只以端口命中应无结果。非服务无链接端口和启停，长表末行可操作。过滤后操作记录 ID，确认未改同目录其他行。

PARITY {"target":"module.node","behavior":"LPL1","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","DATA","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/index.vue","expected":"项目卡的搜索框清除后复原，按大小写匹配路径、备注和版本。七列依次为路径、链接、端口、版本、备注、服务、操作。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"LPL1.mac.forward","reverse":"LPL1.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### LPL2

起点观察。ProjectPorts.ts、ProjectLinks.tsx 已分输入和存储校验。开启链接时的旧成员复核和事件冒泡需窗口反例。

- LPL2.mac.forward 正向。主 3000、额外 3001 和 3002，分别点击并记录实际 URL。主端口坏、额外有效时只打开有效项。
- LPL2.mac.reverse 反向。损坏旧数据、重复、过期点击不启外链、不写文件。一次双击链接不进入快编。监听器与启动命令数不随额外端口增加。

PARITY {"target":"module.node","behavior":"LPL2","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","FAILURE","DATA"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/ports.ts","expected":"服务行有主链接和去重的额外链接。坏数据警告，不改存储。主链接与额外链接均指向本地回环地址。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"LPL2.mac.forward","reverse":"LPL2.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/components/LanguageProjects/Wire.ts":"84aad2900ff73ac18144fabce7c58ef4f4440de13a5331912a20dd6b45e64254","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### LPL3

起点观察。QuickProject.tsx 和 run.rs 有备注短路，RR 与 Swoole CLI 的 with_quick_environment 需在专属 provider 复核。停失败保护保留。

- LPL3.mac.forward 正向。同一 PID 改备注，比较无重启。随后改端口和绑定版本，分别验一次提交、一次重启和环境。另验 RR/Swoole 仅备注快编同步。
- LPL3.mac.reverse 反向。Esc、03000 等价、坏端口、重复附加端口不写不启。筛选及同路径两 ID 只更新所选行。停止失败不覆盖当前运行记录。

PARITY {"target":"module.node","behavior":"LPL3","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","FAILURE","DATA","PROCESS","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/index.vue","expected":"快编仅在端口或版本变化且原本运行时重启。仅备注不重启。版本变化与 RoadRunner、Swoole CLI 的快编重新同步环境。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"LPL3.mac.forward","reverse":"LPL3.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/environment.rs":"721ef09ac386ffbd22049b3a28c5988c05297fd9f2f1c205c8fad777cad440b4","crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### LPL4

起点观察。ProjectMenu.tsx、Projects.tsx 有模块扩展、排序和外点处理，待核悬停、位置和行状态。保留 .NET 额外 VSCode。

- LPL4.mac.forward 正向。Node 服务含配置与 package.json，对照 SH07 全序。Flutter 用专用编辑。拖动首尾，观察目标行高亮，点外一次持久化后重载。
- LPL4.mac.reverse 反向。单行不可排序。非服务不出现终端运行，无配置不出现配置入口，运行中终端运行禁用，未移动不写。

PARITY {"target":"module.node","behavior":"LPL4","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","DATA","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/sort.vue","expected":"悬停三点显示按项目类型有序的完整菜单。排序滑杆依全表逆序实时预览，外点关闭有变才保存。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"LPL4.mac.forward","reverse":"LPL4.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/actions.rs":"e31a2e18b3e7dc7996d3e19dd23511a7442ab46f87d0b42234344c3295cd7bce","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectMenu.tsx":"01d0fac8a1a304b114a892cf3ca7a1461f9cee85eeeb1e252a6b0422dc3ee976","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### LPL5

起点观察。ProjectRuns.ts:78–103 已去重并汇总，ProjectRow.tsx:79–84 未给普通语言项目开启交互 sudo。ProcessRuns.ts 的重复调用短路与迟到状态要实测。

- LPL5.mac.forward 正向。两服务同主端口、一服务仅附加端口冲突、一非服务。点击侧栏不导航，启动首项和另一主端口服务。停全部核 PID 及唯一汇总。核忙、加载、无项目提示。
- LPL5.mac.reverse 反向。部分失败不撤销已成功者。重复点击没有额外启动，停止失败不开始第二个 PID，迟到事件不覆盖新状态，后台不提权。

PARITY {"target":"module.node","behavior":"LPL5","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","FAILURE","LIFECYCLE","PROCESS","PERMISSION"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/ASide.vue","expected":"行启停与侧栏共享状态。忙时禁止重复动作，重启以停止成功为前提。侧栏按主端口首项启动、停止全部运行服务，单条汇总。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"LPL5.mac.forward","reverse":"LPL5.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### LPE1

起点观察。ProjectEditor.tsx、ProjectFields.tsx 已有抽屉。核返回、保存、长表输入焦点和 RR/Swoole、Flutter 专属分支。

- LPE1.mac.forward 正向。空表新增与行编辑各验一次，量抽屉宽度、页头、滚动底部和保存关闭。单次点击只提交一次。
- LPE1.mac.reverse 反向。编辑后点遮罩保留草稿，取消后未改登记或磁盘。提交失败保留可纠正内容。

PARITY {"target":"module.node","behavior":"LPE1","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/ProjectEdit.vue","expected":"普通项目右侧 550 宽编辑抽屉，标题栏返回和保存，内容独立滚动。遮罩不关，取消不保存。","scope":"module.node 正式窗口，采用通用编辑器的项目，Flutter、RoadRunner 与 Swoole CLI 专属入口单验","forward":"LPE1.mac.forward","reverse":"LPE1.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectEditor.tsx":"b4b1f3db3770125af93edcccbece81181a53e46f3d869841f06ebfb20f300150","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224","src/theme/tokens.json":"8c4c3b2a5c6752d35c6ad3d85251005f833c5a53f55b7cd865dbb1d4a277e5a1"}}

### LPE2

起点观察。RuntimeSelection.ts、ProjectEditor.tsx 已有系统入口与候选。核缺失绑定、相同版本不同路径及扫描失败后的选择。

- LPE2.mac.forward 正向。相同版本两个路径选择第二项，重开检查 binBin、binVersion、binPath，改回系统后重开确认。
- LPE2.mac.reverse 反向。无 bin、无版本、禁用或失败候选不得混入。切项目、取消、扫描超时不污染原绑定或全局选择。

PARITY {"target":"module.node","behavior":"LPE2","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","DEPENDENCY","DATA","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/ProjectEdit.vue","expected":"默认系统版本，可选有效、启用且有版本和可执行路径的项目运行时，保存绑定版本、根及可执行文件。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"LPE2.mac.forward","reverse":"LPE2.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectEditor.tsx":"b4b1f3db3770125af93edcccbece81181a53e46f3d869841f06ebfb20f300150","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27","src/components/LanguageProjects/Wire.ts":"84aad2900ff73ac18144fabce7c58ef4f4440de13a5331912a20dd6b45e64254","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224","src/theme/tokens.json":"8c4c3b2a5c6752d35c6ad3d85251005f833c5a53f55b7cd865dbb1d4a277e5a1"}}

### LPE3

起点观察。ProjectDraft.ts、ProjectFields.tsx 提供字段，但普通语言未连通 macOS sudo 执行。只匹配已获准的交互入口。

- LPE3.mac.forward 正向。新增切换命令与文件，选带空格路径检查回填和 sudo。切非服务后检查字段隐藏，仍可注册目录。
- LPE3.mac.reverse 反向。已有命令不被文件选择覆盖。取消选择、取消编辑不写。非服务无运行前提，不派发终端。

PARITY {"target":"module.node","behavior":"LPE3","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","CONFIG","PERMISSION"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/ProjectEdit.vue","expected":"新增默认服务、命令、非 sudo、主端口 3000、无环境。服务显示命令或文件及 Unix sudo。运行文件回填目录，命令为空才补相对文件名。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"LPE3.mac.forward","reverse":"LPE3.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectEditor.tsx":"b4b1f3db3770125af93edcccbece81181a53e46f3d869841f06ebfb20f300150","src/components/LanguageProjects/Wire.ts":"84aad2900ff73ac18144fabce7c58ef4f4440de13a5331912a20dd6b45e64254","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### LPE4

起点观察。ProjectPorts.ts、ProjectDraft.ts、Rust 登记双层校验。需核旧记录字段缺省和专属表单不显示项。

- LPE4.mac.forward 正向。输入 00080、65535，检查规范化。旧数据缺省保持缺省，清空已有列表后持久化空数组。
- LPE4.mac.reverse 反向。空白、小数、正负号、指数、十六进制、越界和重复均留编辑。损坏旧附加值不静默删除、不触发停止。

PARITY {"target":"module.node","behavior":"LPE4","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","DATA","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/ProjectEdit.vue","expected":"主端口和逐行附加端口限定 1 到 65535 十进制整数，不允许相互或自身重复。缺省值与显式清空分开。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"LPE4.mac.forward","reverse":"LPE4.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectEditor.tsx":"b4b1f3db3770125af93edcccbece81181a53e46f3d869841f06ebfb20f300150","src/components/LanguageProjects/Wire.ts":"84aad2900ff73ac18144fabce7c58ef4f4440de13a5331912a20dd6b45e64254","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### LPE5

起点观察。ProjectFileEntries.tsx 和 ProjectEditor.tsx 有相关控件。原 envFile 按目录选择却按文件读取，此缺陷单列，不推广到其他选择器。

- LPE5.mac.forward 正向。配置和日志各加两项后删除首项。选择环境、日志和 PID 路径并重开，检查绝对路径、原名与顺序。
- LPE5.mac.reverse 反向。取消选择不改，已有名称不覆盖。环境、日志、配置、PID 可缺省，表单不因缺省加新阻断。

PARITY {"target":"module.node","behavior":"LPE5","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","CONFIG","FILESYSTEM","DATA"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/ProjectEdit.vue","expected":"环境可无、指定文本或文件，配置与日志可按序增删。文件选择仅为空名补文件名，PID 路径可选。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"LPE5.mac.forward","reverse":"LPE5.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectEditor.tsx":"b4b1f3db3770125af93edcccbece81181a53e46f3d869841f06ebfb20f300150","src/components/LanguageProjects/Wire.ts":"84aad2900ff73ac18144fabce7c58ef4f4440de13a5331912a20dd6b45e64254","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### LPE6

起点观察。run.rs:326–382 对完整编辑仅备注也提前返回，且 launch_plan 用 check_launch(false,...) 拦截运行中 sudo 的编辑。保留停前合法性和 PID 归属复核。

- LPE6.mac.forward 正向。完整编辑已运行服务，分别仅改备注和改端口，核停止、提交、再启动次数。改非服务确认停止后不再启动。
- LPE6.mac.reverse 反向。候选失效不先停，停止失败不写，提交失败不重复授权，已提交后重启失败准确报告并保留新记录。快编备注对照 PID 不变。

PARITY {"target":"module.node","behavior":"LPE6","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","FAILURE","PROCESS","LIFECYCLE","PERMISSION","DATA"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/Project.ts","expected":"完整编辑对原来运行的服务先停，成功才替换、保存和按运行态重启。快编备注单独不重启。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"LPE6.mac.forward","reverse":"LPE6.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectEditor.tsx":"b4b1f3db3770125af93edcccbece81181a53e46f3d869841f06ebfb20f300150","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### language.project-rows

起点观察。actions.rs:159–204 通过系统 open 调起 bundle 或编码的 URL，核真实 cwd 和启动错误。原 IPCHandler.ts:423–470 优先拦截已知 IDE。

- language.project-rows.mac.forward 正向。带空格、引号、非 ASCII、井号和百分号的目录分别复制、打开、在终端读取 pwd。逐项核通用和语言扩展 IDE 目标与路径编码。
- language.project-rows.mac.reverse 反向。传其他模块 IDE、过期 revision、被替换目录时不打开，不执行路径内字符。复制和排序不启动项目或编辑文件。

PARITY {"target":"module.node","behavior":"language.project-rows","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","FILESYSTEM","PROCESS","PLATFORM"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/index.vue","expected":"行菜单能复制目录、打开 Finder、终端和适用 IDE。已知 IDE 使用固定 scheme 拼接 encodeURIComponent 路径。额外入口由语言注册决定。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"language.project-rows.mac.forward","reverse":"language.project-rows.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/actions.rs":"e31a2e18b3e7dc7996d3e19dd23511a7442ab46f87d0b42234344c3295cd7bce","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectMenu.tsx":"01d0fac8a1a304b114a892cf3ca7a1461f9cee85eeeb1e252a6b0422dc3ee976","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### language.project-editor

起点观察。ProjectDraft.ts、ProjectEditor.tsx 与模块 prepare 分支已拆开。需区分保存的表单校验和启动才需的执行条件。

- language.project-editor.mac.forward 正向。新增普通项目后编辑切换服务、运行方式、版本和环境，逐项重开比对。另检查 RR/Swoole、Flutter 的编辑入口。
- language.project-editor.mac.reverse 反向。非服务或未填写可选文件不因隐藏字段受阻。取消不写配置或环境。失效路径和缺命令留表单。

PARITY {"target":"module.node","behavior":"language.project-editor","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","FAILURE","DATA","FILESYSTEM","CONFIG"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/ProjectEdit.vue","expected":"普通编辑器按目录、服务模式及命令或文件、端口校验，保存完整快照。取消不改登记。专属编辑器仅对对应模块生效。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"language.project-editor.mac.forward","reverse":"language.project-editor.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/environment.rs":"721ef09ac386ffbd22049b3a28c5988c05297fd9f2f1c205c8fad777cad440b4","crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectEditor.tsx":"b4b1f3db3770125af93edcccbece81181a53e46f3d869841f06ebfb20f300150","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### language.project-license

起点观察。Projects.tsx、License.ts 和登记层已有授权约束，保留。不把列表筛选结果当总数。Flutter 检查两个入口。

- language.project-license.mac.forward 正向。未激活从两项新增到三项，检查锁、跳转和已有行仍可编辑。已有合法许可时核正常入口。
- language.project-license.mac.reverse 反向。将搜索结果筛成零行后仍锁。不得绕过登记复核、跨模块合计或因显示锁新增网络授权请求。

PARITY {"target":"module.node","behavior":"language.project-license","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","PERMISSION","DATA","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/index.vue","expected":"未激活且本模块已登记三项时项目页用锁替代添加及扩展操作，点击进入设置许可。新增逻辑复核总数。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"language.project-license.mac.forward","reverse":"language.project-license.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/application/src/composition.rs":"affffeda39cca3c11b83816dfbc8a5eb1c862f9dd140368bf4eb2238f64158a5","crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### language.project-environment

起点观察。environment.rs 与 Environment.ts 保留目录授权和写失败隔离。原版 Unix 写失败继续登记，不可让失败触发额外授权。同步 RR 配置端口另验。

- language.project-environment.mac.forward 正向。新建系统、改绑定、切回系统，逐次读字节、同 ID 行数和目录许可。RR、Swoole 快编另验。
- language.project-environment.mac.reverse 反向。相同目录两个 ID 互不覆盖。拒绝信任不得写 shell 授权。无权写入保留独立结果和准确提示，不覆盖外部文件或链接。

PARITY {"target":"module.node","behavior":"language.project-environment","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","FILESYSTEM","CONFIG","PERMISSION","DATA","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/Project.ts","expected":"项目环境按 ID 更新 .flyenv。系统版本可建空文件，绑定版本写入存在的根、bin、sbin。完整编辑和适用快编刷新，顺序先文件后目录许可。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"language.project-environment.mac.forward","reverse":"language.project-environment.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/environment.rs":"721ef09ac386ffbd22049b3a28c5988c05297fd9f2f1c205c8fad777cad440b4","crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","src/components/LanguageProjects/Environment.ts":"751e31dda34a7b6fd7e580cb2fa8a0a7759bbe06dde3cc5a0f5df0234fffb066","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectEditor.tsx":"b4b1f3db3770125af93edcccbece81181a53e46f3d869841f06ebfb20f300150","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### language.project-runtime-env

起点观察。run/variables.rs、run/terminal.rs 与 run.rs 使用受控启动器和独立环境，需实测与原版 shell 的 cwd、PATH、LANG、LC_ALL、引号和脚本执行等效性。

- language.project-runtime-env.mac.forward 正向。普通命令、文件和终端分别写出无敏感值的环境观察。含 export、嵌套等号和空格。Swoole 另验显式 PHPRC 与 CA 优先。
- language.project-runtime-env.mac.reverse 反向。环境文件缺失不自动升级权限、不暴露敏感内容。不同 ID 不串环境，不对用户脚本执行 chmod 0777 或 chown。

PARITY {"target":"module.node","behavior":"language.project-runtime-env","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","CONFIG","PROCESS","FILESYSTEM","FAILURE","PERMISSION"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/LanguageProject/index.ts","expected":"执行时解析指定文本或环境文件，保留值内等号，去首尾引号，不可读环境文件跳过。绑定时前置选中 bin 目录，工作目录为项目。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"language.project-runtime-env.mac.forward","reverse":"language.project-runtime-env.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","crates/modules/node/src/lib.rs":"727666c5707ce4583896e2cdd771283356fd33a3b5e86c201f1df49ffdf2db7b","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}
