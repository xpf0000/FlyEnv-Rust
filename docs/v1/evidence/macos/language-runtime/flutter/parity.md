# Flutter 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## FLT1

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Flutter/Index.vue)

PARITY module.flutter FLT1 FLT1.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 以 Flutter 侧栏进入，首项 General，再分别到项目、服务、版本、Android。800、1200、1480 宽窗口中保留五项和 flutter.svg 的轮廓。

PARITY module.flutter FLT1 FLT1.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 普通项目回到原记录，Android 快捷命令仍在独立页。项目没有被做成第一个默认页，Gradle 与 Rustup 均未出现在该导航。

## flutter.runtime-installations

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.flutter flutter.runtime-installations flutter.runtime-installations.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 已装 Flutter 的路径与文本版号同属一个条目。实窗识别两份 SDK 夹具，确认受管环境、取消备注后未提交，核对别名菜单。项目页另测绑定真实 SDK 和自动选择。

PARITY module.flutter flutter.runtime-installations flutter.runtime-installations.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无效输出留在诊断分组，无法写成有效的 SDK 选择。重开后仅替换的候选再次启动探测，失联首选不静默改绑。

## FLT2

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Flutter/index.ts)

PARITY module.flutter FLT2 FLT2.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 先取可用的 PATH 候选，SDK 根、额外扫描目录及受管目录补充查找。Flutter 3.50.4 在实际命令中复用绑定路径，机器输出与文本回退均有断言。

PARITY module.flutter FLT2 FLT2.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 模拟 SDK 被 doctor 锁定 16 秒仍能在 macOS 探测预算内回读。错误退出或无法解析的二进制不会成为可绑定 SDK。其他解释器不套用长超时。

## FLT3

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Flutter/index.ts)

PARITY module.flutter FLT3 FLT3.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Google 目录取得 277 个候选，按 macOS 架构和频道匹配真实路径，Stable 与 Beta 分开。3.41.9 从官方归档缓存解包、检测 bin/flutter、检查 git 初始化并卸载。

PARITY module.flutter FLT3 FLT3.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 错误架构、频道和 URL 不混入选择。命中本体缓存不再取第二份，初始化及文件发布必须经过受管检查。原版未规定必须提交额外摘要。

## FLT4

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Flutter/General.vue)

PARITY module.flutter FLT4 FLT4.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 启动 General 时依序派发 sdkInfo、doctor、androidReadiness、androidDevices。控制器挂起 SDK 请求，doctor 已显示 ready，真实窗口核对 SDK 和 doctor。

PARITY module.flutter FLT4 FLT4.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 失败项不会撤销已就绪的结果。新一次命令更新 SDK 后，迟到的旧探测不能把结果覆盖回旧版本。

## flutter.general-commands

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Flutter/index.ts)

PARITY module.flutter flutter.general-commands flutter.general-commands.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗执行 channel-list。隔离进程经正式接口核对全部 16 项的程序、参数、目录、非零退出和输出末 120000 字符。成功的 SDK 变更才重新读 SDK。

PARITY module.flutter flutter.general-commands flutter.general-commands.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 缺少项目或 pubspec 的项目命令不派发。普通命令和失败命令不额外更新 SDK，过长输出仅保留尾段。

## FLT5

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Flutter/AndroidToolchain.vue)

PARITY module.flutter FLT5 FLT5.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Android 实窗依次检查七行 readiness、设备表、doctor 原文及复制入口，实测最后一行 Gradle 仍在表格内，页面可滚至快捷操作输出。

PARITY module.flutter FLT5 FLT5.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无 ADB 的用例给出 ADB 缺省显示，缺少 SDK 时打开目录按钮禁用。45 秒超时只释放按钮，显式重试发新请求，过期结果不覆盖新报告。受控复制内容与多行原文一致。失败时其他结果仍可用。

## flutter.adb-device-actions

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Flutter/android.ts)

PARITY module.flutter flutter.adb-device-actions flutter.adb-device-actions.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 隔离 SDK 的 adb 记录 devices -l、断开、get-state 和 shell getprop 的参数。区分可用、离线和未授权设备，命令只向指定序列号发送。

PARITY module.flutter flutter.adb-device-actions flutter.adb-device-actions.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未选择目标时不伪造设备或写入系统配置。设备状态错误不改其他目标，SDK 中存在 adb 时不改用另一份 PATH 工具。

## flutter.android-quick-actions

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Flutter/android.ts)

PARITY module.flutter flutter.android-quick-actions flutter.android-quick-actions.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 经正式接口在无设备、设备一和设备二三种选择下各执行 run、build apk、build appbundle。隔离 SDK 记录 9 组真实参数与目录，只有 run 附选中目标。

PARITY module.flutter flutter.android-quick-actions flutter.android-quick-actions.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 两个构建命令均不附加运行设备参数。没有有效项目时不生成构建调用，报告复制和系统设置不作为构建前置步骤。

## flutter.android-shell-fix

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Flutter/android.ts)

PARITY module.flutter flutter.android-shell-fix flutter.android-shell-fix.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 临时 HOME 配合独立应用目录。按缺项添加 SDK 环境与 platform-tools，逐行回读 command-env/profiles/.zshrc，再次执行字节一致。HOME 下的 .zshrc 不存在。

PARITY module.flutter flutter.android-shell-fix flutter.android-shell-fix.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 不写旁边的 .bashrc 和宿主 .zshrc。某项失败后保留已完成的设置，重读诊断，未把部分完成报告成全部成功。

## FLT6

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Flutter/CreateProject.vue)

PARITY module.flutter FLT6 FLT6.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在真实 Flutter 创建窗口输入 Native-Demo，规范为 native_demo，经原生目录选择、选择 SDK 后生成 pubspec 和 lib/main.dart，再登记非服务项目。核对五种模板和默认组织。

PARITY module.flutter FLT6 FLT6.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 取消和已有目录不覆盖原项目。首扫尚未完成时可以先开抽屉，结果返回后仍能选 SDK，未因等待而丢失草稿。

## flutter.edit-project

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Flutter/EditProject.vue)

PARITY module.flutter flutter.edit-project flutter.edit-project.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 专用编辑器默认自动 SDK，读配置并请求 outdated。实窗改名 native_updated，绑定具体 SDK 后再恢复自动，项目 id、目录与非服务标志保持不变。

PARITY module.flutter flutter.edit-project flutter.edit-project.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 取消不写 pubspec。旧 revision 失败保留已写入的新版，旧读请求不能覆盖新选择。自动模式清空三个绑定字段。

## flutter.pub-search

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Flutter/project.ts)

PARITY module.flutter flutter.pub-search flutter.pub-search.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实际 pub.dev 搜索与版本回归通过。使用首 25 个搜索结果、每包首 80 个版本，普通依赖和 dev 依赖可分别选中同一包。

PARITY module.flutter flutter.pub-search flutter.pub-search.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 空查询与非法包路径不拼接到外部 URL。过期应答不覆盖后续检索。单个详情不可用时保留已得到的名称。

## flutter.project-files

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Flutter/project.ts)

PARITY module.flutter flutter.project-files flutter.project-files.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 配置读写覆盖 pubspec 依赖与图标、Gradle 及 Kotlin 或 Java 包路径、Apple 和 Web 工程、Firebase 文件。检查保留 Flutter SDK 项和图标包版本。

PARITY module.flutter flutter.project-files flutter.project-files.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 移除非 SDK 依赖不删除 Flutter。文件修订冲突与越界路径均不能覆盖外部文件，某平台图标不可写时可观察独立的警告。

## flutter.post-write-commands

[独立前审](../../../../reviews/language-runtime/flutter-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Flutter/project.ts)

PARITY module.flutter flutter.post-write-commands flutter.post-write-commands.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 项目配置测试中空依赖未出现离线 pub get 输出。加入命名依赖后出现 pub get 警告，勾选 outdated 仍读到 latest 2.0，图标配置单独执行生成。

PARITY module.flutter flutter.post-write-commands flutter.post-write-commands.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 命令失败不回滚项目文件，不丢失后续警告和检查结果。未提交依赖和图标时不增加 pub get，未勾选则不发起过期检查。

## flutter.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Flutter/Index.vue)

PARITY module.flutter flutter.project-file-bindings flutter.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Flutter 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.flutter flutter.project-file-bindings flutter.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Flutter 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。

## flutter.bound-project-commands

[独立前审](../../../../reviews/language-runtime/flutter-command-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/util/ServiceStart.ts)

PARITY module.flutter flutter.bound-project-commands flutter.bound-project-commands.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 3.50.4 的真实 Dart 脚本经 Flutter 项目页普通服务行启动、停止并重开，回读绑定 SDK 的 dart、工作目录、依赖和项目环境。

PARITY module.flutter flutter.bound-project-commands flutter.bound-project-commands.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 显式 dart 不再重写为 flutter，原先的 flutter 绑定校验和项目参数仍适用。另一路 Python 3.14 项目也能独立运行。
