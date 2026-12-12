# Bun 与 Deno 独立前审

**APPROVED**。审查人 `/root/bun_deno_pre`。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，FlyEnv-Rust 起点 `78b779cca00063d05524fef7468ca8995324069a`。先独立发出五组清单及补证，再与主审回传的清单逐项核实。以下路径相对原版 `src/`，脚本相对仓库根。本次批准 macOS 的实现范围，实际迁移与验收仍待后审。

## 独立清单与对照

1. **BD1 · REUSE · 导航与开关**。`render/components/{Bun,Deno}/{Module.ts,aside.vue,Index.vue}` 均归 language，排序值 19，路由 `/bun`、`/deno`，图标 29 px，内边距分别为 2、3 px。项目、服务、版本管理三个页签，首项中英文用 `host.projectBun` 和 `host.projectDeno`。36e08db5 将项目移到首位。`render/core/Module.ts` 记住会话页签，两个入口都未调用 checkVersion，不因未安装而跳页。模块标记服务和托盘，允许多项目。`LanguageProjects/ASide.vue` 仅聚合服务项目，任一运行即亮，未初始化、无服务项目或操作中禁用并提示。批量启动只按主端口去重，停止运行项，保留单项成功与错误。
2. **BD2 · REUSE · 已安装**。`ServiceManager/base.vue` 创建即取版本，提供自定义目录、刷新、目录定位、错误提示、备注、PATH 状态与别名。`ServiceManager/EXT/index.vue` 的 macOS 操作为 PATH 与别名，删除走版本来源。服务表不提供运行时启停或项目版本切换。`fork/module/Version/index.ts` → `fork/module/{Bun,Deno}/index.ts` → `fork/util/Version.ts`。按各自目录、系统目录及 which 真实路径搜索一层，应用与匹配 Cellar 子树两层。依次检查目录本身、bin、sbin，按真实二进制去重，同版异路径保留。程序父目录执行 `--version`，合并输出。Bun 取首个 2 至 5 段数字，Deno 取 `deno ` 后到下一空格间的版本，不能误取 V8、TypeScript 版本。降序排列，失败保留诊断且排除项目选择。沿用现有分层缓存，验收两进程命中、文件替换失效、失败可重试、旧批次迟到。
3. **BD3 · ADAPT · 来源与安装**。`VersionManager/{index.vue,setup.ts}` 默认 Static，记忆各模块来源。[Bun Releases](https://github.com/oven-sh/bun/releases/) 和 [Deno Releases](https://github.com/denoland/deno/releases/) 分别提供跳转。仅 Deno 额外显示 Homebrew，`brew search -q --formula "/^deno$/"` 后取 brewInfoJson。源码有 Deno.portinfo，但两者显式关闭 MacPorts，SDKMAN 默认关闭。按原版把包管理器操作交给管理器，FlyEnv 无第三方构建流程。
   - `fork/BaseManager.ts` 分派到模块，`fork/module/Base/index.ts` 经代理 POST 至 `https://api.one-env.com/api/version/fetch`，app 为 bun 或 deno，os 为 mac，arch 为 arm 或 x86，超时 30 秒。`Cache/<id>-<版本>.zip` 与 `AppDir/<id>/<版本>/<id>` 分别决定已下载、已安装。核对行名、下载地址、刷新、缓存重判、进度、取消、损坏重试、确认移除和最终磁盘状态。
   - Bun 在解包后提升子目录，macOS 的 binXattrFix 失败可继续。6431b2da 增加 `bun completions`，固定提交使用所装程序且 cwd 为其父目录，失败仅警告，已成立的安装保留。Deno 直接解包，binXattrFix 异常向上传递，无补全命令。后审需用隔离 HOME 核实副作用、不可用程序、两者不同终态及重开状态。
4. **BD4 · REUSE / ADAPT · 项目**。`render/components/LanguageProjects` 的行为由两个模块共享。
   - `index.vue`、`Project.ts`、`ProjectEdit.vue` 按 `flyenv-<id>-projects` 单独存储，搜索路径、备注和版本。未激活且当前模块已满三项时改显示授权锁，新增动作再次检查。支持排序、复制路径、打开目录、Terminal、VSCode、PhpStorm、WebStorm、Sublime。删除确认后先停，失败保留原记录与目录许可，成功移除登记并同步授权目录。筛选后的删除按稳定身份复核，防止把视图索引套到未筛选列表。
   - 默认系统版本、启用服务、命令为空、主端口 3000。可改为具备版本和有效程序的本模块安装项，按完整二进制路径区分。项目目录必填，服务按模式要求命令或执行文件，选择文件可补 `./<文件名>`。环境支持无、指定、文件，另有 sudo、PID 文件、具名配置与日志。两者均无 Node 专属 package.json 抽屉或预设运行脚本。`Project.setDirEnv` 核查数据目录，按 `#FlyEnv-ID-<项目ID>` 合并 `.flyenv`，指定版仅加入存在的根目录、bin、sbin，系统版去掉本项标记，保留其他内容。同步共享授权目录并初始化 shell hook。新建未就绪不加入列表，测试必须隔离授权目录和启动文件。
   - `ports.ts` 校验 1 至 65535，附加端口不得重复或等于主端口。存量错误显示提示，只有有效数字生成 `http://127.0.0.1:<端口>`。无效快捷编辑保留输入且不写入，备注单改免重启。运行时改版本或主端口先停，成功再保存并恢复运行，失败保留旧配置。`LogViewer.vue` 包括 `BaseDir/module-customer/<项目ID>-{out,error}.log` 与自定义项，配置列表非空才有 `ConfigViewer.vue` 入口。
   - `ProjectItem.ts` → `fork/module/LanguageProject/index.ts` → `fork/util/{ServiceStart,MacTerminal}.ts`。手动与组控共享每项启停状态，同向请求合并，反向等待终态。普通启动在项目目录使用 zsh、所选程序父目录 PATH 及项目环境，清除陈旧 PID 文件，未指定 PID 文件时核对本次进程存活。终端运行只对闲置服务项目开放。交互 sudo 必须进可见 Terminal，后台拒绝。无 PID 文件的终端分支仅报告已打开，有文件等待本次 PID。按登记身份停止，失败、超时或旧回调不得误停其他项目或再次启动。保留新版服务监管与文件权限边界。
5. **BD5 · REUSE · 公共消费者**。`StartupGroup/class/StartupGroupRuntime.ts` 的语言候选来自服务项目，按模块、项目 ID、路径与目录存在性重查。`main/core/{mcpToolMetadata,MCPTools}.ts` 可查与安装两个运行时，排除独立生命周期。c9264299 明确模块级配置、日志清单均为空。`Tools/CodePlayground/setup.ts` 与 `fork/module/Code/index.ts` 的 JS、TS 按 Node、Bun、Deno 检查路径，后两者执行 `run <文件>`。这一命令仅适用于代码运行工具。公共消费者分别追踪实际集成和验收。

## 差异与回归依据

主审清单覆盖三页、版本发现、安装来源、项目、进程和公共消费者。对照补入未激活上限、无效版本行、shell hook、显式提权终端、备注免重启、主端口去重、xattr 差异、JS 和 TS 消费范围。主审已逐项接受，核实后无范围分歧。

- 通过 `git log -- <路径>`、`git log -S <符号> --all -- <路径>`、`git show` 核对 36e08db5、6431b2da、96a8f0bf、bae40f9f 和 c9264299。现存 `scripts/language-project-ports-test.ts` 覆盖坏存档、快编取消、等值免写、重复点击不重复报错、端口变更保留附加项、备注免重启、合法链接及 PID 身份停止。其中批量去重和停止边界使用源码检查，仍需实机验证。
- 885e2c2b 删除前的 `043533fa:scripts/` 中，`macos-custom-terminal-test.ts` 核查工作目录、环境、引号、显式 sudo、PID 和临时 AppleScript 清理。`renderer-operation-boundaries-test.ts` 核查数据目录、项目环境、目录授权与 shell 初始化调用链。`startup-group-test.ts` 核对路径移动和缺失。`bin-version-cache-test.ts` 核查指纹、持久化和失效，`version-manager-online-cache-test.ts` 核查缓存命中后重验磁盘安装状态。这些是共享路径断言，不能代替两种运行时实测。
- 本次只读原版源码、历史和测试，未运行原版脚本、第三方安装、服务或 AppKit。实现后须用隔离数据根和真实 macOS 正常入口核对上述正反例、任务跨页与退出回收、重开持久化。视觉后审按同一窗口尺寸、数据、主题、语言和运行状态对照原版，覆盖中文输入、焦点、键鼠、菜单和反馈。
