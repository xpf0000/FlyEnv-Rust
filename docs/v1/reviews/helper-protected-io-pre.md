# Windows 受保护文件读写补充独立前审

审查人 `/root/pre`。2026-12-28 08:12 起按北京时间从原版正式入口独立追查，先核实读、保存、导入、导出、目录清单与授权动作，再反查 Rust 起点和正在接入的 Windows 路径。已将初步结果分次提交给主实现者。未依据主清单或后审结论。以下 IO01 至 IO06 为本文内的追踪编号。

原版 `../FlyEnv` 的 master 与 HEAD 为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，工作区干净。新版 main 的 HEAD 为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。两仓库均查过 `git status --short --branch` 和 `git rev-parse HEAD`。新版已有多项并行修改，08:19 观察到 359 处修改、2 处删除、149 个未跟踪文件。以下以固定提交的源码判定起点，另标明本次看到的在途实现。没有将本次状态当作整个工作包的起点。

仅审查源码、提交差异和回归断言。未构建、运行原版脚本、启动 NSH、操作真实窗口、提权或改写系统文件。文中的预期和建议处置不能充当运行证据。

## 先看能否进入授权

| 场景 | 原版触发授权的必要条件 | 新版需守住的边界 |
| --- | --- | --- |
| IO01 现有项目环境抽屉 | 普通读与文本保存遇到访问拒绝，且文件通过运行根校验，受控重试仍拒绝 | 固定项目文档和真实修订。应用数据根内受既有保护，根外无通用授权依据 |
| IO02 Windows 版本设置 | 改已有文件前严格读，写入有明确成功响应。受控动作仍受同一根约束 | 不得用空文本代替失败读取。失败不能继续注册新项目或给目录授权 |
| IO03 目录清单与 Bash | PowerShell 清单、Bash 清单、Bash 运行脚本和用户配置全程普通权限 | 必需项失败与伴随项告警分开。清单中的目录不成为帮助程序允许根 |
| IO04 PowerShell 集成 | 固定运行脚本与两个标准配置目标一起进入专用动作，普通执行权限不足才可升级 | 与通用文本写隔离。保留原账户 Documents、幂等、选项合并与失败边界 |
| IO05 文本导入与导出 | 选定文件后的普通读与写可进入受控动作，选择本身不赋予权限 | 自定义导入有真实受控读取场景。通用导出拒绝整个应用数据根，不能绕过 |
| IO06 二进制下载 | Windows 首次直写失败可进入固定二进制动作。内部校验及普通重试后仅访问拒绝允许升级 | 通用媒体导出同样拒绝数据根。图片压缩预览单独检查输出范围。批量任务无此授权 |

## IO01 · 从项目行打开环境文件

原版路径相对 `../FlyEnv`。从语言项目表格的操作列进入，`src/render/components/LanguageProjects/index.vue:243–305,498–509` 在运行终端与复制目录之间放置项目环境项。传项目目录下固定的 `.flyenv`、扩展名 ps1 和模块类型。该项独立于有 configPath 才出现的项目配置项，也不读取启动命令的 envFile。

`src/render/components/LanguageProjects/config.vue` 是无默认标题、关闭销毁、宽 75% 的右侧抽屉。顶部关闭和路径，中央编辑器，底部依次为定位、带变更点的保存、载入自定义、另存自定义，后两项成组。工具提示延迟 600 ms。共用 `src/render/components/Conf/setup.ts:92–106,166–181,201–223,234–294,315–362`。

- 首先普通检查存在性，缺失或无有效路径显示配置不存在并禁用。已有文件调用 `fs.readFile`。普通读取最终失败由主进程返回空字符串，所以空显示本身不证明读取成功。定位用系统文件管理器，不写文件。编辑器的默认语言来自 ConfSetup 的 ini，ps1 是另存过滤参数。
- 保存按钮和 Ctrl/Cmd+S 同走 saveConfig。不可用或文本相同直接返回。写成功后才更新基线、清除变更点、按已有服务状态调用 restartService 并提示成功。此处没有注册目录、重装脚本或调用 setDirEnv。失败时不能把草稿计为已保存。重启受服务、当前版本、已运行和忙态等原条件限制。
- 载入和另存见 IO05。原版 loadCustom 会把载入值赋给 config 并重建编辑器，后续保存比较仍使用 config。不能据此把载入文件直接写回项目。新版已有独立草稿、会话代次和保存保护，保留并记录与原版的差异。

## IO02 · 按项目版本创建或更新 .flyenv

原版 `src/render/components/LanguageProjects/Project.ts:42–57,347–433,486–539` 先等数据目录可用，按模块处理 RoadRunner 已有文件端口，然后写项目环境。Windows 先普通 existsSync，再分支。

1. 缺文件且没选版本时新建空文件。已选版本按安装目录本身、bin、sbin 的顺序保留真实存在者。均不存在则报错，不用空配置伪造成功。新文件首行设置控制台 UTF-8，下一行以 PowerShell 单引号字符串将目录前置到当前 PATH，末尾附项目标记。
2. 已存在时使用 `fs.readFileStrict`。原版对全文 trim 后逐行过滤空行和包含本次 `#FlyEnv-ID-<id>` 的行，有版本才追加新行，最后以 LF 拼接。不会给已有文件补新文件头。取消选版仍应保留其他行。原版按子串过滤存在误伤同前缀 ID 或手写文字的风险。保留新版按受管行和完整标记匹配的保护，反例要含相近 ID 和手写注释。
3. 版本目录要求完整盘符路径或完整共享路径，拒绝相对目录、控制字符和分号。单引号按 PowerShell 字符串规则加倍，美元号和反引号按数据处理。路径条目校验不能代替目标文件的授权校验。
4. 读写失败或取消时提示并抛出，中断本次目录登记。成功后依次保存目录、重新初始化清单、清单成功后才初始化 Shell。清单或 Shell 未完成时仅撤销本次新增目录并尝试重同步，已登记目录保留，已经写好的 .flyenv 不回滚。原版该分支只在返回未就绪时执行，不能承诺所有存储异常都自动回滚。

**调用者顺序有差别。** `Project.ts:179–214,271–294,319–345` 中普通新增等待 setDirEnv 成功才插入并保存项目。完整编辑确认停止后先更新并保存项目，再异步设置环境并按原运行状态启动，停止未确认不提交。删除确认停止后移除行和目录、重同步清单，不删除环境文件。`index.vue:575–609` 快编先保存，版本变化或 RoadRunner、Swoole CLI 分支才发异步更新。`src/render/components/Flutter/CreateProject.vue:524–548` 在 SDK 创建成功、用户选择加入时先保存项目，再调用 setDirEnv，另有独立保存目录分支。`Flutter/EditProject.vue:533–545` 同样先保存项目。不得把普通新增的失败回滚扩大到已完成的 SDK 创建或所有编辑。

## IO03 · 目录清单和 Bash 全程普通权限

`src/render/components/LanguageProjects/setup.ts:8–17` 按模块首次建 Project 时分别初始化目录和项目列表。`Project.ts:295–318` 等数据就绪，读取 localForage 的 `flyenv-projects-dirs`。取值失败清空内存列表并返回 false，没有记录直接返回 true，空数组仍要同步。Windows 发送 JSON 数组。首次打开、删除后重同步清单与项目保存后的安装是不同事件。

`src/render/components/Tools/ShellInitController.ts:69–96` → `src/fork/BaseManager.ts:355–365` → `src/fork/module/Tool.win/init.ts:108–121` → 同目录 `GitBashIntegration.ts:7–24`。Windows 验证字符串数组，过滤带控制字符的目录并告警，普通权限创建 `dirname(AppDir)/bin`。先将过滤后数组编码为 JSON 写 `.flyenv.dir`，失败结束且不尝试第二份。再将同一数组按 LF 拼接并追加末尾 LF 写 `.flyenv-bash.dir`，失败仅返回 degraded 警告。空数组分别得到 `[]` 和单个换行。IPC 进度不终结，结束移除监听，相同目录告警去重，恢复成功清空上次告警。

`GitBashIntegration.ts:26–98` 的 `bin/fly-env.sh`、用户 .bashrc 与登录配置全部普通读写。登录配置按 .bash_profile、.bash_login、.profile 找首个存在文件，都缺失才用 .bash_profile。只将 ENOENT 视为缺失，先验证两个文件标记再改，保留块外内容，未变化不写。倒置、单边或重复标记拒绝。集成失败由 init.ts 记警告，不阻断后续 PowerShell 动作。

`static/sh/Windows/fly-env.ps1:5–45` 按当前目录与缓存的 JSON 清单匹配，命中且满足切换条件才由用户终端加载 .flyenv。`static/sh/Windows/fly-env.sh` 重新检查 Bash 清单、解析适用的 PATH 赋值、目录切换时移除自身注入项。禁止将用户项目文件交给帮助程序执行。清单只决定终端自动加载范围，不能被当作提权许可。

## IO04 · 唯一的 Shell 集成授权动作

`src/fork/module/Tool.win/init.ts:62–106,123–260` 与 `src/render/components/Tools/ShellInitController.ts:34–67,98–127` 各自合并正在进行的初始化。环境同步尽力执行。固定系统 PowerShell 仅在 CurrentUser 为 Restricted 时尝试调为 RemoteSigned，失败告警，成功状态可复用。读取随包运行脚本，尝试 Bash 同步，再按原账户 Documents 构造两个标准目标。Documents 可重定向，不得按提权后的账户、主目录猜测，也不额外要求上级目录属于当前用户。

- 专用 `tools.installFlyEnvPowerShellIntegration` 只接受一个对象。脚本限运行根直接下的 `bin/flyenv.ps1`，内容为随包脚本的规范 Base64，解码非空且最多 1 MiB。业务请求提供 WindowsPowerShell 下 Microsoft.PowerShell_profile.ps1 和 PowerShell 下 Profile.ps1。验证器要求至少一个目标且 edition 不重复。缺发现结果报错。拒绝替换文件名、越过原账户 Documents 或重解析点。
- `src/shared/WindowsHelperFallback.ts:676–766,1899–1924`、`src/shared/WindowsPrivilegeOperation.ts:185–221,243–269` 表明该动作需要先按普通权限执行，访问拒绝且当前未提升才进入已选的 UAC 或帮助程序。执行策略修复、目录清单与 Bash 文件失败不会各自发起这个动作。
- `src/helper-go/module/tool.go:434–541` 和 `src/helper-go/utils/whitelist.go:585–642` 对照固定脚本、标准文件、批量准备、编码与标记协调。脚本与每个请求的 profile 必须各返回 updated 或 unchanged。遗漏目标或错误状态均不能宣告就绪。非致命警告对应 degraded，仍为已完成。明确不可用由公共提示负责，控制器不重复展示底层管道错误。

## 通用动作从拒绝到系统结果

**第一层。** `src/render/util/NodeFn.ts:26–35,239–255,280–305` → `src/main/core/AppNodeFn.ts:538–566,600–670,700–763`。Windows 首次普通读或文本写成功直接返回，不要求路径处于应用根内，不检查帮助程序、令牌或偏好。普通读与严格读都是 EACCES 或 EPERM 后才尝试 `tools.readFileByRoot`。最终失败前者给空串，后者返回结构化失败并在 renderer 抛错。文本写同样仅遇这两类拒绝转 `tools.writeFileByRoot`，只有 true 才算成功，旧 false、错误对象及取消均须失败。二进制例外见 IO06。existsSync、stat、access、mkdirp、copy、copyFile 和 fs_remove 自身没有升级路径。不能把普通检查失败等同于可授权。

**第二层。** `src/fork/Helper.ts:298–301,326–355` 生产 provider 先路由，不依赖旧 fallback。`src/main/utils/ServerPath.ts:121–128` 将 BaseDir 和 AppDir 设为 runpath 下的 server 与 app。`WindowsPrivilegeOperation.ts:39–68,164–269` 只从二者的父目录去重取得运行根。选择器、项目路径、Shell 清单和安装版本位置均不能新增根。显式空根不会回退到按 FlyEnv 目录名猜测。原版通用验证另认真实系统目录下的精确 hosts 文件。新版必须保留系统 Hosts 独立确认、摘要和所有权保护，不得借本工作包导入或导出绕开已有专用动作。

`WindowsHelperFallback.ts:292–351,363–379,442–447,535–588,658–673,775–808,2104–2119` 先验证固定动作、参数个数和类型。读为一个路径，写为路径和文本或规范 Base64。路径限定完整盘符或共享路径，按目录边界比对，拒绝设备名、根目录、歧义尾点或空格、控制字符、父级跳转、备用数据流、敏感系统目录与链接。普通重试前再验证，写入会建父目录再复核，UAC 等待后再查整条路径的重解析点。普通重试成功不探令牌。仅仍有 EACCES、EPERM 或结构化 windows_permission_denied 且当前未提升，才能解析授权方式。普通权限能完成就立即返回，已提升仍失败不再申请。ENOENT、EBUSY、EIO、ENOSPC、参数错误、根外路径不触发选择。

**第三层。** 选择说明仅展示目标路径或专用脚本及配置目标，见 `src/shared/WindowsPrivilegeReason.ts:108–161`。UAC 使用独立动作通道，`WindowsElevation.ts:34,176,272` 对脚本等设置 8 MiB 上限。帮助程序按原 SID、实例、允许根和签名通道执行，`src/helper-go/main.go:738–759,869–932` 的 1 MiB 是完整请求上限，不等于解码后文件可用大小。`module/tool.go:169–217,543` 与 `utils/whitelist.go:424–439,487–536` 再查允许范围及安装目录保护。不得把旧兼容入口的临时脚本或通用文件复制机制扩展成公开提权接口。已派发写入遇超时、断连、错误响应或身份改变，不能切换方式重放。

## IO05 · 文本导入、另存与旁路操作

- `Conf/setup.ts:201–223,315–337` 自定义载入使用原生单选，普通 stat 后大于 5 MiB 拒绝，再用普通 fs.readFile。另存将当前编辑器内容写往保存面板的目标，不改绑定。原版默认文件名 apache-custom.conf，过滤用调用方 fileExt。取消不读写。`src/render/components/Tools/Json/Index.vue:281–333` 筛选结构化文本，直接普通读，保存当前输出区内容并在成功后提示和定位。PHP 混淆工具 `Config.vue:60–113` 的配置导入和导出同理，限 5 MiB 的检查只作用于导入。其 `Index.vue:198–215` 选择 PHP 输出仅记录目标路径，不等于通用文件写。
- `src/render/components/Host/Index.vue:37–58,166–168,210–317` 更多菜单在没有站点时禁用导出。有站点时先写 hosts-custom.json，成功后才按 ID 查实际 vhost 并按名称分别尝试复制 Apache、Nginx、rewrite 文件。只有 JSON 文本写有上述路由，附属文件存在检查和 copyFile 全程普通权限，原版不等待这些复制才提示。反向导入先经普通 stat 和 5 MiB 检查，再读 JSON、写 host.json 和尝试附属复制。
- `src/render/components/Podman/compose/composeBuild.vue:323`、`Podman/container/containerCreate.vue:351` 的明确文本写可走受控路径。`Podman/class/Container.ts:224–241` 与 `Podman/class/Image.ts:67–84` 的 tar 由终端命令生成，无此授权动作。不能因为出现保存面板就给整条导出流程提权。

## IO06 · 二进制导出

原版 `src/render/core/AppTool.ts:3–14` 和 `src/render/components/Tools/Index.vue:275–287` 按 Module.ts 发现和筛选工具。以下四项正式工具均未排除 Windows，另有站点共用二维码。操作路径相对 `src/render/components`。

| 正式入口 | 送出数据与边界 |
| --- | --- |
| `Tools/Base64FileConverter/index.vue:19–39,95–118` | Save file 去除数据 URL 前缀后保存。反向从文件生成 Base64 由普通文件对象与 useBase64 完成，不调用特权读取 |
| `Tools/QRCodeGenerator/index.vue:26–44,95`、`Tools/WifiQRCodeGenerator/index.vue:34–52,151` | 下载当前二维码 PNG，默认 qr-code.png。授权原因和日志不含 Wi-Fi 配置、图片或编码内容 |
| `Host/Qrcode/Index.vue:1–83` | 普通站点、Tomcat、HttpServe 列表共用弹层，悬停 1000 ms，宽 264 px，预览 240，下载重新生成宽 300、边距 1 的 PNG |
| `Tools/ImageCompress/setup.ts:244–278` | Base、Compress、Effects、Texture、Watermark 预览下载传本次结果，按格式给默认扩展名。批处理、备份和覆盖原图没有通用二进制升级依据 |

以上保存面板取消或目标为空直接结束。`AppNodeFn.ts:544–566` 先解码并普通写字节，Windows **任何首次写入失败**都尝试进入 `tools.writeBufferBase64ByRoot`。例如根内父目录缺失时，内部普通建目录和重试就可能完成，不能直接弹 UAC。受控动作允许空串，其余要求规范 Base64、正确补位、不夹空白，回编码一致。UAC 按字节写入，Go 按标准 Base64 解码，不能将文本写成二进制文件。原版反例是主进程失败返回 false，而 createIPCCall 直接 resolve，调用者的 then 仍可能定位文件。保留新版失败反馈和写成后才定位的保护，记录该差异。定位失败不重写已导出内容。

另从实际输出端排除两条容易误判的路径。`src/fork/module/Image/ImageCompressTask.ts:1027–1078` 直接用普通 mkdir、copyFile 和图像处理器的 toFile 完成批处理。`src/fork/module/Php.win/index.ts:568–593` 直接写缓存配置并启动已选 PHP 执行混淆，目标由该进程生成。两者均不能因为预览下载或工具配置能授权而升级。

## Rust 反查与处置

1. **保留项目保护。** 起点 `crates/core/src/language_projects/documents.rs:84–98,162–216,240–334` 固定环境文档、项目 ID、种类、索引、路径与修订，拒绝受保护应用目录。起点同目录 `environment.rs:69–110` 自动更新也先调用 permit_user_file。按 `crates/shared/src/managed.rs:15–29` 和各模块的 ManagedDirectory，owner.path.parent() 即应用数据根。普通项目文件与可升级根在该保护下没有交集。外部用户项目可依普通权限读写，拒绝后不得将项目追加到根清单。不得通过另选 configPath、日志或伪造旧 key 读取受保护文档。起点 `crates/application/tests/project_actions.rs:303–393`、`tests/wire/language_projects.rs:41–43`、`crates/core/src/language_projects/environment_tests.rs` 提供反例。新版读失败要保留错误，禁止空草稿覆盖。
2. **复用项目与集成链。** 本次在途 `crates/application/src/composition/windows_projects.rs`、`crates/core/src/windows_installations.rs:109` 及 `windows_installations/projects.rs` 为多个语言模块提供正式项目入口。Node、Python、Go、Java 另见 composition.rs。`src/components/LanguageProjects/{ProjectMenu,ProjectFiles}.tsx` 连接公共配置页。复核 `crates/core/src/language_projects/{environment,windows}.rs` 的创建与编辑顺序、`shell/mod.rs` 的清单账本和 `shell/bash.rs` 的普通文件写。专用安装在 `crates/application/src/windows_privilege/coordinator/shell.rs`。待首次选择时只保存本次任务，恢复须再核项目和环境修订，不能持锁等待用户或重复执行已提交步骤。已有清单归属保护和冲突拒绝继续生效。
3. **自定义读与导出分开。** 起点 `ext/flyenv-native/src/lib.rs:465–477,506–531` 的 import_config 与 import_json_converter 使用原生选择器，`crates/application/src/lib.rs:614–617` → `crates/core/src/files.rs:175–243` 保留 5 MiB、普通文件、身份、编码和并发变化检查。读操作没有导出时的整根禁止。已选且合规的根内文件普通读被拒才有受控读取依据。只能在既有原生选择与主进程绑定的目标中适配，禁止暴露任意路径。保留 `src/components/Conf/index.tsx:135–162` 的编辑会话及输入代次，取消或迟到不替换更新后的草稿。
4. **通用导出不扩权。** 起点 `ext/flyenv-native/src/lib.rs:59–119,533–606,622–651` 由原生保存面板选目标，`crates/application/src/lib.rs:595–604` → `crates/core/src/files.rs:245–291` 的 export_config 和 export_bytes 拒绝应用数据根，保留普通文件、原权限、临时文件同步和新建防覆盖。根内拒绝不能转授权，根外普通写拒绝也不满足原版运行根条件。核 `crates/core/tests/config_exchange.rs` 及 application 测试 caddy_service、franken_catalog、tomcat_sites。根目录别名、大小写和链接不能破坏保护。
5. **图片预览单独核实。** 起点 `crates/modules/tools/src/lib.rs` 传 Tools 的受管子目录给 Images，`image_compress/mod.rs:262–286` 用该子目录限制输出，和通用导出的整个应用根不同。`src/modules/Tools/ImageCompress/Controller.ts:216–224` 将选择路径和 previewId 交给专用操作。若适配原版许可范围内的下载，必须核实原生选择、当前预览代次、实际字节和扩展名，不能将 renderer 传来的 path 当作授权或将批量写转入此分支。没有新版正式入口的工具配置和仅限特定平台的共用二维码应另核，不能凭函数存在宣告覆盖。

## 历史与独立复验

已查按路径的提交历史、按符号的 `git log --all -S` 和下列实际 diff。原版 `d713dc4b` 避免不存在的配置触发安装提示，`66e242ef` 将 Base64 的受控动作与文本写分开，`42dce943` 引入 PowerShell 集成动作，`f84aed13` 增加严格读取、结构化写失败、固定运行根及项目路径字面量，`6bc96ed0` 分开必需的 PowerShell 清单和可降级的 Bash 集成。

- 固定原版的 `scripts/windows-git-bash-test.ts:12–64,114–166` 查幂等、畸形块保留、目录清单部分失败、控制字符过滤、路径顺序和切换。`scripts/windows-helper-path-args-test.ts:24–26` 查越界参数。`src/helper-go/module/flyenv_shell_test.go` 查重定向、编码、批量、标记和遗留块。另核 `src/helper-go/utils/{allow_roots_windows_test,health_windows_test,whitelist_test}.go` 的 ACL、实例允许根、目录名回退与链接。
- 原版已删除的用例最后同在 `043533fa41973ca81e9bb3863a99314fb637bbe3`，随后 `885e2c2b` 删除。用 `git -C ../FlyEnv show 043533fa:scripts/windows-privilege-routing-test.ts` 查看 91–170 行的普通重试、重复校验、错误分流和 BOM。再查同提交 `windows-privilege-choice-test.ts:198–306,379–395`、`windows-helper-fallback-plan-test.ts:223–275`、`flyenv-shell-integration-test.ts:65–94,122–133` 和 `site-data-directory-test.ts:38–46`。旧 fallback 测试只用于输入约束，不作为现行生产路由的依据。
- Windows 实测先记录普通文件动作、令牌查询、首次选择、UAC、帮助程序、写成、目录登记、文件定位各自次数。分开运行普通可写、受管根内拒绝、同名根外拒绝、已提升仍拒绝、父目录缺失、锁冲突、非法 Base64、等待中更换目录或文件、选择取消、发送后失联和跨页迟到。分别断言原字节、草稿、登记与权限偏好。授权说明和日志中不得包含正文。
- 同一项目用含手写内容、相近 ID、非 ASCII、引号、无版本和已消失版本的样本，分别操作抽屉、普通新增、快编、SDK 创建和删除。将两个清单依次替换为不可写目标，比较失败、降级、后续动作及再次同步。选文件后取消与覆盖后取消分别检查。按相同语言、主题、窗口与数据对照菜单、75% 抽屉、工具顺序、变更点、失败提示、导出后定位和重新聚焦。真实 Windows 授权、系统文件、跨平台界面与上述测试均待执行。
