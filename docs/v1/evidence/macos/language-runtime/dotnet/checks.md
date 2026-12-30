# .NET 的 macOS 验收

[复现环境和证据说明](../README.md) · [parity](parity.md) · [公共探针](../../module.dotnet-probes.json)

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Native 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加本轮工作区改动。

按正式入口执行 `python3 -B tests/ui/verify-language-runtime.py --module dotnet --full --screenshots-dir "$OUT"`。专属实窗脚本如下，真实程序、受控响应、静态核对和跨模块共用的证据范围见复现说明。

[dotnet-projects](../../../../../../tests/ui/verify-dotnet-projects.py) · [dotnet-static](../../../../../../tests/ui/verify-dotnet-static.py)

| 窗口状态 | 原版 | Native |
| --- | --- | --- |
| 1200-en-light-projects | [整窗](original-dotnet-1200-en-light-projects.png) | [整窗](native-dotnet-1200-en-light-projects.png) |
| 1200-en-light-service | [整窗](original-dotnet-1200-en-light-service.png) | [整窗](native-dotnet-1200-en-light-service.png) |
| 1200-en-light-sources | [整窗](original-dotnet-1200-en-light-sources.png) | [整窗](native-dotnet-1200-en-light-sources.png) |
| 1480-zh-light-projects | [整窗](original-dotnet-1480-zh-light-projects.png) | [整窗](native-dotnet-1480-zh-light-projects.png) |
| 800-zh-dark-projects | [整窗](original-dotnet-800-zh-dark-projects.png) | [整窗](native-dotnet-800-zh-dark-projects.png) |

[失联时的错误](error.png) · [项目配置](project-config.png) · [日志](project-log.png)

## 正式入口和共享场景

场景对应目标索引中的同名键。标为共用的用例复测同一条公共调用链，未将受控脚本计作对系统包管理器的真实写入。

| 断言 | 行为 | 核对结果 |
| --- | --- | --- |
| `core.entry` | DNT1 | .NET　正式侧栏中打开模块，首项为 .NET Projects。.NET 在项目页首开，实窗菜单保留公共 VSCode 以及靠近排序的专属 VSCode，两项都按原版位置检查。 |
| `core.failure` | DNT2 | .NET　扫描候选被移走后执行环境操作，未产生受管路径。恢复程序并重扫后，同一行可以设置环境。 |
| `core.scope` | DNT1 | .NET　核查固定提交的 src/render/components/DotNet/Module.ts、实际渲染页和模块定义。隔离窗口使用受控版本输出，专属用例另核对.NET SDK 10.0.405 与 9.0.321。 |
| `ui.frame` | DNT1 | .NET　800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色均保留整窗。三组对应同一页签与空项目状态，折叠和展开后复测。 |
| `ui.controls` | DNT2 | .NET　已装表核对首末行、操作菜单、备注编辑和路径按钮。按 Esc 放弃编辑，切侧栏后表头仍可定位，未额外生成按行的启停开关。 |
| `ui.extras` | DNT1 | .NET　按原版 1200pt 英文窗口核对模块及版本来源的可见次序为 .NET Projects、Service、Version、Static、Homebrew、MacPorts。未显示不适用的通用来源。 |
| `interaction.nested` | DNT2 | .NET　服务表打开备注编辑，输入 do not persist 后 Esc 取消，偏好逐字节不变。再开目录选择层关闭及返回，折叠侧栏后仍可操作同一行。 |
| `files.write` | dotnet.project-file-bindings | .NET　经 AppKit 导出配置及环境至原目录和另一私有目录，回读 apache-custom.ini、apache-custom.ps1。原目标与导入文件分别检查字节。 |
| `files.collision` | dotnet.project-file-bindings | .NET　先拒绝同名替换再确认，分别读回旧文件和导出值，重复取消及并发更新均未覆盖原件。.NET 取消清空时仍读到 project 0 audit.log。 |
| `panels.native` | dotnet.project-file-bindings | .NET　限定隔离进程的打开和保存面板连续取消，显示隐藏项并导入 Runtime-Input.ini，另存后重开核对目录。Finder 实际定位由 Node 共享面板单独实测。 |
| `service.direct` | DNT3 | .NET　通过正式项目行或主开关启动，先读工作目录、标志和进程，再停并复开。项目实际回复 SDK 10.0.405、9.0.321 与各自工作目录，侧栏停启和单行重启分别核到进程回收。 |
| `service.transition` | DNT3 | .NET　同一操作进行中不可重复派发，其他项目独立。共用服务控制器核对停失败与迟到结果。启动组失效项跳过后，实际监听者和结束状态分别核对。 |
| `service.consumers` | DNT3 | .NET　窗口隐藏后从托盘选择对应项目，监听响应与进程目录一致。具名组使用同一 ID 和各自路径，分批验证停止及三种失效成员，退出后 PID 和端口回收。 |
| `messages.error` | DNT2 | .NET　执行文件失联时只出现一条 notice-error，旧 message-error 为零。顶部距窗 16pt，横向中心误差小于 1.5pt，中英文内容分别核对。 |
| `messages.lifetime` | DNT2 | .NET　英文操作失败手动关闭，中文操作失败等待自动消失。再等 450ms 没有重复提示，恢复后再次操作生效。 |
| `installations.first` | DNT2 | .NET　1200pt 窗口使用没有预选项的目录，首次检查前没有点击版本行。另验 800pt 的有效首选和 1480pt 的已失联首选，显示回退不改原偏好。 |
| `installations.coexist` | DNT2 | .NET　两份可用程序按 2.10.0 和 2.9.1 枚举，结合实机程序区分可发现、可执行及正在运行。runtime_only_regression_and_sdk_selection 与旧版 dotnet-runtime-version-detection 均通过。SDK 优先，失败回退英文 Host 下的 Version。 |
| `installations.path` | DNT2 | .NET　实际链接在隔离数据根 command-env/env/dotnet 存在。移走程序时点击不写，恢复并刷新后才成功。登录 Shell 和别名参数另见共用环境测试。 |
| `installations.rows` | DNT2 | .NET　同状态服务页依次核对版本、路径、备注、环境、别名和行操作，首行与末行和表头对齐。专属反例为可执行文件退出 3 时正式窗口只显示目录提示 12.0.101-preview，不能据此选择、绑定或维护 PATH。真实 9 和 10 仍可用。 |
| `versions.catalog` | DNT4 | .NET　版本页首次进入核对默认来源，切换后只更新目标控制器。频道按数值顺序投影，两个频道指向同一个 SDK 时实窗保留两行。10.0.405 完整 SDK 从归档缓存安装再离线移除。 |
| `versions.change` | DNT4 | .NET　安装、停止或确认移除后核对实际行和剩余文件。频道按数值顺序投影，两个频道指向同一个 SDK 时实窗保留两行。10.0.405 完整 SDK 从归档缓存安装再离线移除。保留 1.0、1.1 共用 1.1.14 的反例，不能把频道当成唯一 SDK。异常 URL、链接或无收据目录不授予删除权限。 |
| `static.initial` | DNT4 | .NET　首帧时，相同进度组件在接收 0 B 和 1.0 KiB、总量未知时的填充均为 0pt，未显示完成。 |
| `static.partial` | DNT4 | .NET　接收中时，可控输入 25% 时读到 44.5/179pt，完成时 179/179pt。独立分段传输在 1/4 字节时为 25%。实际发行档案另按本模块的安装用例核对。 |
| `static.cancel` | DNT4 | .NET　取消与恢复时，公共下载器坏缓存进入一次真实重取，取消后无发布。实窗 .NET 重入后仍见解压，Zig 取消解压保留缓存。模块专属验证为频道按数值顺序投影，两个频道指向同一个 SDK 时实窗保留两行。10.0.405 完整 SDK 从归档缓存安装再离线移除。 |
| `packages.partial` | DNT5 | .NET　PackageCatalog 公共探针保留成功包、区分需信任与普通错误，未知行不能安装。.NET 版本页实测 Static、Homebrew、MacPorts，私有管理器记录的 Brew 查询目标是 dotnet，Port 返回空。 |
| `packages.trust` | DNT5 | .NET　共用包表核对 tap 和单 formula 信任，取消不执行安装，内嵌会话结束时重读。具体模块匹配和反例为runtime_port_rows_do_not_issue_unrelated_installed_queries 直接确认空来源不查询无关包，不用运行时目录伪造端口行。 |
| `upgrade.preview` | DNT5 | .NET　升级公共测试覆盖 stable 与 revision、链接冲突和退出后重采样，预览取消没有提交。来源适用范围以本模块的 Homebrew 查询为限。 |
| `project.runtime` | DNT3 | .NET　从项目行与运行时行分别取得程序和工作目录。.NET SDK 10.0.405 与 9.0.321 另在实际进程或专属探测核对，带空格的目录和项目环境使用隔离端口回读。 |
| `drawer.overlay` | dotnet.project-file-bindings | .NET　两个登记依次进入配置、环境和日志抽屉，关闭后可再次进入，外改冲突保留在当前文档，关闭不触发下方行。 |
| `config.persist` | dotnet.project-file-bindings | .NET　打开的文本未编辑时保存不写原目标。改变后只更新指定配置，保留 First 和第二个登记，另存或取消不挪用项目文件。 |
| `config.effective` | dotnet.project-file-bindings | .NET　项目环境读取同一路径 .flyenv，未改保存无副作用。受控进程在实际启动目录回报独立的环境标记。通用配置由用户命令消费，不强制重启所有项目。 |
| `logs.rotate` | dotnet.project-file-bindings | .NET　按 stdout、stderr、Audit 切换。追加、截断和同名轮转后读取新内容，100 KiB 多字节数据不破坏后续定位，清空只作用于确认目标。 |
| `tasks.owner` | DNT3 | .NET　离页仍由原模块持有任务，重挂不重复执行。共用控制器检查同资源互斥和独立操作，退出后回收。一项换代时另一项 PID 保持。项目启动没有强制写 DOTNET_ROOT，坏目录标签没有取得执行授权。 |
| `tasks.partial` | DNT5 | .NET　分步操作分别检查写入、刷新及重试。刷新失败不重播已经完成的操作。runtime_port_rows_do_not_issue_unrelated_installed_queries 直接确认空来源不查询无关包，不用运行时目录伪造端口行。 |
| `terminal.session` | DNT3 | .NET　TerminalProviders 共享探针及实际 PTY 测试使用相同 key、不同所有者，隐藏重连能读到原会话，停止一条不影响另一条。 |
| `cache.restart` | DNT2 | .NET　同一私有根由独立进程重新枚举。冷、暖、替换一个候选后，累计探测次数分别为 [1,1]、[1,1]、[2,1]。第二份未修改的程序未重跑。 |
| `wire.contract` | DNT1 | .NET　核对 src/modules/DotNet/Module.tsx 对应的注册和实际桥样本，标准请求、旧客户端和可信专属路由分开测试，错误请求与旧代结果不能替换有效状态。 |

## 不适用的入口

- `tool` .NET 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。
- `dynamic` .NET 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。
- `batch` .NET 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。
- `database` .NET 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。
- `sql` .NET 未提供 SQL 连接档案、数据库备份或恢复操作。
- `dependency` .NET 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。
