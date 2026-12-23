# FrankenPHP 服务、版本和配置前审

> 历史服务批次及已移除脚本仅用于追溯，不作本轮门禁。当前范围见[单目标记录](../modules/frankenphp-service.md)。

原版基线 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。Rust 基线 cc90ec3。两套现有 macOS arm64 安装都能从空数据目录启动并实际解释 PHP。

| 原版入口与证据 | 首段核对和后续范围 |
| --- | --- |
| src/render/components/FrankenPHP/Module.ts、Index.vue | webServer 第四序位，typeFlag frankenphp、service 和 tray。四页为服务、版本、配置、日志。安装表的独立 PHP/Caddy 两列各 90px，从同一可执行文件识别三个版本；行菜单可打开目录，Windows 另有编辑 php.ini。首段正式登记安装、服务与各自能力，版本获取/系统托盘须另验。 |
| src/fork/module/FrankenPHP/index.ts、历史 b437993d | Unix/Windows 搜 frankenphp/frankenphp.exe；实际 --version 合并处理两个输出流、解析 FrankenPHP/PHP/Caddy，按文件身份缓存，不能按目录名定版本。验证后才可选用/启动，版本偏好、PID、路径和缓存命名独立于 Caddy。两个不同安装即使版本相同，也应按 bin 区分操作。 |
| Index.vue Manager、fork fetchAllOnlineVersion、brewinfo | 原版列静态下载、macOS dunglas/frankenphp tap；静态 Unix 复制可执行文件、Windows 解包；Port 与 SDKMAN 被关闭。静态安装、自动添加 tap、Windows 下载/兼容留专项。 |
| fork initConfig、Config.vue、两份 static/tmpl/frankenphp*.Caddyfile、历史 494c7bfa | 首次按语言生成 Caddyfile 与 .default，已有配置保留。内置 PHP 的线程、请求限制、php_ini、worker 是原版注释项。全局日志使用 frankenphp/frankenphp.log，100mb/5/720h，两个真实适配器均转为 96MiB；导入独立 vhost/frankenphp/*。首段使用可编辑本产品配置、私有 HTTP 监听，保留用户配置和选中引擎，命名站点另验。 |
| fork _startServer、src/fork/util/ServiceStart.ts、历史 4ce79270、548e4c52、96a8f0bf | 每次先处理 Windows ini 与 fixVHost，再运行精确 bin run --config … --pidfile …，Unix 直接附加 stdout、stderr，Linux 低端口按适配后的真实监听集合交 Helper。首段默认普通用户高端口，需真实 PHP 响应、行切换/组严格归属、配置失败保全和本人启动的孩子退出。 |
| Logs.vue、fork getLogFiles | 日志页按所选版本列启动标准输出/错误两个文件；其公用日志枚举包含独立全局 structured log 和历史启动日志。空启动输出正常，两个通道不得制造文本。 |
| src/fork/module/FrankenPHP/Host.ts、静态 FrankenphpVhost/FrankenphpVhostSSL | #700 分设 frankenphp/frankenphp_ssl，旧数据回落到 caddy/caddy_ssl；使用 php_server、独立 TLS、权限和 *.frankenphp.log。站点导入、Worker、TLS、受托低端口和 Host 写入需独立实际站点回归。 |
| PhpIni.ts、VersionActions.vue、历史 cddf925e/df6ae8e3 | Windows 首次选 development 再 production 并写 .default，按扩展文件存在情况启用；现存 php.ini 不覆盖。Unix 普通列表仅打开安装目录。 |

## 固定原版模板与实际进程核对

在 macOS arm64 运行下列命令，退出码 0。夹具从 Git 读取固定模板，用临时 vhost 目录、单线程、私有 XDG/HOME/PHP 配置和两个高端口。每次真实 adapt、validate、run，并核对 HTTP 200 里的 PHP_VERSION、PHP_SAPI 与 __DIR__、pidfile 等于本人启动的进程、退出后端口关闭。

```sh
python3 tests/parity/verify-original-frankenphp.py --original ../FlyEnv \
  "$HOME/Library/PhpWebStudy/app/frankenphp/1.10.1/frankenphp" \
  "$HOME/Library/PhpWebStudy/app/frankenphp/1.12.2/frankenphp"
```

| FrankenPHP / PHP / Caddy | SAPI | PID / 端口 | 退出码 | stdout / stderr 字节 |
| --- | --- | --- | --- | --- |
| 1.10.1 / 8.4.16 / 2.10.2 | frankenphp | 1028 / 50310 | 0 | 0 / 928 |
| 1.12.2 / 8.5.5 / 2.11.2 | frankenphp | 1057 / 50317 | 0 | 0 / 0 |

前置核对仅覆盖固定原版和两套上游引擎。正常原生窗口、生产注册、并发切换、意外失败、退出回收与 Caddy 实例共存须在实施后用产品路径核对。

## macOS arm64 单目标独立前审

本轮由 `/root/pre` 在取得主清单前从独立仓库的固定提交调查，再与主审交换差异。原版 master 干净。Rust main 起点 7315700bef3dc359b74c63fcaa6499346855b4d7，目标生产代码、测试及证据无未提交修改。以下四份工作区规范是未提交的任务约束，单记原始文件 SHA-256，不计入行为代码 dirty。

- `.agents/skills/flyenv-migration/SKILL.md` `68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44`
- `AGENTS.md` `1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f`
- `FlyEnv-Rust-单模块迁移-Goal任务书.md` `7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2`
- `FlyEnv-Rust-Bidirectional-Parity-Goal.md` `b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315`

### 核实结果和反例

- 入口从 Main、侧栏、Module.ts、aside.vue 到 Index.vue。按 showItem 显隐，第 4 位开关阻止导航，注册分组与托盘。原版 Module.ts 的 checkVersion 在没有当前版本时选第 2 页。ServiceManager 有探测失败提示、双击备注、选中和忙态，PHP 和 Caddy 各 90px 居中，mac 行扩展只打开目录。核对中英文、明暗、800 和常规宽度、侧栏变化、菜单展开和取消、同版本不同二进制及跨页状态。原有两版英文服务与错误页截图不能代替版本管理页和新交互。
- 版本来源从 VersionManager/setup.ts 读取会话选择，初始 Static。Base/index.ts 在 mac arm 用 app=frankenphp、os=mac、arch=arm 请求 one-env，异常返回空列表。安装先用无扩展名缓存，失败清理后重下，再复制、0755、binXattrFix。不得新增第二目录源、解压步骤、可选网络校验或 Linux 权限要求。下载和包操作由所选行及包管理任务持有，换页不能丢失进度，失败和取消后释放，重新扫描不能使旧任务覆盖新行。brewinfo 先查 tap，仅缺失时添加 dunglas/frankenphp，首轮 info 失败直接拒绝。原版成功后还有重复 info 调用，第二次结果不改变已决 Promise，调用次数差异须明记。
- b437993d 将三个版本探测纳入成功缓存。验证同一身份重开、替换文件和失败重试。原版用 --version 合并两路输出并去掉 (Homebrew) 和 v，未解析到版本的行不能启动。原版 Base 在检查 bin 和版本后尝试 link、先停，再准备 PID 目录，修复站点并初始化配置，最后在 bin 目录启动。ServiceStart.ts 追加两路输出，早退失败，存活 2 秒有子 PID 即成功，写 PID 失败只记日志。Unix 默认 INT。不可将验收用 PHP 请求、探测脚本或第二 PID 当作原版前提。
- 494c7bfa 的语言同步涉及首次模板选择。Conf/setup.ts 在内容发生变化且写成功后，运行且空闲才延时 800ms 重启，失败可再试一次。检查导入、另存、覆盖取消、恢复默认和保存失败后的原文与进程。日志页重建从 out 开始，版本去空格，无当前时路径为空。96a8f0bf 把遗留 root 日志保留处理扩至 Unix，启动仅处理对应通道和 .frankenphp.log，不扩大权限。MCP 文件枚举另含全局及历史日志，Nginx 排除该后缀。
- 909a48de 的 #700 影响 Host/Edit、ListTable、Logs 和 MCPContextResolver。启动修复只为 php 或未标类型补缺，不改现有配置。使用 ID、旧 Caddy 端口回落、别名、可选自定义模板、内部或指定证书。Host 增改另处理反代，删除兼顾旧名称。复核两个同名站点、已有配置、独立端口和错误证书，避免套用其他引擎。Windows php.ini 与 Linux 低端口路径不适用本轮。
- Rust 起点 Module.tsx 仅三页，另有 check。document.rs 初始模板带 8181 回环站点，runtime.rs 和 service.rs 存在显式监听、候选校验、私有请求、PHP 及 PID 检查和换代保全。与原版模板、启动时序和成功条件有差异。核实主审拟补管理页、选择通知、配置与日志符合上述来源。保留已有安全和数据保护，不把存量差异当成本轮新增行为的依据。未证实等价的限制、额外检查、站点、权限、任务取消、失败传播和调用次数须继续开放，不能凭旧的实机服务回执关闭。此次为源码前审，未重跑原版或原生 UI。

### 双向行为冻结

PARITY {"target":"module.frankenphp","behavior":"frankenphp.entry","platform":"macos","reviewer":"/root/pre","categories":["UI","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/FrankenPHP/Index.vue","expected":"四页按服务、版本管理、配置、日志排列，无当前版本进入版本管理，行扩展仅打开安装目录","scope":"主窗、侧栏、服务表选中与备注、空状态及页面重开","forward":"frankenphp.entry.forward","reverse":"frankenphp.entry.reverse","start":"7315700bef3dc359b74c63fcaa6499346855b4d7","dirty":{}}
PARITY {"target":"module.frankenphp","behavior":"frankenphp.discovery","platform":"macos","reviewer":"/root/pre","categories":["PROCESS","CACHE","PERFORMANCE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/FrankenPHP/index.ts","expected":"本地与自选目录去重探测三个版本，复用成功缓存，替换和失败项重探","scope":"安装表、当前版本、组启动及托盘的真实二进制身份","forward":"frankenphp.discovery.forward","reverse":"frankenphp.discovery.reverse","start":"7315700bef3dc359b74c63fcaa6499346855b4d7","dirty":{}}
PARITY {"target":"module.frankenphp","behavior":"frankenphp.catalog","platform":"macos","reviewer":"/root/pre","categories":["NETWORK","WORKFLOW","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/FrankenPHP/Index.vue","expected":"初始 Static，支持 Homebrew、刷新和发布链接，静态目录按 mac arm 获取，无 Port 和 SDKMAN","scope":"版本管理来源切换、加载失败与重开","forward":"frankenphp.catalog.forward","reverse":"frankenphp.catalog.reverse","start":"7315700bef3dc359b74c63fcaa6499346855b4d7","dirty":{}}
PARITY {"target":"module.frankenphp","behavior":"frankenphp.static","platform":"macos","reviewer":"/root/pre","categories":["NETWORK","FILESYSTEM","PLATFORM","DATA"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/FrankenPHP/index.ts","expected":"先用缓存，失败再下载，单文件复制后设置执行权限并处理 mac 属性，卸载仅对应发布目录","scope":"静态安装进度、失败清理、卸载和已安装列表刷新","forward":"frankenphp.static.forward","reverse":"frankenphp.static.reverse","start":"7315700bef3dc359b74c63fcaa6499346855b4d7","dirty":{}}
PARITY {"target":"module.frankenphp","behavior":"frankenphp.brew","platform":"macos","reviewer":"/root/pre","categories":["PROCESS","NETWORK","DEPENDENCY","FAILURE","PERMISSION"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/FrankenPHP/index.ts","expected":"按需添加 dunglas/frankenphp 后查询 frankenphp，失败不继续依赖操作，包任务结束确认后刷新","scope":"Homebrew 查询、安装升级卸载、终端任务取消和关闭","forward":"frankenphp.brew.forward","reverse":"frankenphp.brew.reverse","start":"7315700bef3dc359b74c63fcaa6499346855b4d7","dirty":{}}
PARITY {"target":"module.frankenphp","behavior":"frankenphp.config","platform":"macos","reviewer":"/root/pre","categories":["CONFIG","FILESYSTEM","DATA"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/FrankenPHP/Config.vue","expected":"缺失才按语言生成 Caddyfile 和默认副本，编辑保存后运行中触发重启，另存取消不写目标","scope":"配置页、首次启动、恢复默认、导入导出与运行中保存","forward":"frankenphp.config.forward","reverse":"frankenphp.config.reverse","start":"7315700bef3dc359b74c63fcaa6499346855b4d7","dirty":{}}
PARITY {"target":"module.frankenphp","behavior":"frankenphp.logs","platform":"macos","reviewer":"/root/pre","categories":["FILESYSTEM","UI","DATA","PERMISSION"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/FrankenPHP/Logs.vue","expected":"按当前版本读取标准输出和错误日志，清空只影响当前通道，无版本时不读取其他日志","scope":"日志页、启动追加、文件枚举和历史日志保护","forward":"frankenphp.logs.forward","reverse":"frankenphp.logs.reverse","start":"7315700bef3dc359b74c63fcaa6499346855b4d7","dirty":{}}
PARITY {"target":"module.frankenphp","behavior":"frankenphp.foreground-service","platform":"macos","reviewer":"/root/pre","categories":["PROCESS","LIFECYCLE","FAILURE"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/FrankenPHP/index.ts","expected":"原版启动先停再准备站点和配置，按选中 bin 运行，早退报错，存活两秒有 PID 即成功","scope":"服务行、侧栏、托盘、分组、重启、退出和跨引擎隔离","forward":"frankenphp.foreground-service.forward","reverse":"frankenphp.foreground-service.reverse","start":"7315700bef3dc359b74c63fcaa6499346855b4d7","dirty":{}}
PARITY {"target":"module.frankenphp","behavior":"frankenphp.sites","platform":"macos","reviewer":"/root/pre","categories":["CONFIG","FILESYSTEM","DATA"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/FrankenPHP/Host.ts","expected":"启动按 ID 补缺 PHP 站点，端口回落兼容旧 Caddy 字段，保留现有配置，Host 增改另处理反代","scope":"Host、TLS、站点日志、模板、MCP 上下文及独立端口","forward":"frankenphp.sites.forward","reverse":"frankenphp.sites.reverse","start":"7315700bef3dc359b74c63fcaa6499346855b4d7","dirty":{}}

### 注册后权限补核

2026-12-24 07:15（上海），注册后 HEAD 为 cf8d25d4399b5a12f29aca62c140a1b9cf310780。重新推导 module.frankenphp 的计划后，独立复核并在原 brew 和 logs 条目补记 PERMISSION 类别。最初起点、行为、断言和 dirty 均保留。本次仅核对源码及已存在的权限边界。

- frankenphp.brew 的原版依据在 src/fork/module/FrankenPHP/index.ts 的 brewinfo。当前用户执行 brew tap，缺失才自动执行 brew tap dunglas/frankenphp，失败不查 info。无 sudo、brew trust 或其他 tap 授权。注册后的 catalog/brew.rs 返回 tapMissing，ManagerTable.tsx 提供 catalog-add-tap 按钮，改变了触发条件与操作步骤。应核对缺失、已有、查询失败和拒绝信任时的命令记录，未获依据的差异保持开放。
- frankenphp.logs 的原版依据在 96a8f0bf 和固定提交 src/fork/util/ServiceStart.ts 的 prepareUnixLog、prepareUnixLogDirectory。对启动输出和错误文件，以及初始化时匹配 .frankenphp.log 且不含 .previous- 的普通站点日志，仅在写权限检查报 EACCES 或 EPERM 且文件为 root 所有的普通文件时尝试同目录改名为 .previous-<pid>-<时间戳> 后创建空文件。父目录不可写则改名失败。可写文件保持，其他不可写文件报错。禁止将此路径解释成后台提权、chmod 或 chown 授权。核对旧内容、备份、无关文件和失败传播，未实测的分支保留待验。
