# 语言和运行时公共行为独立前审

review_shared 已从[固定原版](shared-original.md)独立提取行为并[核对起点及实施边界](shared-scope.md)。涉及的补充审查以[补查结论](shared-supplement.md)为准。本表登记待验证的正反向断言，实施后的系统结果另行核验。

### language.project-shell

起点观察。shell/mod.rs、shell/profile.rs 与 Environment.ts 已有确认、失效复核和冲突保护。与原版静默许可差异保留。项目目录行为须与服务页 PATH 的双 profile 区分。

- language.project-shell.mac.forward 正向。隔离 HOME 下两语言给目录授权，核允许列表和 .zshrc。新 shell 进入、离开、重返时检查 PATH，重复操作只留一份 source。
- language.project-shell.mac.reverse 反向。拒绝或中途失败不扩大目录许可，兄弟和子目录不自动授权。既有授权和无关 profile 行保留，项目授权不额外改 .bashrc。

PARITY {"target":"module.node","behavior":"language.project-shell","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","FILESYSTEM","CONFIG","PERMISSION","LIFECYCLE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Tool/init.ts","expected":"项目目录许可跨语言同步。macOS 在 .zshrc 幂等安装 shell 钩子，仅精确命中已许可目录时加载环境。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"language.project-shell.mac.forward","reverse":"language.project-shell.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/environment.rs":"721ef09ac386ffbd22049b3a28c5988c05297fd9f2f1c205c8fad777cad440b4","crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/shell/mod.rs":"2b9852238bdf352c2213fc745c50d458d6932b3676e8332a96713376df24b3d0","src/components/LanguageProjects/Environment.ts":"751e31dda34a7b6fd7e580cb2fa8a0a7759bbe06dde3cc5a0f5df0234fffb066","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.project-registration

起点观察。ProjectStore.ts 有共享读取和快照，mod.rs 按私有 projects.json、revision 和 ID 处理。需核旧注册形态、重开和目录许可。

- node.project-registration.mac.forward 正向。旧记录缺 ID、缺服务标记并含运行态，加载后核 ID、顺序和真实 PID。新增登记两项，退出重开，再删除选中项。
- node.project-registration.mac.reverse 反向。读失败后能重试。未确认、停失败、过期写不删除登记或源目录。过滤与同目录两 ID 不删错，未获许可无额外 shell 信任。

PARITY {"target":"module.node","behavior":"node.project-registration","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","DATA","FILESYSTEM","CACHE","FAILURE","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/Project.ts","expected":"初次还原与并发读取合并，旧数据缺 ID 补齐并清除虚假运行态。新增准备环境后插首行。失败可重试，删除前先停项目。","scope":"module.node 正式窗口，Node 登记、旧记录、并发读取与删除","forward":"node.project-registration.mac.forward","reverse":"node.project-registration.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/modules/node/src/lib.rs":"727666c5707ce4583896e2cdd771283356fd33a3b5e86c201f1df49ffdf2db7b","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.project-foreground

起点观察。run.rs、ProcessRuns.ts、ProjectRuns.ts 分管进程和窗口状态。旧请求短路与原版共享结果不完全相同，要验证请求次数与最后状态。

- node.project-foreground.mac.forward 正向。绑定路径含空格的 Node，两次并发启动、立即停止和重启，记录 PID、cwd、版本、stdout/stderr、退出及行和侧栏联动。
- node.project-foreground.mac.reverse 反向。启动失败不显示运行。停止失败保留身份和重试入口，迟到结束不覆盖下一世代，非服务无副作用。

PARITY {"target":"module.node","behavior":"node.project-foreground","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","PROCESS","LIFECYCLE","FILESYSTEM","FAILURE","DEPENDENCY"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/LanguageProject/index.ts","expected":"Node 前台服务以工作目录、选中运行时及命令或文件启动，输出分流。重复请求只有一次启动，停止等待在途启动，重启以停止成功为条件。","scope":"module.node 正式窗口，Node 普通项目运行与终止","forward":"node.project-foreground.mac.forward","reverse":"node.project-foreground.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/node/src/lib.rs":"727666c5707ce4583896e2cdd771283356fd33a3b5e86c201f1df49ffdf2db7b","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.project-documents

起点观察。ProjectFiles.tsx:12–22,50–75 显示 accessLog 与额外路径标题。Log/index.tsx 有清空确认，属已有数据保护。ProjectDocuments.ts 按 generation 绑定。

- node.project-documents.mac.forward 正向。追加、轮换和截断 stdout/stderr 以及两个自定义日志，核默认、顺序、实时刷新和定位。授权后只清选定文件，关窗后监听回收。
- node.project-documents.mac.reverse 反向。缺失禁用，拒绝确认不写，Unix 清空失败报错。迟到读取不覆盖新选项，不出现与原版无关的路径栏或服务配置操作。

PARITY {"target":"module.node","behavior":"node.project-documents","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","FILESYSTEM","LIFECYCLE","DATA","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/LogViewer.vue","expected":"项目日志为 75% 无标题抽屉，顺序为日志、错误日志和自定义项。按当前文件跟踪，支持定位、刷新、清空。切换和关闭回收监听。","scope":"module.node 正式窗口，Node 日志抽屉，其他项目共用 ProjectFiles","forward":"node.project-documents.mac.forward","reverse":"node.project-documents.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/node/src/lib.rs":"727666c5707ce4583896e2cdd771283356fd33a3b5e86c201f1df49ffdf2db7b","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectFiles.tsx":"dee55d4c6d752e05021d06892cc86360aae18be912c3183084006421e1c0642c","src/components/LanguageProjects/lang.ts":"38e0b68225fe05251045a667a92d0fdfe7e3a3f2240e7a033c9aad11d5de5184","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### golang.bound-foreground-projects

起点观察。crates/modules/golang/src/lib.rs 的 verify 在缓存未命中时直接 scan。旧绑定失效需保留可执行身份复核，不把另一路径同版本当作已绑定项。

- golang.bound-foreground-projects.mac.forward 正向。两份不同目录的 Go 使用同名 go。冷启动两个已注册服务，逐项核实际执行文件、版本、cwd、环境、日志和停止回收。
- golang.bound-foreground-projects.mac.reverse 反向。坏路径或替换的绑定不回退为其他可执行文件，错误不抹除另一服务。未选版本时不强制安装或写全局 PATH。

PARITY {"target":"module.golang","behavior":"golang.bound-foreground-projects","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","PROCESS","LIFECYCLE","FILESYSTEM","DEPENDENCY","FAILURE","CACHE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/LanguageProject/index.ts","expected":"Go 项目可选择系统或指定安装。运行时按选定工具链和项目目录执行命令或文件，分开记录输出，停止当前服务。","scope":"module.golang 正式窗口，Go 绑定、前台执行和并发冷缓存","forward":"golang.bound-foreground-projects.mac.forward","reverse":"golang.bound-foreground-projects.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27"}}

### java.bound-foreground-projects

起点观察。crates/modules/java/src/lib.rs 的 verify 在缓存未命中时直接 scan。旧绑定失效需保留可执行身份复核，不把另一路径同版本当作已绑定项。

- java.bound-foreground-projects.mac.forward 正向。两份不同目录的 Java 使用同名 java。冷启动两个已注册服务，逐项核实际执行文件、版本、cwd、环境、日志和停止回收。
- java.bound-foreground-projects.mac.reverse 反向。坏路径或替换的绑定不回退为其他可执行文件，错误不抹除另一服务。未选版本时不强制安装或写全局 PATH。

PARITY {"target":"module.java","behavior":"java.bound-foreground-projects","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","PROCESS","LIFECYCLE","FILESYSTEM","DEPENDENCY","FAILURE","CACHE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/LanguageProject/index.ts","expected":"Java 项目可选择系统或指定安装。运行时按选定工具链和项目目录执行命令或文件，分开记录输出，停止当前服务。","scope":"module.java 正式窗口，Java 绑定、前台执行和并发冷缓存","forward":"java.bound-foreground-projects.mac.forward","reverse":"java.bound-foreground-projects.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","crates/platform/src/java.rs":"689870a4b9a887d447517f1e380746ab44963ecafe893bfc172b37c3ab14883c","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27"}}

### python.foreground-projects

起点观察。crates/modules/python/src/lib.rs 的 verify 在缓存未命中时直接 scan。旧绑定失效需保留可执行身份复核，不把另一路径同版本当作已绑定项。

- python.foreground-projects.mac.forward 正向。两份不同目录的 Python 使用同名 python。冷启动两个已注册服务，逐项核实际执行文件、版本、cwd、环境、日志和停止回收。
- python.foreground-projects.mac.reverse 反向。坏路径或替换的绑定不回退为其他可执行文件，错误不抹除另一服务。未选版本时不强制安装或写全局 PATH。

PARITY {"target":"module.python","behavior":"python.foreground-projects","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","PROCESS","LIFECYCLE","FILESYSTEM","DEPENDENCY","FAILURE","CACHE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/Project.ts","expected":"Python 项目可选择系统或指定安装。运行时按选定工具链和项目目录执行命令或文件，分开记录输出，停止当前服务。","scope":"module.python 正式窗口，Python 绑定、前台执行和并发冷缓存","forward":"python.foreground-projects.mac.forward","reverse":"python.foreground-projects.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/python/src/lib.rs":"b200175ad5840a34c8ecb55220ce5bd04eab3fd7ed1f742145c1b6d58572eeee","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27"}}

### node.project-config-files

起点观察。ProjectFiles.tsx:50–75 增加标题。Conf/index.tsx 通用控制器需限制默认探测和附加操作。保留外部文件授权、冲突和脏稿确认。

- node.project-config-files.mac.forward 正向。两个文件不同后缀并加缺失项，核单选顺序、工具条、快捷键、写入字节、自选 5 MiB 边界、撤销和状态。检查实际文件内容，原版导入后基准替换的同值跳过要记录。
- node.project-config-files.mac.reverse 反向。缺文件禁用，取消或超限不写。默认按钮不能触发新增读写请求。切换和迟到读取不覆盖别项，授权外、外部改动或链接不覆盖。

PARITY {"target":"module.node","behavior":"node.project-config-files","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","CONFIG","FILESYSTEM","PERMISSION","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/ConfigViewer.vue","expected":"配置为 75% 无标题右抽屉，按名称单选首项。原文编辑，定位、保存、自选加载、另存、禁用默认恢复。修改圆点和 Cmd+S。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"node.project-config-files.mac.forward","reverse":"node.project-config-files.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/Conf/index.tsx":"540b3473cedf3d423e36bc2393768495c3eea012167faad0f15bff6367d2f372","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectFiles.tsx":"dee55d4c6d752e05021d06892cc86360aae18be912c3183084006421e1c0642c","src/components/LanguageProjects/lang.ts":"38e0b68225fe05251045a667a92d0fdfe7e3a3f2240e7a033c9aad11d5de5184","src/core/Module/DocumentController.ts":"dda9f7841fe27e76a918530dd3ed2c8e6b780dc052c72f57f7b681255b92413e","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.project-environment-drawer

起点观察。ProjectFiles.tsx 在 macOS 未使用 Windows 分支的 compareWithImported 与 ps1 自选筛选。核原版传入扩展名、另存文件名及载入后的基准。

- node.project-environment-drawer.mac.forward 正向。以真实 .flyenv 核 75% 宽度、顶部路径和工具顺序，修改圆点、快捷保存、自选对话框筛选及最后字节。
- node.project-environment-drawer.mac.reverse 反向。缺文件与不可写路径不启用保存。取消、链接、外部替换不新增写入或默认请求。配置与日志不继承环境标题。

PARITY {"target":"module.node","behavior":"node.project-environment-drawer","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","FILESYSTEM","CONFIG","FAILURE","PERMISSION"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/config.vue","expected":"环境抽屉显示项目 .flyenv 路径与关闭导航，编辑原文，支持定位、保存、加载和另存。没有默认恢复。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"node.project-environment-drawer.mac.forward","reverse":"node.project-environment-drawer.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/environment.rs":"721ef09ac386ffbd22049b3a28c5988c05297fd9f2f1c205c8fad777cad440b4","src/components/Conf/index.tsx":"540b3473cedf3d423e36bc2393768495c3eea012167faad0f15bff6367d2f372","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/ProjectFiles.tsx":"dee55d4c6d752e05021d06892cc86360aae18be912c3183084006421e1c0642c","src/components/LanguageProjects/lang.ts":"38e0b68225fe05251045a667a92d0fdfe7e3a3f2240e7a033c9aad11d5de5184","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.project-interactive-sudo

起点观察。Module.tsx:175,226–237,265–280 与 ProjectRow.tsx:79–84 已有选项，普通语言和 Flutter 未接通。mod.rs:348–359 缺省 false，interpreters 的 RR/Swoole 单独启用部分。后台不得借派发绕过。

- node.project-interactive-sudo.mac.forward 正向。隔离终端验证行启动、正常重启、侧栏、明确交互启动组、运行中快编及完整编辑。记录终端次数、清理、cwd、参数和托管状态，检查普通非 sudo 项不走该通道。
- node.project-interactive-sudo.mac.reverse 反向。后台启动、自动恢复、非交互启动组一律无授权和终端。用户拒绝、超时与终端未返回 PID 不显示运行，不重试派发或落盘敏感参数。

PARITY {"target":"module.node","behavior":"node.project-interactive-sudo","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","PROCESS","PERMISSION","LIFECYCLE","PLATFORM","FAILURE","FILESYSTEM"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/ProjectItem.ts","expected":"Unix sudo 启动只在交互请求中通过可见终端完成，行、侧栏与手动启动组区分通知和交互。无 PID 仅提示派发。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"node.project-interactive-sudo.mac.forward","reverse":"node.project-interactive-sudo.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","crates/modules/js-runtime/src/lib.rs":"d517a5de3ea64ecdbc136ee900a8c19df02f568e71a0efb2f63863db9acc311d","crates/modules/node/src/lib.rs":"727666c5707ce4583896e2cdd771283356fd33a3b5e86c201f1df49ffdf2db7b","crates/modules/python/src/lib.rs":"b200175ad5840a34c8ecb55220ce5bd04eab3fd7ed1f742145c1b6d58572eeee","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/Projects.tsx":"eecac010acc85b0d29f74a844234911f15f6d3617d2ccbdc96bbb83ea530b0b1","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.project-pid-file

起点观察。run.rs:388–429 的 project_pid_file 缺省关闭。run/pid_file.rs、run/terminal_pid.rs 可复用归属和外部文件保护。原版旧文件直接删除不可照搬。

- node.project-pid-file.mac.forward 正向。前台和可见终端分别验证延迟 PID、登记、状态、重启、停止、子进程退出和可重试的停止失败。核原版 20 次每次 500 ms 预期和清理。
- node.project-pid-file.mac.reverse 反向。缺失、超时、负值、复用 PID、替换文件、陌生进程、链接和不受管原文件不登记、不误杀、不删外部内容。失败后无遗留受管进程。

PARITY {"target":"module.node","behavior":"node.project-pid-file","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","PROCESS","LIFECYCLE","PERMISSION","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/LanguageProject/index.ts","expected":"配置 PID 文件的启动等待有效正 PID。运行和停止检查创建身份及子进程，确认退出后清状态，失败可重试。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"node.project-pid-file.mac.forward","reverse":"node.project-pid-file.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","crates/modules/js-runtime/src/lib.rs":"d517a5de3ea64ecdbc136ee900a8c19df02f568e71a0efb2f63863db9acc311d","crates/modules/node/src/lib.rs":"727666c5707ce4583896e2cdd771283356fd33a3b5e86c201f1df49ffdf2db7b","crates/modules/python/src/lib.rs":"b200175ad5840a34c8ecb55220ce5bd04eab3fd7ed1f742145c1b6d58572eeee","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.project-startup-identity

起点观察。Module.tsx 的 startupTargets 可在页面未加载时读取组项目，交互终端依赖受保护的 terminalRevision。需复查路由和真实目录。

- node.project-startup-identity.mac.forward 正向。冷启动前以两模块同路径和两个不同 ID 注册，分别操作手动组和自动组，核选中身份、各自状态和汇总。
- node.project-startup-identity.mac.reverse 反向。陈旧路径、改成非服务、删除后重建及不存在目录不得误运行。旧 revision 不重放终端，后台永不提权。

PARITY {"target":"module.node","behavior":"node.project-startup-identity","platform":"macos","reviewer":"review_shared","categories":["WORKFLOW","DATA","PROCESS","LIFECYCLE","FAILURE","PERMISSION"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/StartupGroup/class/StartupGroupRuntime.ts","expected":"启动组按模块、ID、路径、服务标记和目录存在性选择，交互与通知分开。单项失败不得阻断独立目标。","scope":"module.node 正式窗口，共享项目组件，另验 15 个项目入口及其特殊表单，排除 Gradle、PHP 和 PHP-FPM","forward":"node.project-startup-identity.mac.forward","reverse":"node.project-startup-identity.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/core/src/language_projects/mod.rs":"fc7482e6448b2da04bbbd18123669dab5bd2f6d1cc606c377e7f6020bcacd243","crates/core/src/language_projects/run.rs":"c23e86ab1966aef67f7a8a931f5e454bd28ed01eeb635ca70de4310488e5c87c","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/LanguageProjects/Wire.ts":"84aad2900ff73ac18144fabce7c58ef4f4440de13a5331912a20dd6b45e64254","src/core/Module/StartupTargets.ts":"2d9181516254f9b39bd9acbca8bc3eaae63ffcb1fa3b547b4b38a6e212344fbf","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### node.project-cold-runtime

起点观察。node:365、golang:339、java:248、python:269、js-runtime:161 的 verify 缺页后直接 scan。platform/src/scan.rs 的代际失效可能导致竞态。interpreters/src/discovery.rs:132–162 有锁后复核。

- node.project-cold-runtime.mac.forward 正向。清运行时内存缓存，对同一模块两个绑定项目并发启动，叠加一次正式服务页扫描。记录扫描次数、执行路径和两项最终 PID。分别覆盖五类 provider 及解释器对照。
- node.project-cold-runtime.mac.reverse 反向。不同目录、手动强刷、旧请求迟到不得共享错误结果。首轮失败再试可恢复，已验证身份不能降级，不能无限等待或全局串行无关模块。

PARITY {"target":"module.node","behavior":"node.project-cold-runtime","platform":"macos","reviewer":"review_shared","categories":["CACHE","DEPENDENCY","PERFORMANCE","PROCESS","WORKFLOW","FAILURE","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/core/Module/Module.ts","expected":"同一模块并发初始化及读取可共享扫描。两个绑定项目冷启动时不因相互发起扫描导致其中一个失效，失败后可以再试。","scope":"module.node 正式窗口，Node、Go、Java、Python、Bun、Deno 的绑定冷启动，另验 interpreters 现有路径","forward":"node.project-cold-runtime.mac.forward","reverse":"node.project-cold-runtime.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/golang/src/lib.rs":"a4cc9d7a91ddd41a073fc99d4d953788b14d7e31a1c1ef8ed1b7f05d2c23cc14","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","crates/modules/java/src/lib.rs":"cae59556a84bdd3d9e5dbd5c570ff36914ccedf52eb737b8c4ac008e85166c2b","crates/modules/js-runtime/src/lib.rs":"d517a5de3ea64ecdbc136ee900a8c19df02f568e71a0efb2f63863db9acc311d","crates/modules/node/src/lib.rs":"727666c5707ce4583896e2cdd771283356fd33a3b5e86c201f1df49ffdf2db7b","crates/modules/python/src/lib.rs":"b200175ad5840a34c8ecb55220ce5bd04eab3fd7ed1f742145c1b6d58572eeee","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}

### language.runtime-table

起点观察。Module.tsx、Flutter、Gradle 只设 keepColumns。ServiceManager/Index.tsx:356 可用 versionLabelOnly，593–603 另有空表跳转。原版无 fixed 右栏。Java 原标题 JAVA。

- language.runtime-table.mac.forward 正向。核 16 页标题和列，正常、窄窗、折叠、主题与中英。打开有效路径。刷新空表、受管蓝色和坏行红色、悬浮报错、末行可达。
- language.runtime-table.mac.reverse 反向。点版本、空白或三点不持久化当前选择，无额外详情、重启、配置、日志、空表版本跳转。红行不能绕过未验证 bin 保护。

PARITY {"target":"module.node","behavior":"language.runtime-table","platform":"macos","reviewer":"review_shared","categories":["UI","WORKFLOW","DATA","CACHE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ServiceManager/base.vue","expected":"服务页列为版本 140、路径自适应、备注 140、环境 100、别名 120、操作 100。版本纯文本，路径打开目录。无服务启停或当前版本选择。","scope":"module.node 正式窗口，16 个语言服务页，覆盖共用入口和独立 Flutter、Gradle，排除 PHP 与 PHP-FPM","forward":"language.runtime-table.mac.forward","reverse":"language.runtime-table.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/ServiceManager/CommandMenu.tsx":"4876e9191972cd644b60583c76171fed2776e0e58b46ce607d5504f78ee4dd38","src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896","src/components/ServiceManager/Provider.ts":"2026222fcded92be85837b67ca2994a04c37d12143fe2fb614497a1b7bf724cc","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932","src/modules/Gradle/Module.tsx":"384408a04f96bb673fa76a7671b21b7b4aecc5b3807ac2f9469666a761def3d0","src/modules/Nodejs/Module.tsx":"98516c65ffbd7467574b68f0163e0fe8b36333dadfb3055c8122273904e46224"}}
