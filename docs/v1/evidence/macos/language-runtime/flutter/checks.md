# Flutter 的 macOS 验收

[复现环境和证据说明](../README.md) · [parity](parity.md) · [公共探针](../../module.flutter-probes.json)

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Native 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加本轮工作区改动。

按正式入口执行 `python3 -B tests/ui/verify-language-runtime.py --module flutter --full --screenshots-dir "$OUT"`。专属实窗脚本如下，真实程序、受控响应、静态核对和跨模块共用的证据范围见复现说明。

[flutter](../../../../../../tests/ui/verify-flutter.py) · [flutter-project](../../../../../../tests/ui/verify-flutter-project.py) · [runtime-services](../../../../../../tests/ui/verify-runtime-services.py)

| 窗口状态 | 原版 | Native |
| --- | --- | --- |
| 1200-en-light-projects | [整窗](original-flutter-1200-en-light-projects.png) | [整窗](native-flutter-1200-en-light-projects.png) |
| 1200-en-light-service | [整窗](original-flutter-1200-en-light-service.png) | [整窗](native-flutter-1200-en-light-service.png) |
| 1200-en-light-sources | [整窗](original-flutter-1200-en-light-sources.png) | [整窗](native-flutter-1200-en-light-sources.png) |
| 1480-zh-light-projects | [整窗](original-flutter-1480-zh-light-projects.png) | [整窗](native-flutter-1480-zh-light-projects.png) |
| 800-zh-dark-projects | [整窗](original-flutter-800-zh-dark-projects.png) | [整窗](native-flutter-800-zh-dark-projects.png) |

[失联时的错误](error.png) · [项目配置](project-config.png) · [日志](project-log.png)

## 正式入口和共享场景

场景对应目标索引中的同名键。标为共用的用例复测同一条公共调用链，未将受控脚本计作对系统包管理器的真实写入。

| 断言 | 行为 | 核对结果 |
| --- | --- | --- |
| `core.entry` | FLT1 | Flutter　正式侧栏中打开模块，首项为 General。以 Flutter 侧栏进入，首项 General，再分别到项目、服务、版本、Android。800、1200、1480 宽窗口中保留五项和 flutter.svg 的轮廓。 |
| `core.failure` | flutter.runtime-installations | Flutter　扫描候选被移走后执行环境操作，未产生受管路径。恢复程序并重扫后，同一行可以设置环境。 |
| `core.scope` | FLT1 | Flutter　核查固定提交的 src/render/components/Flutter/Module.ts、实际渲染页和模块定义。隔离窗口使用受控版本输出，专属用例另核对Flutter 3.50.4 及同目录 Dart。 |
| `ui.frame` | FLT1 | Flutter　800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色均保留整窗。三组对应同一页签与空项目状态，折叠和展开后复测。 |
| `ui.controls` | flutter.edit-project | Flutter　编辑 path 依赖时开关两侧 prod 和 dev 同时可见。切换后高亮从左向右，取消后 pubspec 与登记内容不变。 |
| `ui.extras` | FLT1 | Flutter　按原版 1200pt 英文窗口核对模块及版本来源的可见次序为 General、Flutter Projects、Service、Version、Android、Static、Stable、Beta。未显示不适用的通用来源。 |
| `interaction.nested` | flutter.runtime-installations | Flutter　服务表打开备注编辑，输入 do not persist 后 Esc 取消，偏好逐字节不变。再开目录选择层关闭及返回，折叠侧栏后仍可操作同一行。 |
| `files.write` | flutter.project-file-bindings | Flutter　经 AppKit 导出配置及环境至原目录和另一私有目录，回读 apache-custom.ini、apache-custom.ps1。原目标与导入文件分别检查字节。 |
| `files.collision` | flutter.project-file-bindings | Flutter　先拒绝同名替换再确认，分别读回旧文件和导出值，重复取消及并发更新均未覆盖原件。Flutter 取消清空时仍读到 project 0 audit.log。 |
| `panels.native` | flutter.project-file-bindings | Flutter　限定隔离进程的打开和保存面板连续取消，显示隐藏项并导入 Runtime-Input.ini，另存后重开核对目录。Finder 实际定位由 Node 共享面板单独实测。 |
| `service.direct` | flutter.bound-project-commands | Flutter　通过正式项目行或主开关启动，先读工作目录、标志和进程，再停并复开。3.50.4 的真实 Dart 脚本经 Flutter 项目页普通服务行启动、停止并重开，回读绑定 SDK 的 dart、工作目录、依赖和项目环境。 |
| `service.transition` | flutter.bound-project-commands | Flutter　同一操作进行中不可重复派发，其他项目独立。共用服务控制器核对停失败与迟到结果。启动组失效项跳过后，实际监听者和结束状态分别核对。 |
| `service.consumers` | flutter.bound-project-commands | Flutter　窗口隐藏后从托盘选择对应项目，监听响应与进程目录一致。具名组使用同一 ID 和各自路径，分批验证停止及三种失效成员，退出后 PID 和端口回收。 |
| `messages.error` | flutter.runtime-installations | Flutter　执行文件失联时只出现一条 notice-error，旧 message-error 为零。顶部距窗 16pt，横向中心误差小于 1.5pt，中英文内容分别核对。 |
| `messages.lifetime` | flutter.runtime-installations | Flutter　英文操作失败手动关闭，中文操作失败等待自动消失。再等 450ms 没有重复提示，恢复后再次操作生效。 |
| `installations.first` | flutter.runtime-installations | Flutter　1200pt 窗口使用没有预选项的目录，首次检查前没有点击版本行。另验 800pt 的有效首选和 1480pt 的已失联首选，显示回退不改原偏好。 |
| `installations.coexist` | FLT2 | Flutter　两份可用程序按 2.10.0 和 2.9.1 枚举，结合实机程序区分可发现、可执行及正在运行。先取可用的 PATH 候选，SDK 根、额外扫描目录及受管目录补充查找。Flutter 3.50.4 在实际命令中复用绑定路径，机器输出与文本回退均有断言。 |
| `installations.path` | flutter.runtime-installations | Flutter　实际链接在隔离数据根 command-env/env/flutter 存在。移走程序时点击不写，恢复并刷新后才成功。登录 Shell 和别名参数另见共用环境测试。 |
| `installations.rows` | flutter.runtime-installations | Flutter　同状态服务页依次核对版本、路径、备注、环境、别名和行操作，首行与末行和表头对齐。专属反例为无效输出留在诊断分组，无法写成有效的 SDK 选择。重开后仅替换的候选再次启动探测，失联首选不静默改绑。 |
| `versions.catalog` | FLT3 | Flutter　版本页首次进入核对默认来源，切换后只更新目标控制器。Google 目录取得 277 个候选，按 macOS 架构和频道匹配真实路径，Stable 与 Beta 分开。3.41.9 从官方归档缓存解包、检测 bin/flutter、检查 git 初始化并卸载。 |
| `versions.change` | FLT3 | Flutter　安装、停止或确认移除后核对实际行和剩余文件。Google 目录取得 277 个候选，按 macOS 架构和频道匹配真实路径，Stable 与 Beta 分开。3.41.9 从官方归档缓存解包、检测 bin/flutter、检查 git 初始化并卸载。错误架构、频道和 URL 不混入选择。命中本体缓存不再取第二份，初始化及文件发布必须经过受管检查。原版未规定必须提交额外摘要。 |
| `static.initial` | FLT3 | Flutter　首帧时，相同进度组件在接收 0 B 和 1.0 KiB、总量未知时的填充均为 0pt，未显示完成。 |
| `static.partial` | FLT3 | Flutter　接收中时，可控输入 25% 时读到 44.5/179pt，完成时 179/179pt。独立分段传输在 1/4 字节时为 25%。实际发行档案另按本模块的安装用例核对。 |
| `static.cancel` | FLT3 | Flutter　取消与恢复时，公共下载器坏缓存进入一次真实重取，取消后无发布。实窗 .NET 重入后仍见解压，Zig 取消解压保留缓存。模块专属验证为Google 目录取得 277 个候选，按 macOS 架构和频道匹配真实路径，Stable 与 Beta 分开。3.41.9 从官方归档缓存解包、检测 bin/flutter、检查 git 初始化并卸载。 |
| `project.runtime` | flutter.bound-project-commands | Flutter　从项目行与运行时行分别取得程序和工作目录。Flutter 3.50.4 及同目录 Dart 另在实际进程或专属探测核对，带空格的目录和项目环境使用隔离端口回读。 |
| `drawer.overlay` | flutter.project-file-bindings | Flutter　两个登记依次进入配置、环境和日志抽屉，关闭后可再次进入，外改冲突保留在当前文档，关闭不触发下方行。 |
| `config.persist` | flutter.project-file-bindings | Flutter　打开的文本未编辑时保存不写原目标。改变后只更新指定配置，保留 First 和第二个登记，另存或取消不挪用项目文件。 |
| `config.effective` | flutter.project-file-bindings | Flutter　项目环境读取同一路径 .flyenv，未改保存无副作用。受控进程在实际启动目录回报独立的环境标记。通用配置由用户命令消费，不强制重启所有项目。 |
| `logs.rotate` | flutter.project-file-bindings | Flutter　按 stdout、stderr、Audit 切换。追加、截断和同名轮转后读取新内容，100 KiB 多字节数据不破坏后续定位，清空只作用于确认目标。 |
| `tasks.owner` | flutter.bound-project-commands | Flutter　离页仍由原模块持有任务，重挂不重复执行。共用控制器检查同资源互斥和独立操作，退出后回收。显式 dart 不再重写为 flutter，原先的 flutter 绑定校验和项目参数仍适用。另一路 Python 3.14 项目也能独立运行。 |
| `tasks.partial` | FLT3 | Flutter　分步操作分别检查写入、刷新及重试。刷新失败不重播已经完成的操作。错误架构、频道和 URL 不混入选择。命中本体缓存不再取第二份，初始化及文件发布必须经过受管检查。原版未规定必须提交额外摘要。 |
| `terminal.session` | flutter.bound-project-commands | Flutter　TerminalProviders 共享探针及实际 PTY 测试使用相同 key、不同所有者，隐藏重连能读到原会话，停止一条不影响另一条。 |
| `cache.restart` | FLT2 | Flutter　同一私有根由独立进程重新枚举。冷、暖、替换一个候选后，累计探测次数分别为 [1,1]、[1,1]、[2,1]。第二份未修改的程序未重跑。 |
| `wire.contract` | FLT1 | Flutter　核对 src/modules/Flutter/Module.tsx 对应的注册和实际桥样本，标准请求、旧客户端和可信专属路由分开测试，错误请求与旧代结果不能替换有效状态。 |

## 不适用的入口

- `tool` Flutter 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。
- `dynamic` Flutter 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。
- `batch` Flutter 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。
- `database` Flutter 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。
- `packages` Flutter 原入口未提供 Homebrew 或 MacPorts 软件包目录，使用专属静态来源。
- `upgrade` Flutter 无 Homebrew 升级预览入口，不使用通用配方 revision 及链接冲突操作。
- `sql` Flutter 未提供 SQL 连接档案、数据库备份或恢复操作。
- `dependency` Flutter 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。
