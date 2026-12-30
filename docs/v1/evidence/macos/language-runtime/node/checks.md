# NodeJS 的 macOS 验收

[复现环境和证据说明](../README.md) · [bindings](bindings.md) · [installations](installations.md) · [projects](projects.md) · [releases](releases.md) · [公共探针](../../module.node-probes.json)

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Native 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加本轮工作区改动。

按正式入口执行 `python3 -B tests/ui/verify-language-runtime.py --module node --full --screenshots-dir "$OUT"`。专属实窗脚本如下，真实程序、受控响应、静态核对和跨模块共用的证据范围见复现说明。

[node-installed](../../../../../../tests/ui/verify-node-installed.py) · [node-projects](../../../../../../tests/ui/verify-node-projects.py) · [node-running](../../../../../../tests/ui/verify-node-running.py) · [node-package](../../../../../../tests/ui/verify-node-package.py) · [node-scripts](../../../../../../tests/ui/verify-node-scripts.py) · [node-updates](../../../../../../tests/ui/verify-node-updates.py) · [node-npmrc](../../../../../../tests/ui/verify-node-npmrc.py) · [node-versions](../../../../../../tests/ui/verify-node-versions.py) · [language-create](../../../../../../tests/ui/verify-language-create.py)

| 窗口状态 | 原版 | Native |
| --- | --- | --- |
| 1200-en-light-projects | [整窗](original-node-1200-en-light-projects.png) | [整窗](native-node-1200-en-light-projects.png) |
| 1200-en-light-service | [整窗](original-node-1200-en-light-service.png) | [整窗](native-node-1200-en-light-service.png) |
| 1200-en-light-sources | [整窗](original-node-1200-en-light-sources.png) | [整窗](native-node-1200-en-light-sources.png) |
| 1480-zh-light-projects | [整窗](original-node-1480-zh-light-projects.png) | [整窗](native-node-1480-zh-light-projects.png) |
| 800-zh-dark-projects | [整窗](original-node-800-zh-dark-projects.png) | [整窗](native-node-800-zh-dark-projects.png) |

[失联时的错误](error.png) · [项目配置](project-config.png) · [日志](project-log.png)

## 正式入口和共享场景

场景对应目标索引中的同名键。标为共用的用例复测同一条公共调用链，未将受控脚本计作对系统包管理器的真实写入。

| 断言 | 行为 | 核对结果 |
| --- | --- | --- |
| `core.entry` | node.runtime-entry | NodeJS　正式侧栏中打开模块，首项为 Node Projects。侧栏 NodeJS 进入项目、服务、版本、.npmrc 与新建。隐藏主窗口后经典托盘以 NodeJS 名称启停对应项目，实测目录、环境及 PID。 |
| `core.failure` | language.runtime-issue-rows | NodeJS　扫描候选被移走后执行环境操作，未产生受管路径。恢复程序并重扫后，同一行可以设置环境。 |
| `core.scope` | node.runtime-entry | NodeJS　核查固定提交的 src/render/components/Nodejs/Module.ts、实际渲染页和模块定义。隔离窗口使用受控版本输出，专属用例另核对Node 24.14.0 与 22.14.0。 |
| `ui.frame` | node.runtime-entry | NodeJS　800×600 中文深色、1200×800 英文浅色、1480×800 中文浅色均保留整窗。三组对应同一页签与空项目状态，折叠和展开后复测。 |
| `ui.controls` | NPD3 | NodeJS　依赖表无选择和单选 express 两态，包名、开发标志及当前和最新版本列均可见。勾选一项时表头为部分选中，更新按钮可用。 |
| `ui.extras` | node.runtime-entry | NodeJS　按原版 1200pt 英文窗口核对模块及版本来源的可见次序为 Node Projects、Service、Version、.npmrc、New Project、FlyEnv、fnm、nvm。未显示不适用的通用来源。 |
| `interaction.nested` | node.runtime-installations | NodeJS　服务表打开备注编辑，输入 do not persist 后 Esc 取消，偏好逐字节不变。再开目录选择层关闭及返回，折叠侧栏后仍可操作同一行。 |
| `files.write` | node.project-config-files | NodeJS　经 AppKit 导出配置及环境至原目录和另一私有目录，回读 apache-custom.ini、apache-custom.ps1。原目标与导入文件分别检查字节。 |
| `files.collision` | node.project-config-files | NodeJS　先拒绝同名替换再确认，分别读回旧文件和导出值，重复取消及并发更新均未覆盖原件。外部替换后保留草稿并显示冲突，确认切走后重新读到 external update。 |
| `panels.native` | node.project-config-files | NodeJS　限定隔离进程的打开和保存面板连续取消，显示隐藏项并导入 Runtime-Input.ini，另存后重开核对目录。Finder 实际定位由 Node 共享面板单独实测。 |
| `service.direct` | node.project-foreground | NodeJS　通过正式项目行或主开关启动，先读工作目录、标志和进程，再停并复开。在真实窗口启动 Node 24.14.0 和 22.14.0，HTTP 返回各自版本，先后核实独立 PID 和侧栏重启后的新 PID，退出回收两组。 |
| `service.transition` | node.project-foreground | NodeJS　同一操作进行中不可重复派发，其他项目独立。共用服务控制器核对停失败与迟到结果。启动组失效项跳过后，实际监听者和结束状态分别核对。 |
| `service.consumers` | node.project-foreground | NodeJS　窗口隐藏后从托盘选择对应项目，监听响应与进程目录一致。具名组使用同一 ID 和各自路径，分批验证停止及三种失效成员，退出后 PID 和端口回收。 |
| `messages.error` | language.runtime-issue-rows | NodeJS　执行文件失联时只出现一条 notice-error，旧 message-error 为零。顶部距窗 16pt，横向中心误差小于 1.5pt，中英文内容分别核对。 |
| `messages.lifetime` | language.runtime-issue-rows | NodeJS　英文操作失败手动关闭，中文操作失败等待自动消失。再等 450ms 没有重复提示，恢复后再次操作生效。 |
| `installations.first` | node.runtime-installations | NodeJS　1200pt 窗口使用没有预选项的目录，首次检查前没有点击版本行。另验 800pt 的有效首选和 1480pt 的已失联首选，显示回退不改原偏好。 |
| `installations.coexist` | node.installed-runtimes | NodeJS　两份可用程序按 2.10.0 和 2.9.1 枚举，结合实机程序区分可发现、可执行及正在运行。node_installations 在独立进程区分 fnm、nvm、自定义目录和链接目标。路径带 v999 标签的两个安装以实际输出 72.4.1 与 72.3.9 为准。 |
| `installations.path` | node.runtime-installations | NodeJS　实际链接在隔离数据根 command-env/env/node 存在。移走程序时点击不写，恢复并刷新后才成功。登录 Shell 和别名参数另见共用环境测试。 |
| `installations.rows` | node.runtime-installations | NodeJS　同状态服务页依次核对版本、路径、备注、环境、别名和行操作，首行与末行和表头对齐。专属反例为破损偏好时不以空值覆盖，恢复后可重读。窄窗中菜单仍可达，坏行有诊断和备注但没有可用的 PATH 凭据。 |
| `versions.catalog` | NV1 | NodeJS　版本页首次进入核对默认来源，切换后只更新目标控制器。Node 版本页 FlyEnv、fnm、nvm 切换后重开选中 nvm。真实 node.catalog 本轮得到 528 项，控制数据覆盖主版本边界和倒序。 |
| `versions.change` | NV3 | NodeJS　安装、停止或确认移除后核对实际行和剩余文件。官方 tar.xz 校验后发布到 nodejs/v24.14.0，分别运行 node、npm、npx、corepack。重装产生新的身份，按新凭据可以移除。22.14.0 取消时 24 仍独立完成。占用发布目录保留 foreign，重复请求返回忙，旧回执或仍绑定环境时拒绝卸载。 |
| `static.initial` | NV3 | NodeJS　首帧时，以官方 Node 包验证取消与重装。共用进度轨道在未知总量、0 B 及 1.0 KiB 时为 0pt。Node 自有行另按原版仅在收到百分比后显示。 |
| `static.partial` | NV3 | NodeJS　接收中时，可控输入 25% 时读到 44.5/179pt，完成时 179/179pt。独立分段传输在 1/4 字节时为 25%。Node 的专属进度行按收到的百分比显示，轨道量测来自共享控件。 |
| `static.cancel` | NV3 | NodeJS　取消与恢复时，两份官方安装并发，取消 22.14.0 不影响 24.14.0 完成，重装后目标身份改变，旧凭据无权移除。 |
| `project.runtime` | node.project-foreground | NodeJS　从项目行与运行时行分别取得程序和工作目录。Node 24.14.0 与 22.14.0 另在实际进程或专属探测核对，带空格的目录和项目环境使用隔离端口回读。 |
| `drawer.overlay` | node.project-config-files | NodeJS　两个登记依次进入配置、环境和日志抽屉，关闭后可再次进入，外改冲突保留在当前文档，关闭不触发下方行。 |
| `config.persist` | node.project-config-files | NodeJS　打开的文本未编辑时保存不写原目标。改变后只更新指定配置，保留 First 和第二个登记，另存或取消不挪用项目文件。 |
| `config.effective` | node.project-config-files | NodeJS　项目环境读取同一路径 .flyenv，未改保存无副作用。受控进程在实际启动目录回报独立的环境标记。通用配置由用户命令消费，不强制重启所有项目。 |
| `logs.rotate` | node.project-documents | NodeJS　按 stdout、stderr、Audit 切换。追加、截断和同名轮转后读取新内容，100 KiB 多字节数据不破坏后续定位，清空只作用于确认目标。 |
| `tasks.owner` | node.project-foreground | NodeJS　离页仍由原模块持有任务，重挂不重复执行。共用控制器检查同资源互斥和独立操作，退出后回收。替换无效的运行文件后，另一个服务和原有 PID 未受影响。控制器测试检查重复请求仅派发一次，停止失败不进入重启，销毁后迟到结果无提示。 |
| `tasks.partial` | NV3 | NodeJS　分步操作分别检查写入、刷新及重试。刷新失败不重播已经完成的操作。22.14.0 取消时 24 仍独立完成。占用发布目录保留 foreign，重复请求返回忙，旧回执或仍绑定环境时拒绝卸载。 |
| `terminal.session` | node.project-foreground | NodeJS　TerminalProviders 共享探针及实际 PTY 测试使用相同 key、不同所有者，隐藏重连能读到原会话，停止一条不影响另一条。 |
| `cache.restart` | node.installed-runtimes | NodeJS　同一私有根由独立进程重新枚举。冷、暖、替换一个候选后，累计探测次数分别为 [1,1]、[1,1]、[2,1]。第二份未修改的程序未重跑。 |
| `wire.contract` | node.runtime-entry | NodeJS　核对 src/modules/Nodejs/Module.tsx 对应的注册和实际桥样本，标准请求、旧客户端和可信专属路由分开测试，错误请求与旧代结果不能替换有效状态。 |

## 不适用的入口

- `tool` NodeJS 登记为语言组模块，未提供独立工具箱卡片、搜索结果和收藏操作。
- `dynamic` NodeJS 没有根据输入文件尺寸生成自适应预览画布的工作流。表格与编辑器的滚动、展开和清空另由交互及视窗测试覆盖。
- `batch` NodeJS 没有批量输入文件与逐件生成目标文件的操作。启动组按项目身份逐项验证，表格多选和查询失败按相应业务用例核对。
- `database` NodeJS 不初始化或接管数据库集群，不存在已有数据目录的数据库接管动作。
- `packages` NodeJS FlyEnv、fnm、nvm 使用 Node 专属控制器，管理器引导命令没有通用软件包目录。
- `upgrade` NodeJS Node 依赖更新针对 package.json，未提供 Homebrew 升级预览。
- `sql` NodeJS 未提供 SQL 连接档案、数据库备份或恢复操作。
- `dependency` NodeJS 没有要求先在另一服务页选实例、再建立关联服务连接的入口。解释器和命令依赖按本模块的实际查找路径验证。
