# Erlang 的 macOS 验收

[复现环境和证据说明](../README.md) · [parity](parity.md) · [公共探针](../../module.erlang-probes.json)

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Native 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加本轮工作区改动。

按正式入口执行 `python3 -B tests/ui/verify-language-runtime.py --module erlang --full --screenshots-dir "$OUT"`。专属实窗脚本如下，真实程序、受控响应、静态核对和跨模块共用的证据范围见复现说明。

[erlang-catalog](../../../../../../tests/ui/verify-erlang-catalog.py) · [erlang-projects](../../../../../../tests/ui/verify-erlang-projects.py)

| 窗口状态 | 原版 | Native |
| --- | --- | --- |
| 1200-en-light-projects | [整窗](original-erlang-1200-en-light-projects.png) | [整窗](native-erlang-1200-en-light-projects.png) |
| 1200-en-light-service | [整窗](original-erlang-1200-en-light-service.png) | [整窗](native-erlang-1200-en-light-service.png) |
| 1200-en-light-sources | [整窗](original-erlang-1200-en-light-sources.png) | [整窗](native-erlang-1200-en-light-sources.png) |
| 1480-zh-light-projects | [整窗](original-erlang-1480-zh-light-projects.png) | [整窗](native-erlang-1480-zh-light-projects.png) |
| 800-zh-dark-projects | [整窗](original-erlang-800-zh-dark-projects.png) | [整窗](native-erlang-800-zh-dark-projects.png) |

[失联时的错误](error.png) · [项目配置](project-config.png) · [日志](project-log.png)

## 正式入口和共享场景

场景对应目标索引中的同名键。标为共用的用例复测同一条公共调用链，未将受控脚本计作对系统包管理器的真实写入。

| 断言 | 行为 | 核对结果 |
| --- | --- | --- |
| `core.entry` | ERL1 | Erlang　正式侧栏中打开模块，首项为 Erlang Project。实窗从 Erlang 项目页到服务和版本往返，图标在 2 倍窗口原版与 Native 都量得 19×17。 |
| `core.failure` | ERL4 | Erlang　扫描候选被移走后执行环境操作，未产生受管路径。恢复程序并重扫后，同一行可以设置环境。 |
| `core.scope` | ERL1 | Erlang　核查固定提交的 src/render/components/Erlang/Module.ts、实际渲染页和模块定义。隔离窗口使用受控版本输出，专属用例另核对两个独立的 erl 进程。 |
| `ui.frame` | ERL1 | Erlang　800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色均保留整窗。三组对应同一页签与空项目状态，折叠和展开后复测。 |
| `ui.controls` | ERL4 | Erlang　已装表核对首末行、操作菜单、备注编辑和路径按钮。按 Esc 放弃编辑，切侧栏后表头仍可定位，未额外生成按行的启停开关。 |
| `ui.extras` | ERL1 | Erlang　按原版 1200pt 英文窗口核对模块及版本来源的可见次序为 Erlang Project、Service、Version、Homebrew、MacPorts。未显示不适用的通用来源。 |
| `interaction.nested` | ERL4 | Erlang　服务表打开备注编辑，输入 do not persist 后 Esc 取消，偏好逐字节不变。再开目录选择层关闭及返回，折叠侧栏后仍可操作同一行。 |
| `files.write` | erlang.project-file-bindings | Erlang　经 AppKit 导出配置及环境至原目录和另一私有目录，回读 apache-custom.ini、apache-custom.ps1。原目标与导入文件分别检查字节。 |
| `files.collision` | erlang.project-file-bindings | Erlang　先拒绝同名替换再确认，分别读回旧文件和导出值，重复取消及并发更新均未覆盖原件。Erlang 取消清空时仍读到 project 0 audit.log。 |
| `panels.native` | erlang.project-file-bindings | Erlang　限定隔离进程的打开和保存面板连续取消，显示隐藏项并导入 Runtime-Input.ini，另存后重开核对目录。Finder 实际定位由 Node 共享面板单独实测。 |
| `service.direct` | ERL3 | Erlang　通过正式项目行或主开关启动，先读工作目录、标志和进程，再停并复开。verify-erlang-projects 在两个私有端口回读版本、根和工作目录，独立重启后重开，旧进程和临时启动器均回收。 |
| `service.transition` | ERL3 | Erlang　同一操作进行中不可重复派发，其他项目独立。共用服务控制器核对停失败与迟到结果。启动组失效项跳过后，实际监听者和结束状态分别核对。 |
| `service.consumers` | ERL3 | Erlang　窗口隐藏后从托盘选择对应项目，监听响应与进程目录一致。具名组使用同一 ID 和各自路径，分批验证停止及三种失效成员，退出后 PID 和端口回收。 |
| `messages.error` | ERL4 | Erlang　执行文件失联时只出现一条 notice-error，旧 message-error 为零。顶部距窗 16pt，横向中心误差小于 1.5pt，中英文内容分别核对。 |
| `messages.lifetime` | ERL4 | Erlang　英文操作失败手动关闭，中文操作失败等待自动消失。再等 450ms 没有重复提示，恢复后再次操作生效。 |
| `installations.first` | ERL4 | Erlang　1200pt 窗口使用没有预选项的目录，首次检查前没有点击版本行。另验 800pt 的有效首选和 1480pt 的已失联首选，显示回退不改原偏好。 |
| `installations.coexist` | ERL2 | Erlang　两份可用程序按 2.10.0 和 2.9.1 枚举，结合实机程序区分可发现、可执行及正在运行。两个实际 erl 启动的 BEAM 分别报告 ERTS 16.4.0.6 和 15.2.5，第二个根为 /opt/local/lib/erlang。 |
| `installations.path` | ERL4 | Erlang　实际链接在隔离数据根 command-env/env/erlang 存在。移走程序时点击不写，恢复并刷新后才成功。登录 Shell 和别名参数另见共用环境测试。 |
| `installations.rows` | ERL4 | Erlang　同状态服务页依次核对版本、路径、备注、环境、别名和行操作，首行与末行和表头对齐。专属反例为首选失联时显示回退但不覆盖存储。移动探针后的环境操作失败只出现一条通知，恢复刷新后可设定。 |
| `versions.catalog` | ERL5 | Erlang　版本页首次进入核对默认来源，切换后只更新目标控制器。受控的私有 PTY 记录 erlang@26 的公式安装、卸载和重新查询。原版 erlang/otp 发布链接及独立 MacPorts 表均有入口。 |
| `versions.change` | ERL5 | Erlang　安装、停止或确认移除后核对实际行和剩余文件。受控的私有 PTY 记录 erlang@26 的公式安装、卸载和重新查询。原版 erlang/otp 发布链接及独立 MacPorts 表均有入口。取消不执行，异常退出可重试，名称和描述不符不列出。检测路径与已装 OTP 程序的 ERTS 版本分开。 |
| `packages.partial` | ERL5 | Erlang　PackageCatalog 公共探针保留成功包、区分需信任与普通错误，未知行不能安装。受控的私有 PTY 记录 erlang@26 的公式安装、卸载和重新查询。原版 erlang/otp 发布链接及独立 MacPorts 表均有入口。 |
| `packages.trust` | ERL5 | Erlang　共用包表核对 tap 和单 formula 信任，取消不执行安装，内嵌会话结束时重读。具体模块匹配和反例为取消不执行，异常退出可重试，名称和描述不符不列出。检测路径与已装 OTP 程序的 ERTS 版本分开。 |
| `upgrade.preview` | ERL5 | Erlang　升级公共测试覆盖 stable 与 revision、链接冲突和退出后重采样，预览取消没有提交。来源适用范围以本模块的 Homebrew 查询为限。 |
| `project.runtime` | ERL3 | Erlang　从项目行与运行时行分别取得程序和工作目录。两个独立的 erl 进程 另在实际进程或专属探测核对，带空格的目录和项目环境使用隔离端口回读。 |
| `drawer.overlay` | erlang.project-file-bindings | Erlang　两个登记依次进入配置、环境和日志抽屉，关闭后可再次进入，外改冲突保留在当前文档，关闭不触发下方行。 |
| `config.persist` | erlang.project-file-bindings | Erlang　打开的文本未编辑时保存不写原目标。改变后只更新指定配置，保留 First 和第二个登记，另存或取消不挪用项目文件。 |
| `config.effective` | erlang.project-file-bindings | Erlang　项目环境读取同一路径 .flyenv，未改保存无副作用。受控进程在实际启动目录回报独立的环境标记。通用配置由用户命令消费，不强制重启所有项目。 |
| `logs.rotate` | erlang.project-file-bindings | Erlang　按 stdout、stderr、Audit 切换。追加、截断和同名轮转后读取新内容，100 KiB 多字节数据不破坏后续定位，清空只作用于确认目标。 |
| `tasks.owner` | ERL3 | Erlang　离页仍由原模块持有任务，重挂不重复执行。共用控制器检查同资源互斥和独立操作，退出后回收。未启动分布式节点。没有把 erlang 注册为可查询的 MCP 服务，随 CodePlay 移除的编译执行链不进入桌面项目。 |
| `tasks.partial` | ERL5 | Erlang　分步操作分别检查写入、刷新及重试。刷新失败不重播已经完成的操作。取消不执行，异常退出可重试，名称和描述不符不列出。检测路径与已装 OTP 程序的 ERTS 版本分开。 |
| `terminal.session` | ERL3 | Erlang　TerminalProviders 共享探针及实际 PTY 测试使用相同 key、不同所有者，隐藏重连能读到原会话，停止一条不影响另一条。 |
| `cache.restart` | ERL2 | Erlang　同一私有根由独立进程重新枚举。冷、暖、替换一个候选后，累计探测次数分别为 [1,1]、[1,1]、[2,1]。第二份未修改的程序未重跑。 |
| `wire.contract` | ERL1 | Erlang　核对 src/modules/Erlang/Module.tsx 对应的注册和实际桥样本，标准请求、旧客户端和可信专属路由分开测试，错误请求与旧代结果不能替换有效状态。 |

## 不适用的入口

- `tool` Erlang 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。
- `dynamic` Erlang 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。
- `batch` Erlang 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。
- `database` Erlang 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。
- `static` Erlang 原版版本页没有 Static 本体归档来源，仅显示对应包管理器。
- `sql` Erlang 未提供 SQL 连接档案、数据库备份或恢复操作。
- `dependency` Erlang 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。
