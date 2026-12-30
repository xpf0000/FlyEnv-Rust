# module.flutter独立前审

review_special 已从[固定原版](special-original.md)独立提取行为并[核对起点及实施边界](special-scope.md)。本表登记待验证的正反向断言，实施后的系统结果另行核验。

### FLT1

- FLT1.mac.forward 正向。从主窗展开侧栏，核图标墨迹、排序和全部页签，逐页返回。
- FLT1.mac.reverse 反向。切语言和主题，800、常宽、宽屏、侧栏折叠状态核默认项，默认 General，项目菜单不叠加通用编辑。

PARITY {"target":"module.flutter","behavior":"FLT1","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","LIFECYCLE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Flutter/Index.vue","expected":"Flutter 语言组 20，使用 flutter.svg 侧栏，按 General、项目、服务、版本、Android 排列。","scope":"Flutter 正式入口的侧栏、初次页签及操作入口","forward":"FLT1.mac.forward","reverse":"FLT1.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818","src/app/Composition.ts":"3a4b6a82c05a0557e34ed31fc3edd2158d60ae0b755c97dd42e941ba6a56de80","src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932"}}

### flutter.runtime-installations

- flutter.runtime-installations.mac.forward 正向。置两份相同版本不同路径及坏路径，逐项打开、编辑备注与设置别名，重开核实实际目录与持久化。
- flutter.runtime-installations.mac.reverse 反向。点版本前后偏好原样，Esc 取消备注不写。空表无额外跳转，表内无运行按钮、配置、日志或 macOS 删除项。

PARITY {"target":"module.flutter","behavior":"flutter.runtime-installations","platform":"macos","reviewer":"review_special","categories":["UI","WORKFLOW","CONFIG","FILESYSTEM","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/ServiceManager/base.vue","expected":"首次进入已装页扫描，版本为文本，路径可开，应用环境高亮，备注、环境、别名和菜单随行工作。","scope":"Flutter 正式入口的安装表的行身份和动作","forward":"flutter.runtime-installations.mac.forward","reverse":"flutter.runtime-installations.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/components/LanguageProjects/Module.tsx":"6c98f793bbff95605358d95ce9700828d01a2532119faeadee9dfdc020e0066b","src/components/ServiceManager/CommandMenu.tsx":"4876e9191972cd644b60583c76171fed2776e0e58b46ce607d5504f78ee4dd38","src/components/ServiceManager/Commands.ts":"a439fde480b8929043ab55cb61fad749c86fd829939c644ad68796835aaedfcb","src/components/ServiceManager/Index.tsx":"668b9b09b8a12f1c64c41b55d87a44583df54f54fc367317ca54e6f60c8ae712","src/components/ServiceManager/Installations.ts":"9f6ba556c278f3be1e2a898328c2eb344c9a5be0ad6b8973529cbd61ef22d896","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932"}}

### FLT2

- FLT2.mac.forward 正向。多根以优先级探测，记录来源及路径，坏 JSON 转文本、空结果、替换 bin 后再扫。
- FLT2.mac.reverse 反向。无关联 PATH 不抢占有效 SDK，失败不强制安装、不修改外部环境。

PARITY {"target":"module.flutter","behavior":"FLT2","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","PROCESS","CACHE","FAILURE","PERFORMANCE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Flutter/index.ts","expected":"首选 PATH 的 flutter，再查 FLUTTER_ROOT、平台默认、自定义和受管目录，--version --machine 失败回退文本。","scope":"Flutter 正式入口的SDK 发现","forward":"FLT2.mac.forward","reverse":"FLT2.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/flutter_probe.rs":"646f075f2e44720f019afceb489b294b178e904e1d1b56e43c16f3339f7e7982","crates/modules/interpreters/src/lib.rs":"6bb5da7d915ac0130c2e958758584a08bdaa982214bf4d6fa8c3ce5962450818"}}

### FLT3

- FLT3.mac.forward 正向。冷开和显式刷新记录请求，切频道、缓存包重用与坏包恢复，核 bin、git 和卸载。
- FLT3.mac.reverse 反向。不使用 one-env 或一小时目录缓存，不暴露 dev 或其他架构，不误清其他频道的安装。

PARITY {"target":"module.flutter","behavior":"FLT3","platform":"macos","reviewer":"review_special","categories":["UI","NETWORK","FILESYSTEM","CACHE","FAILURE","PERFORMANCE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Flutter/index.ts","expected":"官方 Google Storage releases_macos.json，macOS 按架构筛 stable/beta，默认 stable，flutter/V/bin/flutter 解包后 git init。","scope":"Flutter 正式入口的Flutter Static 和频道","forward":"FLT3.mac.forward","reverse":"FLT3.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/flutter_probe.rs":"646f075f2e44720f019afceb489b294b178e904e1d1b56e43c16f3339f7e7982","src/components/VersionManager/Index.tsx":"972efb79102b1fad89849ae104a9ba57320ad407933150bc5f24683cedd2f4c9","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932"}}

### FLT4

- FLT4.mac.forward 正向。四路加入不同可控延迟，核重叠区间和先后可见结果，拷贝路径、报告。
- FLT4.mac.reverse 反向。挂住 SDK 不应延迟 doctor 首发，一路失败保留其他成功项，离页后无过期回填。

PARITY {"target":"module.flutter","behavior":"FLT4","platform":"macos","reviewer":"review_special","categories":["UI","PROCESS","LIFECYCLE","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Flutter/General.vue","expected":"General 首次 SDK、doctor -v、Android readiness、devices 并行，各自独立完成。状态卡和来源可查。","scope":"Flutter 正式入口的General 首次探测","forward":"FLT4.mac.forward","reverse":"FLT4.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/flutter_probe.rs":"646f075f2e44720f019afceb489b294b178e904e1d1b56e43c16f3339f7e7982","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932"}}

### flutter.general-commands

- flutter.general-commands.mac.forward 正向。逐项核 argv、cwd、stdout/stderr、长输出、复制、清空和成功后检查次数。
- flutter.general-commands.mac.reverse 反向。缺项目不启动，失败不重查 SDK 或全量已装，单次命令不额外执行其他操作。

PARITY {"target":"module.flutter","behavior":"flutter.general-commands","platform":"macos","reviewer":"review_special","categories":["UI","PROCESS","FILESYSTEM","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Flutter/index.ts","expected":"16 个命令按选择执行，项目型命令验证目录与 pubspec.yaml，升级或切频道成功重读 SDK。保留输出末 120000 字。","scope":"Flutter 正式入口的General 动作","forward":"flutter.general-commands.mac.forward","reverse":"flutter.general-commands.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/flutter_probe.rs":"646f075f2e44720f019afceb489b294b178e904e1d1b56e43c16f3339f7e7982","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932"}}

### FLT5

- FLT5.mac.forward 正向。分别模拟缺失、已就绪、失败和超时，核状态、设备列表、实际报告与重试。
- FLT5.mac.reverse 反向。一项失败不清空其他结果，超时后迟到结果不覆盖新请求。

PARITY {"target":"module.flutter","behavior":"FLT5","platform":"macos","reviewer":"review_special","categories":["UI","PROCESS","CACHE","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Flutter/AndroidToolchain.vue","expected":"Android SDK 相关七项、设备、doctor 独立读取，45s 界面超时，报告可复制，缺 SDK 有官方链接。","scope":"Flutter 正式入口的Android 检查","forward":"FLT5.mac.forward","reverse":"FLT5.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/flutter_probe.rs":"646f075f2e44720f019afceb489b294b178e904e1d1b56e43c16f3339f7e7982","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932"}}

### flutter.adb-device-actions

- flutter.adb-device-actions.mac.forward 正向。放置两个不同 adb，选设备、查看详情、断开和刷新，核命令、进程目标及重启。
- flutter.adb-device-actions.mac.reverse 反向。离线设备不会被误选，切目标不写全局文件，不影响其他进程。

PARITY {"target":"module.flutter","behavior":"flutter.adb-device-actions","platform":"macos","reviewer":"review_special","categories":["UI","PROCESS","CONFIG","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Flutter/android.ts","expected":"SDK 内 adb 优先，再用 PATH，devices -l 分类，设目标限本进程，支持断开、get-state 及 shell getprop。","scope":"Flutter 正式入口的设备管理","forward":"flutter.adb-device-actions.mac.forward","reverse":"flutter.adb-device-actions.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932"}}

### flutter.android-quick-actions

- flutter.android-quick-actions.mac.forward 正向。同一项目切设备和不选设备执行三项，记录真实 argv、cwd 与终态。
- flutter.android-quick-actions.mac.reverse 反向。缺 pubspec 不执行，apk 不自动追加 --debug，构建不带 -d。

PARITY {"target":"module.flutter","behavior":"flutter.android-quick-actions","platform":"macos","reviewer":"review_special","categories":["UI","PROCESS","FILESYSTEM","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Flutter/android.ts","expected":"快速 run、build apk、build appbundle 先验证项目与 pubspec，只有 run 可附 -d。","scope":"Flutter 正式入口的Android 快捷命令","forward":"flutter.android-quick-actions.mac.forward","reverse":"flutter.android-quick-actions.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932"}}

### flutter.android-shell-fix

- flutter.android-shell-fix.mac.forward 正向。私有 HOME，分别修 SDK、PATH、全部，重复运行，核之前内容、导出次数、部分缺目录和刷新。
- flutter.android-shell-fix.mac.reverse 反向。取消或 SDK 缺失无写入，不创建 .bashrc，不删原有设置或掩盖失败。

PARITY {"target":"module.flutter","behavior":"flutter.android-shell-fix","platform":"macos","reviewer":"review_special","categories":["FILESYSTEM","PROCESS","PERMISSION","CONFIG","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Flutter/android.ts","expected":"macOS 修复 SDK 变量及 platform-tools 路径只写 .zshrc，按需补齐、去重，部分失败后仍反馈并刷新。","scope":"Flutter 正式入口的Android 配置写入","forward":"flutter.android-shell-fix.mac.forward","reverse":"flutter.android-shell-fix.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","src/modules/Flutter/Module.tsx":"fd139b98823b7034d36322d241a81af79701f7c6368b4a47847ebb1710b9c932"}}

### FLT6

- FLT6.mac.forward 正向。核五种模板、名称清洗、目录、org、所选 SDK、执行顺序，成功置顶登记并更新环境，下次重开可见。
- FLT6.mac.reverse 反向。重名和父目录无效不启动，未勾选不登记，后续失败不删除已创建目录。

PARITY {"target":"module.flutter","behavior":"FLT6","platform":"macos","reviewer":"review_special","categories":["UI","PROCESS","FILESYSTEM","LIFECYCLE","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Flutter/CreateProject.vue","expected":"项目页可建 app/package/plugin/module/skeleton，默认 com.example、自动 SDK、登记和检查过期，先建再应用配置。","scope":"Flutter 正式入口的Flutter 项目创建","forward":"FLT6.mac.forward","reverse":"FLT6.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/flutter_files.rs":"ee1c64641714145e77436ee647c8ccddd7a47d264243f41a947cbdd44dc25120","crates/modules/interpreters/src/flutter_project.rs":"42df2581eb46198fd3f6f83504768b3dc50240d9742bc865a105f84661cd39db","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27","src/modules/Flutter/ProjectState.ts":"ee3fe1ed09de412eb9aeb068907055ac11782a4e0969bdd7556a69e2b568bb30"}}

### flutter.edit-project

- flutter.edit-project.mac.forward 正向。带绑定 SDK 的项目打开、刷新依赖、预览 JSON、保存和重开，核目录环境及绑定。
- flutter.edit-project.mac.reverse 反向。取消不写文件，不按全局目录错写；过期检查失败不清空已读内容。

PARITY {"target":"module.flutter","behavior":"flutter.edit-project","platform":"macos","reviewer":"review_special","categories":["UI","FILESYSTEM","CONFIG","WORKFLOW","DATA","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/Flutter/EditProject.vue","expected":"仅专属编辑，默认自动 SDK，读取 pubspec、Gradle KTS 优先、iOS 和 Web，检查过期失败不阻塞编辑，成功同步项目。","scope":"Flutter 正式入口的Flutter 专属编辑","forward":"flutter.edit-project.mac.forward","reverse":"flutter.edit-project.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/modules/interpreters/src/flutter_files.rs":"ee1c64641714145e77436ee647c8ccddd7a47d264243f41a947cbdd44dc25120","crates/modules/interpreters/src/flutter_project.rs":"42df2581eb46198fd3f6f83504768b3dc50240d9742bc865a105f84661cd39db","src/components/LanguageProjects/ProjectStore.ts":"8f22366e18f489e9945dba58fad1ace36f89a58219f7b05d342aa955689b2e27","src/modules/Flutter/ProjectState.ts":"ee3fe1ed09de412eb9aeb068907055ac11782a4e0969bdd7556a69e2b568bb30"}}

### flutter.pub-search

- flutter.pub-search.mac.forward 正向。受控请求记录搜索词、并发、详情失败、重复包、版本回退及移除。
- flutter.pub-search.mac.reverse 反向。空输入不发请求，切换页面后不回填旧查询，失败不破坏已选项。

PARITY {"target":"module.flutter","behavior":"flutter.pub-search","platform":"macos","reviewer":"review_special","categories":["UI","NETWORK","DEPENDENCY","PERFORMANCE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Flutter/project.ts","expected":"非空查询访问 pub.dev，前 25 个包并行详情，单条失败保留名字，按名称和 dev 区别选择，版本取前 80。","scope":"Flutter 正式入口的pub.dev 搜索与依赖选择","forward":"flutter.pub-search.mac.forward","reverse":"flutter.pub-search.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"crates/modules/interpreters/src/flutter_project.rs":"42df2581eb46198fd3f6f83504768b3dc50240d9742bc865a105f84661cd39db","src/modules/Flutter/ProjectState.ts":"ee3fe1ed09de412eb9aeb068907055ac11782a4e0969bdd7556a69e2b568bb30"}}

### flutter.project-files

- flutter.project-files.mac.forward 正向。六平台源文件各带标记，检查相对图标路径、KTS 优先、三个 Android Manifest、Firebase 目标和 Linux 图标警告。
- flutter.project-files.mac.reverse 反向。对含复杂依赖、无关字段、缺文件和链接的项目验证保护，逐项报告，不能误写其他项目。

PARITY {"target":"module.flutter","behavior":"flutter.project-files","platform":"macos","reviewer":"review_special","categories":["DATA","FILESYSTEM","CONFIG","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Flutter/project.ts","expected":"配置依赖和图标，保留 flutter，图标插件 ^0.14.4，调整 Android 标识和源码、Apple 工程、Web manifest 及各平台 Firebase。","scope":"Flutter 正式入口的Flutter 配置和平台文件","forward":"flutter.project-files.mac.forward","reverse":"flutter.project-files.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/modules/interpreters/src/flutter_files.rs":"ee1c64641714145e77436ee647c8ccddd7a47d264243f41a947cbdd44dc25120","crates/modules/interpreters/src/flutter_project.rs":"42df2581eb46198fd3f6f83504768b3dc50240d9742bc865a105f84661cd39db"}}

### flutter.post-write-commands

- flutter.post-write-commands.mac.forward 正向。空选择的自带依赖模板、删空依赖、单图标、仅 Linux 图标、勾选过期分别记录实际命令。
- flutter.post-write-commands.mac.reverse 反向。失败的 pub get 不阻断生成及过期检查，空选择不附加 pub get，保留已写文件与已有数据保护。

PARITY {"target":"module.flutter","behavior":"flutter.post-write-commands","platform":"macos","reviewer":"review_special","categories":["PROCESS","DEPENDENCY","NETWORK","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Flutter/project.ts","expected":"仅提交命名依赖或图标才 pub get，有图标再生成，勾选才查 outdated；各命令独立警告不回滚写入。","scope":"Flutter 正式入口的Flutter 写入后的外部命令","forward":"flutter.post-write-commands.mac.forward","reverse":"flutter.post-write-commands.mac.reverse","start":"a8715b64e8bbe9b2e6c9ee9defabbe160453200d","dirty":{"AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","crates/modules/interpreters/src/flutter_files.rs":"ee1c64641714145e77436ee647c8ccddd7a47d264243f41a947cbdd44dc25120","crates/modules/interpreters/src/flutter_project.rs":"42df2581eb46198fd3f6f83504768b3dc50240d9742bc865a105f84661cd39db","src/modules/Flutter/ProjectState.ts":"ee3fe1ed09de412eb9aeb068907055ac11782a4e0969bdd7556a69e2b568bb30"}}
