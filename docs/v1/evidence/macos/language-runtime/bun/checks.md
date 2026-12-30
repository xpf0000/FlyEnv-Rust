# Bun 的 macOS 验收

[复现环境和证据说明](../README.md) · [parity](parity.md) · [公共探针](../../module.bun-probes.json)

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Native 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加本轮工作区改动。

按正式入口执行 `python3 -B tests/ui/verify-language-runtime.py --module bun --full --screenshots-dir "$OUT"`。专属实窗脚本如下，真实程序、受控响应、静态核对和跨模块共用的证据范围见复现说明。

[bun-deno](../../../../../../tests/ui/verify-bun-deno.py)

| 窗口状态 | 原版 | Native |
| --- | --- | --- |
| 1200-en-light-projects | [整窗](original-bun-1200-en-light-projects.png) | [整窗](native-bun-1200-en-light-projects.png) |
| 1200-en-light-service | [整窗](original-bun-1200-en-light-service.png) | [整窗](native-bun-1200-en-light-service.png) |
| 1200-en-light-sources | [整窗](original-bun-1200-en-light-sources.png) | [整窗](native-bun-1200-en-light-sources.png) |
| 1480-zh-light-projects | [整窗](original-bun-1480-zh-light-projects.png) | [整窗](native-bun-1480-zh-light-projects.png) |
| 800-zh-dark-projects | [整窗](original-bun-800-zh-dark-projects.png) | [整窗](native-bun-800-zh-dark-projects.png) |

[失联时的错误](error.png) · [项目配置](project-config.png) · [日志](project-log.png)

## 正式入口和共享场景

场景对应目标索引中的同名键。标为共用的用例复测同一条公共调用链，未将受控脚本计作对系统包管理器的真实写入。

| 断言 | 行为 | 核对结果 |
| --- | --- | --- |
| `core.entry` | BD1 | Bun　正式侧栏中打开模块，首项为 Bun Projects。侧栏 Bun 打开 Bun Projects，切到 Service 再到 Version，三种宽度均能返回项目。 |
| `core.failure` | BD2 | Bun　扫描候选被移走后执行环境操作，未产生受管路径。恢复程序并重扫后，同一行可以设置环境。 |
| `core.scope` | BD1 | Bun　核查固定提交的 src/render/components/Bun/Module.ts、实际渲染页和模块定义。隔离窗口使用受控版本输出，专属用例另核对Bun 1.2.23 与 1.3.14。 |
| `ui.frame` | BD1 | Bun　800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色均保留整窗。三组对应同一页签与空项目状态，折叠和展开后复测。 |
| `ui.controls` | BD2 | Bun　已装表核对首末行、操作菜单、备注编辑和路径按钮。按 Esc 放弃编辑，切侧栏后表头仍可定位，未额外生成按行的启停开关。 |
| `ui.extras` | BD1 | Bun　按原版 1200pt 英文窗口核对模块及版本来源的可见次序为 Bun Projects、Service、Version、Static。未显示不适用的通用来源。 |
| `interaction.nested` | BD2 | Bun　服务表打开备注编辑，输入 do not persist 后 Esc 取消，偏好逐字节不变。再开目录选择层关闭及返回，折叠侧栏后仍可操作同一行。 |
| `files.write` | bun.project-file-bindings | Bun　经 AppKit 导出配置及环境至原目录和另一私有目录，回读 apache-custom.ini、apache-custom.ps1。原目标与导入文件分别检查字节。 |
| `files.collision` | bun.project-file-bindings | Bun　先拒绝同名替换再确认，分别读回旧文件和导出值，重复取消及并发更新均未覆盖原件。Bun 取消清空时仍读到 project 0 audit.log。 |
| `panels.native` | bun.project-file-bindings | Bun　限定隔离进程的打开和保存面板连续取消，显示隐藏项并导入 Runtime-Input.ini，另存后重开核对目录。Finder 实际定位由 Node 共享面板单独实测。 |
| `service.direct` | BD4 | Bun　通过正式项目行或主开关启动，先读工作目录、标志和进程，再停并复开。两个项目同时监听，各自回复 Bun 版本。重开后切换版本保留手改的 .flyenv 头，再启动回读 1.3.14。 |
| `service.transition` | BD4 | Bun　同一操作进行中不可重复派发，其他项目独立。共用服务控制器核对停失败与迟到结果。启动组失效项跳过后，实际监听者和结束状态分别核对。 |
| `service.consumers` | BD4 | Bun　窗口隐藏后从托盘选择对应项目，监听响应与进程目录一致。具名组使用同一 ID 和各自路径，分批验证停止及三种失效成员，退出后 PID 和端口回收。 |
| `messages.error` | BD2 | Bun　执行文件失联时只出现一条 notice-error，旧 message-error 为零。顶部距窗 16pt，横向中心误差小于 1.5pt，中英文内容分别核对。 |
| `messages.lifetime` | BD2 | Bun　英文操作失败手动关闭，中文操作失败等待自动消失。再等 450ms 没有重复提示，恢复后再次操作生效。 |
| `installations.first` | BD2 | Bun　1200pt 窗口使用没有预选项的目录，首次检查前没有点击版本行。另验 800pt 的有效首选和 1480pt 的已失联首选，显示回退不改原偏好。 |
| `installations.coexist` | BD2 | Bun　两份可用程序按 2.10.0 和 2.9.1 枚举，结合实机程序区分可发现、可执行及正在运行。verify-bun-deno 的两个实际进程分别报告 1.3.14、1.2.23。安装表以实际路径生成不同的行。 |
| `installations.path` | BD2 | Bun　实际链接在隔离数据根 command-env/env/bun 存在。移走程序时点击不写，恢复并刷新后才成功。登录 Shell 和别名参数另见共用环境测试。 |
| `installations.rows` | BD2 | Bun　同状态服务页依次核对版本、路径、备注、环境、别名和行操作，首行与末行和表头对齐。专属反例为移走用于测试的 bun 后旧环境按钮不能写 PATH，恢复并刷新才可设定。无效行无选择按钮，缓存命中仍受文件指纹约束。 |
| `versions.catalog` | BD3 | Bun　版本页首次进入核对默认来源，切换后只更新目标控制器。Bun 的 zip 从私有缓存发布，再由正式版本页移除。only_bun_prepares_completions 在 bin 目录验证命令、环境及非致命退出。 |
| `versions.change` | BD3 | Bun　安装、停止或确认移除后核对实际行和剩余文件。Bun 的 zip 从私有缓存发布，再由正式版本页移除。only_bun_prepares_completions 在 bin 目录验证命令、环境及非致命退出。only_the_receipted_relative_link_can_leave_with_bun 拒绝替换过的 bunx。补全程序的 HOME 隔离，不允许安装脚本跨到用户的真实配置。 |
| `static.initial` | BD3 | Bun　首帧时，相同进度组件在接收 0 B 和 1.0 KiB、总量未知时的填充均为 0pt，未显示完成。 |
| `static.partial` | BD3 | Bun　接收中时，可控输入 25% 时读到 44.5/179pt，完成时 179/179pt。独立分段传输在 1/4 字节时为 25%。实际发行档案另按本模块的安装用例核对。 |
| `static.cancel` | BD3 | Bun　取消与恢复时，公共下载器坏缓存进入一次真实重取，取消后无发布。实窗 .NET 重入后仍见解压，Zig 取消解压保留缓存。模块专属验证为Bun 的 zip 从私有缓存发布，再由正式版本页移除。only_bun_prepares_completions 在 bin 目录验证命令、环境及非致命退出。 |
| `project.runtime` | BD4 | Bun　从项目行与运行时行分别取得程序和工作目录。Bun 1.2.23 与 1.3.14 另在实际进程或专属探测核对，带空格的目录和项目环境使用隔离端口回读。 |
| `drawer.overlay` | bun.project-file-bindings | Bun　两个登记依次进入配置、环境和日志抽屉，关闭后可再次进入，外改冲突保留在当前文档，关闭不触发下方行。 |
| `config.persist` | bun.project-file-bindings | Bun　打开的文本未编辑时保存不写原目标。改变后只更新指定配置，保留 First 和第二个登记，另存或取消不挪用项目文件。 |
| `config.effective` | bun.project-file-bindings | Bun　项目环境读取同一路径 .flyenv，未改保存无副作用。受控进程在实际启动目录回报独立的环境标记。通用配置由用户命令消费，不强制重启所有项目。 |
| `logs.rotate` | bun.project-file-bindings | Bun　按 stdout、stderr、Audit 切换。追加、截断和同名轮转后读取新内容，100 KiB 多字节数据不破坏后续定位，清空只作用于确认目标。 |
| `tasks.owner` | BD4 | Bun　离页仍由原模块持有任务，重挂不重复执行。共用控制器检查同资源互斥和独立操作，退出后回收。停掉一个项目仍能从另一个端口得到原响应。快编备注不重启，完整编辑与授权另按共享保存链验收。 |
| `tasks.partial` | BD3 | Bun　分步操作分别检查写入、刷新及重试。刷新失败不重播已经完成的操作。only_the_receipted_relative_link_can_leave_with_bun 拒绝替换过的 bunx。补全程序的 HOME 隔离，不允许安装脚本跨到用户的真实配置。 |
| `terminal.session` | BD4 | Bun　TerminalProviders 共享探针及实际 PTY 测试使用相同 key、不同所有者，隐藏重连能读到原会话，停止一条不影响另一条。 |
| `cache.restart` | BD2 | Bun　同一私有根由独立进程重新枚举。冷、暖、替换一个候选后，累计探测次数分别为 [1,1]、[1,1]、[2,1]。第二份未修改的程序未重跑。 |
| `wire.contract` | BD1 | Bun　核对 src/modules/Bun/Module.tsx 对应的注册和实际桥样本，标准请求、旧客户端和可信专属路由分开测试，错误请求与旧代结果不能替换有效状态。 |

## 不适用的入口

- `tool` Bun 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。
- `dynamic` Bun 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。
- `batch` Bun 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。
- `database` Bun 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。
- `packages` Bun 原入口未提供 Homebrew 或 MacPorts 软件包目录，使用专属静态来源。
- `upgrade` Bun 无 Homebrew 升级预览入口，不使用通用配方 revision 及链接冲突操作。
- `sql` Bun 未提供 SQL 连接档案、数据库备份或恢复操作。
- `dependency` Bun 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。
