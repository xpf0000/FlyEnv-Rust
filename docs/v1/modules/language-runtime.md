# 语言和运行时

本工作包对照 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Native 起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加当时工作区。原始盘点、分工、长任务所有权和回收条件见[前审总表](../reviews/language-runtime-parity-pre.md)，受影响文件的起始摘要见各项前审。以 macOS arm64 为验收平台。PHP 与 PHP-FPM 排除在本轮之外，原有消费者使用的公共接口保持默认行为。

## macOS 安装扫描与用户配置

默认扫描使用原版的单一 RunPath，保留 PATH、自定义目录及各模块的专用来源。Rust 还遍历 `app/rust/<版本>`，Flutter 的静态包跟随所选根。Node 版本管理读取同一来源的安装和 `env/node`，保留隔离配置的删除限制。服务页对失败项显示命令、进程输出及退出状态，失败项不能绑定项目。Node 的用户配置取自 `~/.npmrc`，独立于服务页的版本选择。

原版 `Tool/path.ts` 和 `ServiceManager/EXT/store.ts` 会把 RunPath 下 `env` 里的链接与系统 PATH 分开识别。macOS 正式窗口在现有命令查询中返回可显示的 `desktopPaths`。按命令、命令目录、安装根、bin 和 sbin 比对，Python 另认两个解释器链接。服务表中旧版设置的环境为蓝色，单纯继承 PATH 的为橙色。Maven 本地页的版本路径仍按 PATH 高亮。新版本的受管选择优先于旧目录下同名链接。

旧标记只影响显示。旧版按目录或命令命中时可以清除旧链接，新版保留现有的目录归属验证，只对新版建立的绑定执行增删，确认框写明本次动作。不接管旧链接和无标记的终端导出。移除新版绑定后，未改变的旧链接会重新显示。

复核材料见[增量前审](../reviews/language-runtime/app-dir-pre.md)及[临时 HOME、真实二进制与双端截图](../evidence/macos/language-runtime/app-dir/checks.md)。本轮排除 PHP 和 PHP-FPM。

## 正式入口

原版路径相对 `src/render/components`，新入口相对 `src/modules`。验收从侧栏进入，再按页签访问。普通项目的启动、版本、日志及配置都绑定具体项目。服务表展示已装运行时，不能把它当成项目列表，也不能在这里增加单版本启停。

| 模块 | 原版目录 | Native 入口 | 来源与专属检查 |
| --- | --- | --- | --- |
| Bun | Bun | [Bun](../../../src/modules/Bun/Module.tsx) | Static，bun 和 bunx，项目绑定与离线删除 |
| Deno | Deno | [Deno](../../../src/modules/Deno/Module.tsx) | Static、Homebrew，分别核对版本与项目 |
| .NET | DotNet | [DotNet](../../../src/modules/DotNet/Module.tsx) | Static、Homebrew、MacPorts，SDK 目录版本与无效目录，9 和 10 共存 |
| Erlang | Erlang | [Erlang](../../../src/modules/Erlang/Module.tsx) | Homebrew、MacPorts，erl 与 BEAM 版本 |
| Flutter | Flutter | [Flutter](../../../src/modules/Flutter/Module.tsx) | 首项 General，项目、服务、版本、Android。选 SDK、频道、诊断、依赖与创建编辑 |
| Go | GoLang | [Go](../../../src/modules/Go/Module.tsx) | Static、Homebrew、MacPorts，独立 GVM 列表与当前版本、项目创建 |
| Gradle | Gradle | [Gradle](../../../src/modules/Gradle/Module.tsx) | 服务、版本，Static、Homebrew、MacPorts、SDKMAN，无项目页 |
| Java | Java | [Java](../../../src/modules/Java/Module.tsx) | 项目、服务、版本、Maven。JDK 和 Maven 各自有 Static、Homebrew、MacPorts、SDKMAN，Maven 首选 Local |
| NodeJS | Nodejs | [Nodejs](../../../src/modules/Nodejs/Module.tsx) | 内置版本、fnm、nvm、.npmrc、项目创建、package.json、脚本和依赖更新 |
| Perl | Perl | [Perl](../../../src/modules/Perl/Module.tsx) | Homebrew、MacPorts，perl 的版本输出和安装根 |
| Python | Python | [Python](../../../src/modules/Python/Module.tsx) | Homebrew、MacPorts，虚拟环境、别名、首个有效解释器与模板 |
| RoadRunner | RoadRunner | [RoadRunner](../../../src/modules/RoadRunner/Module.tsx) | Static，专属配置及启动预设，另核对获准的 MCP 服务和默认 HTTP 实例 |
| Ruby | Ruby | [Ruby](../../../src/modules/Ruby/Module.tsx) | Homebrew、MacPorts，逐发行线识别已装状态 |
| Rust | Rust | [Rust](../../../src/modules/Rust/Module.tsx) | Static、Homebrew、Rustup 工具链与默认切换 |
| Swoole CLI | SwooleCli | [SwooleCli](../../../src/modules/SwooleCli/Module.tsx) | Static，扫描、附属文件、脚本预设和项目环境 |
| Zig | Zig | [Zig](../../../src/modules/Zig/Module.tsx) | Static、Homebrew、MacPorts，版本、命令、项目与删除 |

Maven 通过 Java 的第四个页签进入，独立持有安装目录、来源缓存和备注，SDKMAN 在版本来源中切换。参考[原版专项盘点](../reviews/language-runtime/special-original.md)、[八项运行时盘点](../reviews/language-runtime/runtimes-original.md)、[共享入口](../reviews/language-runtime/shared-original.md)和[文件面板补审](../reviews/language-runtime/shared-files-scope.md)。

## 共有行为和差异

- 已装表保留路径、备注、环境、别名和行操作。版本纯文本。有效偏好按原值恢复，首次确认为空才存首个有效项。明确选择的卷暂时失联时只回退当前显示。坏行只显示能核对到的本次信息，不能作为 PATH、别名、删除或启动的凭据。
- 备注使用模块、原始版本、规范化可执行文件路径和安装目录四项。兼容旧路径键，新写入只消费所编辑的旧记录。原版会在刷新时清理消失的记录。Native 保留离线、损坏及归属不确定的数据，避免外接卷断开时丢失用户备注。仅在受管删除完成后清除同一身份。删除失败不清理，删除成功但备注写入失败时单独报错。
- 目录编辑在增、换、删时保存，变更后关窗刷新对应列表。原版 `customPath.vue` 的 600px 声明被 `style/index.scss` 的 `.host-edit.custom-path` 覆盖，实际宽 500px。别名弹窗单独量测。PATH 由已核验的可执行文件记录标识。旧版还会以同一安装目录识别路径，Native 仅允许绑定的实际文件撤销其持有的环境项，避免同目录不同程序误删。
- 项目编辑与快编按两条原版保存链处理。完整编辑遵循停止、持久化、按需重启的顺序。快编仅在有效运行参数变化时重启。停止失败保留原数据，保存后重启失败保留已提交修订并可重试。终端授权绑定这次显式操作，不允许后台发起授权。进程回收校验所有权，不据磁盘上的单个 PID 停进程。
- 普通项目环境路径按钮继承原版 `chooseRoot('envFile')` 的目录模式。RoadRunner、Swoole CLI 保持文件模式。原版读环境变量仍按文件处理，目录不会提供环境内容，可手工填入文件。建议原产品另行统一选择与读取规则。配置、日志的外部访问保留原生文件授权和项目根校验，拒绝路径替换、链接、并发覆盖及未授权的越界写入。
- 配置加载自选文件后，用导入内容与编辑值做比较，仍以原始文件的磁盘修订检查冲突。原样保存跳过写入，编辑后才写回原目标。配置与环境使用独立筛选扩展，另存建议名来自 `apache-custom.conf`。在 macOS 上由 AppKit 按筛选扩展补后缀。没有默认配置的项目抽屉保留禁用控件，避免请求全局模板。
- 版本表缓存、刷新、发行版与安装目录的来源绑定由模块提供。已知本地收据的卸载先解析本地身份，确认后再校验。拒绝换包、换目录和无有效收据的删除。活动安装和正在运行的项目分别持有其资源，离页不等于取消，迟到响应不能回写新页。
- 在 macOS 上，Bun、Deno、.NET、Flutter、Go、Gradle、Java、Maven、RoadRunner、Rust、Swoole CLI 和 Zig 的 Static 安装从有效缓存解包时显示 100%。发现坏缓存后先清除旧进度，再按原来源重新下载。成功或失败按原流程刷新版本目录并扫描安装，明确取消不触发这轮刷新。Node 使用[独立的版本行](../evidence/macos/language-runtime/node/transfer.md)，未知总量不显示百分比。
- 原版若干发布者通过 binXattrFix 处理 macOS 文件属性。Native 从归档内容创建受管文件，不在既有文件上清除扩展属性。Bun、Deno、.NET 各用带隔离标记的缓存副本核对源和目标，未对用户下载的原包或已有安装更改权限。完整的 Rust 预编译树可在没有 install.sh 时发布，缺少有效 rustc 或 cargo、失败脚本或脚本链接均被拒绝。
- Flutter 的 General 和 Android 页共享诊断请求。界面超时后可以重试，较早请求的完成事件不会移除较新的请求。普通项目里 flutter 指向所选 SDK 的启动器，dart 由同一 SDK 的 bin 目录解析。[实窗结果](../evidence/macos/language-runtime/flutter/doctor.md)含报告复制与重启后重新核对版本。
- 管理器和创建命令只在原版注入代理的步骤传入配置。切换默认版本和管理器自身初始化分别按原入口处理。Node 脚本保留受管终端和单独的命令参数，避免把包脚本名当成任意 Shell 语句。更新依赖时保留分组、修订检查及凭据边界，防止同名依赖和外部修改被覆盖。
- 代码演练场的历史调用保留在行为盘点。[V1 范围](../GOAL.md)已明确移除此入口，不据此新增代码执行页面。保留 Gradle 专有目标、Ruby 独立端口标识、私有 PID 和文件保护。原版 SDKMAN 复制操作会将 Gradle 候选误标为 Maven，沿用 Native 起点的 Gradle 命令，避免粘贴后修改错误的软件。项目强制依据见 [AGENTS.md](../../../AGENTS.md) 的安全与数据保护条款。

## 证据

按[macOS 复现记录](../evidence/macos/language-runtime/README.md)区分正式窗口、原版渲染、真实发行包与受控外部输入。各模块独立执行目标门禁。对不具备系统证据的条件保留待验标识。Windows 和 Linux 沿用历史记录，本轮 macOS 结果不适用于其他系统。
