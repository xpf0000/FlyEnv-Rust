# Windows 帮助程序的语言项目入口补充前审

原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，工作区基线 `/tmp/flyhelper.start`。先独立查原版 UI、分派、实际执行者、历史和测试，再核 Rust 固定对象与 `helper-shell-pre.md`。未按主清单或本轮实现 diff 推定需求。原版 `C` 指 `src/render/components`，`L` 指 `C/LanguageProjects`，`F` 指 `src/fork/module`。以下 PR 号仅定位本报告。`D` 是原版运行目录，`A=D/app`，`H` 为发起用户 home，`V` 为实际版本。

## PR01　正式入口和最小边界

每个模块有两条独立路径。项目页绑定版本、写项目目录的 `.flyenv`、登记授权目录、初始化 PowerShell 及 Git Bash。服务页点击环境或设置别名，走机器环境变量动作。前者不自动写机器 PATH，后者不自动登记项目或安装 profile。第三种操作是运行项目，进程环境由项目配置和所选二进制决定，停止时可能进入受保护的进程控制。三个动作分别验收。

原版 `src/render/core/Module.ts:7–38`、各 `C/<目录>/{Module.ts,aside.vue,Index.vue}`。12 个都是语言服务，组件未排除 Windows。模块记忆当前 tab，默认 0。顶部 `soft-index-panel main-right-panel` 内用 `mt-3` 单选组切换，`main-block` 只挂当前页。除 Flutter 外 0 项目、1 服务、2 版本管理。每个服务页均为 `C/ServiceManager/base.vue` 且 `fetch-data-when-create=true`。`C/VersionManager/index.vue:62–96` 在 Windows 显示 Static，不能误将独立 `all.vue:47–57,120–125` 的 Local 作为这些模块唯一安装行入口。

|目录 / typeFlag|原版 `Index.vue` 及专属入口|
|---|---|
|PHP / php|9–54，`host.projectPhp`。服务行额外操作来自 `PHP/VersionActions.vue:1–23`，打开、编辑 php.ini、禁用函数、错误日志、扩展。3 Composer、4 新建项目。后者没有调用 `ProjectSetup/setDirEnv`，Composer 是另一个类型的命令操作，PHP-FPM 也不替代本页|
|Erlang / erlang、RoadRunner / roadrunner、SwooleCli / swoole-cli|各 9–44，标题用产品名与 `base.projects`。后两者新增及整编各用专用抽屉，快编仍用共享行|
|Bun / bun、Deno / deno、Perl / perl、Zig / zig|各 9–43，`host.projectBun`、`projectDeno`、`projectPerl`、`projectZig`，通用项目编辑器|
|DotNet / dotnet、Ruby / ruby、Rust / rust|各 9–52，`host.projectDotnet`、`projectRuby`、`projectRust`。openin 插槽分别再列 VSCode、RubyMine、RustRover。DotNet 在通用 VSCode 之外还存在该位置。Rust 3 是 Rustup|
|Flutter / flutter|9–99，0 General、1 项目、2 服务、3 版本、4 Android。项目标题 `host.projectFlutter`，代码库图标创建和通用文件夹新增并存，行内替换默认整编为“编辑 (Flutter)”，创建成功切回 1|

只复用已有模块在这些路径所需的注册、安装扫描、目录设置、行菜单、绑定、脚本和权限动作、受保护进程及生命周期。原版有独立版本下载、包管理器、Rustup、Flutter Android 等邻接功能。它们不因项目页需要本地已装版本而成为扫描前置条件，也没有由此新增联网、安装软件或机器权限的依据。

## PR02　版本从哪里来

1. `src/render/App.vue:130–185` 在引导允许和数据目录就绪后初始化，按可显示的服务类型并行 `fetchInstalled()`。无可见项也要结束版本初始化并监听显示变化。`C/ServiceManager/setup.ts:59–74,132–145,199–211` 挂载已有行时另取 PATH，刷新或自定义目录变更后失效并 `fetchInstalled(true)`。`C/ServiceManager/customPath.vue:1–51,72–131` 是 600px 对话框，添加、替换、删除目录，选择器允许新建及显示隐藏文件，取消无动作。深度变更后下个 tick 存 `setup[flag].dirs` 并使缓存失效，有改动的关闭回调再刷新。
2. `src/render/core/Module/Module.ts:29,127–210,214–309`。按模块合并在途刷新。fresh 等旧请求后再扫。未就绪时普通读取返回 false，显式重试才请求数据目录。内置通道 `app-fork:version/allInstalledVersions([flag],setup)`，60 秒超时清监听并释放等待者。旧插件通道响应不得覆盖当前模块。只有返回键存在才应用。按路径与版本复用旧行并保留 run、running，过滤已排除内置版本，刷新静态安装标识和备注。除 PHP 外，允许更新当前版本时，保留仍有效的同路径同版本，否则取首个有版本且启用的行。该默认值不等于写入机器 PATH。
3. `F/Version/index.ts:67–96,205–216,246–251,270–287,318–323,378–429`。清目录缓存，按 flag 导入实际 provider。Windows PHP 走 `Php.win`，其余按表对应目录。并发汇总，只将失败模块降为空数组，回填 typeFlag。项目菜单从 BrewStore 对应的 installed 取数，不以在线列表、首次命令命中或模块当前版本代替。
4. `src/fork/util/Version.ts:21–72,354–378,416–497`、`src/fork/util/Dir.ts:65–84`、`src/fork/Fn.ts:406–420`。Windows 先收模块提供的自定义根，再附普通权限隐藏运行 `where.exe <binName>` 的所有非空且存在项的 realpath 父目录，超时 60 秒，失败继续。按此序逐根从深度 0 搜至 1，随后整个 A 搜至 2。每个目录先 realpath 去重，找模块专用候选，再找 `<binName>`、`bin/<binName>`、`sbin/<binName>`，首个命中必须解析为存在的常规文件，立即结束该目录及子树。深度上限的目录本身仍测所有候选。未命中才展开子目录和指向存在目录的链接，已查目录共用，子目录清单复用本轮缓存。按实际 bin 路径去重。安装根从文件末尾倒查最近一个完全小写 bin 或 sbin，取它之前的部分，否则取文件父目录。
5. `src/fork/util/Version.ts:23–72,96–206`、`src/fork/util/BinVersionCache.ts:10–69`、`src/fork/TaskQueue.ts:13–76`、`src/shared/child-process.ts:11–15,132–157`。普通探测使用继承同步环境、隐藏窗口、二进制父目录为 cwd，排队并发受 CPU 数限制。公共正则探测在成功时连接 stdout 与 stderr、CRLF 转 LF，取第二捕获组 trim，非零退出保留错误。自定义解析见下表。真实文件路径转正斜杠并在 Windows 转小写，mtimeMs 与 size 共同构成缓存指纹，仅非空有效版本复用，失败重试。应用层非空版本按点拆段 parseInt，非数字为 0，前两段拼成 num，按数值版本降序。`versionFilterSame` 倒序取行，同 bin 保留原始首项，不按版本号折叠不同路径。除 rr 和 swoole-cli 以外，多数 provider 以 `version !== null` 置 enable，未解析的 undefined 也可能为真。项目通用选择仍要求非空版本和 bin。

## PR03　Windows 探测逐模块清单

表中源码为 `F/<目录>/index.ts`，`N` 代表首段数字后跟 1 到 4 组点及数字，`M` 为 1 到 3 组。每项默认传 `setup[flag].dirs`，额外来源另列。安装示例是原版在线元数据给出的默认落点，不能据此排除外部已装版本。扫描和探测均没有 Helper 或 UAC 授权。

|模块与行号|默认安装落点及实际查询名|参数、解析与特例|
|---|---|---|
|Php.win 595–649|`A/php-V/php.exe` 标记静态安装，真正搜 `php-cgi.exe`|`-n -v`，找 `PHP N ` 含末尾空格。扫描不设置 phpBin，也不生成 ini。普通项目选择映射见 PR05|
|Erlang 30,48–105|`A/erlang-V/bin/erl.exe`，搜 `erl.exe`|Windows 不启动 erl。二进制上两级的目录名第一次去掉 `erlang-`，结果可非数值。`-version` 仅非 Windows|
|Bun 36,56–109|`A/bun/V/bun.exe`|`--version`，首段 N。不在扫描运行 `completions`，该命令只属安装|
|Deno 34,54–93|`A/deno/V/deno.exe`|`--version`，小写 `deno ` 与下一个空格之间的值，不能把 V8 或 TypeScript 版本当结果|
|DotNet 90–105,115–220|`A/dotnet/V/dotnet.exe`|`--version` 首个 N → 无结果才 `--info` 且设置 `DOTNET_CLI_UI_LANGUAGE=en` → 再无结果仅当安装根 basename 以数字和点开头时取完整 basename，清错误。详见下文|
|Perl 38,58–103|`A/perl/V/bin/perl.exe`|`--version`，找小写 v 紧跟 N，去掉 v。不走 macOS 的 perl5 列举|
|Ruby 34,50–92|`A/ruby/vV/bin/ruby.exe`|`-v`，小写 `ruby ` 后取 N，忽略补丁尾缀|
|Rust 27–31,58–91,110–174|静态标识 `A/rust/V/cargo/bin/cargo.exe`，搜 `rustc.exe`|`--version`，小写 `rustc ` 后取 N。额外根及 Rustup 区分见下文|
|Zig 38,58–96|`A/zig/V/zig.exe`|`version`，`versionBinVersionOutput` 只返回 stdout 原串，未 trim，保留 dev 尾缀与尾换行，不能换成提取首个数字|
|RoadRunner 114–226|`A/roadrunner/V/rr.exe`|`--version`，失败或未解析再 `version`。成功的两输出流按 LF 连接，不分大小写找 rr 或 roadrunner 后可带 version、v 的 M，或 trim 后开头的可选 v 和 M。都未命中置 null 并禁用|
|SwooleCli 35–121,123–271|`A/swoole-cli/V/bin/swoole-cli.exe`，专用顺序 `bin/swoole-cli.exe` 先于根下同名|先准备受管运行文件，再按 PR04 的五次候选顺序探测。未命中置 null 并禁用|
|Flutter 36–145,645–669,744–818|`A/flutter/V/bin/flutter.bat`，专用顺序 `flutter.bat`、`bin/flutter.bat`、`flutter/bin/flutter.bat`|`--version`，大写开头 Flutter 加空白后取 N，不用 dart 或 --machine 代替。额外根见下文|

- `F/DotNet/version.ts:1–23` 在 --info 的正常及错误输出均可识别，失败时也尝试异常文本。trim 后若整串为 M 或 M 带 -/+ 后缀则直接取值，否则只取 Host 区紧接下一行 Version 字段，忽略 RID 和列表中的 SDK。无匹配且无目录兜底保留复合诊断。目录名兜底发生在缓存层外。
- `F/Rust/index.ts:27–31,58–77,110–138,214–247`。自定义目录后按顺序加 A/rust 的每个直接版本目录，再加 trim 的 RUSTUP_HOME 下 toolchains 直接子目录，未配置则 `H/.rustup/toolchains`。这样能命中 `A/rust/V/rustc/bin/rustc.exe`，返回安装根为 `A/rust/V/rustc`。CARGO_HOME 默认 `H/.cargo` 仅用于定位 Rustup 等，Rustup 页的 cargo version 与项目扫描分开。
- `F/Flutter/index.ts:36–145`。按去空去重后的顺序取 trim 的 FLUTTER_ROOT、H 下 `development/flutter`、`flutter`、`scoop/apps/flutter/current`、`AppData/Local/Flutter`、自定义目录、A 下 basename 以 `static-flutter-` 开头的逆字典序目录。随后共用 where.exe 和 A。创建项目无显式 SDK 时的 `_resolveFlutterBinInfo` 先执行 `where flutter` 取首个非空结果，再用上述查找，不能将此策略混进版本列表。

## PR04　Swoole CLI 在扫描前的写入例外

`F/SwooleCli/index.ts:35–84,98–121,149–271,273–294`。TaskQueue 内先 `initRuntimeFiles(item.path,item.bin,false)` 再查版本缓存。仅 bin 存在且以 `A/swoole-cli/` 或反斜杠等价前缀开头时触发，原版字符串区分大小写。Windows 在 bin 父目录复制实际二进制到 php.exe，依次写 php.ini、php-fpm.conf。即使版本缓存命中也重做。写入失败可使本次该模块整体返回空列表。只在安装回调传 true 时补缺失的 composer、cacert.pem。扫描没有下载、Windows chmod 或提权许可。外部安装可以读同级 ini 做版本探测，不能为之自动生成文件。原版无条件覆盖与受管文件保护冲突时保留已有保护，记录具体差异。

- php.ini 的 curl.cainfo、openssl.cafile 指向同级 cacert.pem，swoole.use_shortname=off，display_errors On、error_reporting E_ALL，upload 和 post 限额各 128M，memory_limit 1G，UTC。opcache.enable 和 enable_cli On，jit 1225、jit_buffer_size 128M，expose_php Off，apc.enable_cli 1。
- php-fpm.conf 含 global 的 run/php-fpm.pid、log/php-fpm.log、daemonize yes。www 用户和组 nobody、监听 9001，slowlog 为 `log/$pool.log.slow`，超时 30s，dynamic 的 max_children、start_servers、min_spare_servers、max_spare_servers 分别 5、2、1、3。
- 探测顺序是有 php.ini 时带 `-c <同级 php.ini>` 的 `--ri swoole`、`-v`，然后裸 `--ri swoole`、`-v`、`--version`。无 ini 时前两次去掉 -c，仍保留重复尝试。每个成功命令按 stdout、LF、stderr 合并，CRLF 转 LF，不分大小写优先取行首 `^\s*Version\s*=>\s*v?M`，再取同一行 swoole 或 swoole-cli 后可带 v 的 M。同时提取 `PHP\s+v?M`，只有 PHP 也立即成功。全部失败保留最后一次异常。ini 本身不在原版二进制缓存指纹内。

## PR05　项目调用端、手工编辑与服务进程

共享布局、数据根、PowerShell 和 Git Bash 的实际安装、执行、目录文件及失败分层按 [前审 WSH-01 至 WSH-09](helper-shell-pre.md) 对照。这里列出影响每个模块能否走到该入口的前置和例外。

- `L/setup.ts:6–18`、`L/Project.ts:234–316`。首次按类型建实例，先发 initDirs 再发 fetchProject，不串行等待。侧栏、项目页、排序、启动组、Flutter 表单共用。按类型恢复项目、修复预设并按需保存。初始化已有项目只同步目录，不能自动重写 .flyenv、重装 profile 或选择首个版本。
- `L/index.vue:1–58,154–171,200–365,419–429,440–471,498–509,511–630`、`L/ProjectEdit.vue:1–74,374–394,436–471,571–606`。标题旁可清搜索，按路径、注释、版本过滤。未激活且本类型项目总数大于 2 时右侧换成锁，点击进入授权页，不能通过过滤解锁。正常显示扩展和文件夹新增。版本列 160px，服务及操作各 110px。默认抽屉 550px，遮罩不关。新增默认服务、端口 3000、命令模式、无 sudo、无额外环境、终端运行关。系统版本的 binBin、binVersion、binPath 都为空。已装项要求版本与 bin 非空且 enable 不为 false。按 bin 取版本及根，PHP 选项实际为 `phpBin ?? join(path,'bin/php')`，Windows 扫描结果也不直接把 php-cgi.exe 当 CLI。此回退可能不存在，须区分项目脚本所用根与运行时实际二进制。
- 普通新增二次检查限额，回调 prepare 后等 setDirEnv，false 或异常不插入，ready 或 degraded 则插首并保存。完整编辑 `L/Project.ts:169–216` 等 stop 严格为 true，失败报错保留旧行。成功保留运行状态、合并、prepare、保存，再异步 setDirEnv，先前运行则另发 start。失败不回滚已存行。删除 `319–346` 警告确认后同样检查 stop 和对象存续，删行并保存，移首个匹配目录、保存并同步清单，保留项目文件和集成。
- 快编双击按 id 复制行，忙碌跳过。备注变更或行外点击提交。无改动取消，服务主端口或附加端口非法则保留编辑，同轮只提示一次。nextTick 按路径找行，按当前选项重算三字段，未命中清空。保存前 prepare，运行中且 bin 或端口变更则 stop.then(start)。另在 bin 变化或 RoadRunner、SwooleCli 的任何实改时发 setDirEnv。普通模块仅改注释无安装。原版快编没有检查 stop 的布尔结果，保留新版的身份、停服与防重入保护。
- `L/Project.ts:42–57,347–433,486–539`。setDirEnv 先确认数据目录就绪，再同步 RR 配置端口，再写项目 .flyenv，再保存 `flyenv-projects-dirs`、initDirs，目录初始化成功才 ensure。Windows 新系统版本写空，新指定版本首行设置 Console 输出 UTF8。已存在文件须严格读，trim、按 LF 切分，丢空行与含本行 `#FlyEnv-ID-<id>` 的行，保留其余内容，不补编码头。指定版本按根、bin、sbin 顺序仅取存在项，皆无则失败。要求盘符绝对路径或含 server/share 的 UNC，拒绝 C0、DEL、分号。单引号双写，把末尾含分号的列表作为单引号字面量接在 `$env:PATH = ` 后，再加 ` + $env:PATH #FlyEnv-ID-<id>`。普通读写优先，权限回退及受限目录见 WSH。目录同步或初始化返回 false 只撤本次新增目录并再同步，保留旧授权和已写文件。抛错另行传播。
- 更多菜单的项目环境 `L/config.vue:1–77`、`C/Conf/setup.ts:92–106,134–181,201–222,274–294,315–338` 直接编辑该 .flyenv，75% 抽屉、ps1、定位、脏点保存、加载、另存，缺文件禁用。手工保存不触发 setDirEnv。PowerShell 和 PowerShell7+ 在 `src/render/util/Project.ts:11–34` → `F/Tool.win/ide.ts:145–200` 普通权限打开外置终端进入项目目录，和服务行“终端运行”各有独立入口。

### RoadRunner 和 SwooleCli 的完整编辑

`C/RoadRunner/ProjectEdit.vue:1–22,56–99,244–397,467–539`、`project.ts:21–24,52–156`、`L/Project.ts:84–110,153–167`。600px 服务命令抽屉，Windows 隐藏 sudo。PHP Worker 默认，另有 Existing Config、Laravel Octane、Fileserver、Custom。整编直接列全部 RR 安装行，Worker 和 Laravel 的 PHP 也映射全部安装行并采用上述 PHP 路径回退。主版本仍为 rr。按 `.rr.yaml、.rr.yml、rr.yaml、rr.yml、rr.json` 查找配置，读端口。典型命令 `rr serve -c <相对配置> -w .`，Laravel 为 `<选定 PHP 或 php> artisan octane:start --server=roadrunner --host=127.0.0.1 --port=<端口>`，Worker 为 `<PHP> -d display_startup_errors=0 -d display_errors=stderr worker.php`。

保存重取 RR、PHP 和生成值，要求路径、命令非空及正整数端口。用配置时，缺文件只为 Worker 或 Fileserver 创建并标记管理，已有则更新第一个 address 端口，仅受管 Worker 替换首个 command。异常显示错误并保留抽屉。配置写入早于回调和父级停服。prepare 按需补服务命令及主配置记录。setDirEnv 对现存主配置另同步项目端口，缺省 3000，仅有变化才写。自定义和 Laravel 无显式配置时不凭空建主配置。

`C/SwooleCli/ProjectEdit.vue:1–22,264–378,472–521`、`project.ts:37–131`、`L/Project.ts:114–147`。同为 600px 服务命令抽屉，Windows 隐藏 sudo，版本过滤同通用。Native Swoole、Hyperf、EasySwoole、Laravel Octane、PHP Script、Custom。选目录按 bin/hyperf.php、artisan、easyswoole、server.php 检测。Native 与 PHP Script 要求脚本，默认 server.php。prepare 保留已有预设或从命令推断，除 Custom 都重建 `swoole-cli` 命令。Native 传脚本及端口，PHP Script 只传脚本，其他依次使用 `bin/hyperf.php start`、`easyswoole server start`、`artisan octane:start --server=swoole --host=127.0.0.1 --port=<端口>`。仅追加存在且未重复的已知配置，校验正整数端口。

### Flutter 专属新增与编辑

`C/Flutter/{Index.vue:9–29,66–99,CreateProject.vue:107–116,274–275,318–330,494–549,EditProject.vue:78–90,293–297,515–549}`。专属表单列出全部 installed，另可用系统版本。创建仅 IPC code 0 且 data.ok 后先提示成功，默认勾选加入项目且返回路径才以项目名为备注，生成非服务行、带 SDK 三字段、插首保存。异步发 setDirEnv，若缺目录还独立追加、保存和 initDirs，然后发 created、切回 1、关闭。编辑 flutterApplyProjectConfig 成功按路径匹配，更新三字段并保存，异步发 setDirEnv，再提示成功并关闭。两者都不套用普通新增的撤销策略。`F/Flutter/project.ts:515–557,577–673` 先用明确选择的 SDK，否则走专属解析。flutter create、模板、org、配置、pub get、图标、检查过期依表单条件执行，通用文件夹新增、快编和扫描无这些授权。

### 运行时环境与停止

`L/ProjectItem.ts:116–157,187–294`、`F/LanguageProject/index.ts:42–151,236–305`、`src/fork/util/ServiceStart.win.ts:276–338`。交互与后台区分 app-fork 和 app-fork-background，后台不主动开密码 UI。命令或文件模式，未指定运行文件即失败。envVarType 可无、指定文本、文件。可选文件 UTF8 读失败忽略。按 LF 拆行，识别忽略大小写的 `^\s*export\s+(\w+)=(.+)$` 或 `^(\w+)=(.+)$`，首尾各自去掉一个单或双引号，后值覆盖，不插值。仅 swoole-cli 且所选文件存在时，同级 php.ini 存在就为缺失或空的 PHPRC 补父目录，同级 cacert.pem 存在则分别补 CURL_CA_BUNDLE 及 SSL_CERT_FILE。没有按模块一律注入 HOME 的授权。

启动前清旧 PID，普通分支默认 `D/server/module-customer/<id>-{out,error}.log`，仅已有 binBin 的父目录加入 PATH 前端，cwd 优先存在项目目录，否则运行文件父目录或 baseDir。使用固定系统 PowerShell 隐藏包装。终端分支另组变量、PATH，经 Cache 工作目录的隐藏外层及 WindowsTerminal 执行。无 pidPath 显示 hadOpenInTerminal，不当作已登记进程。等待 PID 文件参数 0、20、500，本次启动 PID 为数字且大于 4 时捕获创建身份。stopRegisteredServiceProcesses 以新鲜表核实父进程和子孙，确认退出才注销。取消、超时、身份变化、查询失败都保留可重试登记。没有把用户项目命令交给 Helper 任意执行的依据。

## PR06　12 个模块均实际授权首选命令和别名

`C/ServiceManager/{base.vue:1–192,205–232,setup.ts:59–74,132–145,199–211,EXT/index.vue:1–46,76–116,EXT/store.ts:21–24,66–119,146–372}`。这些模块没有按版本有效性隐藏全部行操作的开关。表格从左到右是版本 140、路径、备注 140、环境 100、别名 120、操作 100，缺版本显示错误弹层。路径可打开，应用管理项带 current。备注双击或铅笔编辑、最多 200 字符、回车或失焦保存、Esc 取消。别名列按实际 bin 取配置、逗号连接并截断。环境按 bin 显示忙碌，应用设置优先蓝色，外部橙色，其余悬停才显示 17px 勾，提示 600ms。行尾 22px 更多打开深色 left-start 无箭头弹层，先模块插槽，再添加到 PATH（移除时仍用此文案）、设置别名、Windows 删除版本。删除区分本地 7z 排除、移除自定义根及 staticVersionDel，不授权任意目录删除。

### 首选命令

1. 挂载及弹层打开前读 PATH。复用在途，超时 20 秒，成功冷却 60 秒。allPath 取存在且可解析的目录，忽略损坏项。appPath 合并 D/env 中应用管理的项和本地 `flyenv-app-env-dir` 各值。表格 isInEnv 对规范化的列表比 bin 父目录，PHP 用 `phpBin ?? join(path,'bin/php')` 的父目录。isInAppEnv 对照原 bin、上述父目录、安装根及其 bin、sbin。弹层的状态类取原 allPath 比父目录。显示依据与点击判定有差异。
2. 环境列与菜单都调 updatePath，忙时同 bin 点击不再发。仅 appPath 原始值等于 item.path 或 item.bin 才发送 removePATH，否则 updatePATH。`F/Tool.win/path.ts:31–124,142–321,374–398,406–580`。更新按需建 D/env，确认并移除该 flag 的旧 junction，不删除同名普通目录。合并检查环境和安装目录卷，两端 NTFS 才要求新建并复核目标，失败不能静默成功。未知、UNC、非 NTFS 用真实安装根。重建时复核目标，按名称排列首选根，跳过悬空链接。每根按存在的 bin、sbin、仅同时有 python.exe 与 Scripts/pip.exe 时的 Scripts、根自身排序。仅移除有管理依据的旧条目，合并优先级时保留其余原始项。按 rawPath 比较提交，首个明确冲突才重读重建重试一次。移除只动选中 junction 和已证明受管的对应 PATH 项，不顺带清 HOME。
3. 此组内仅 Erlang 的更新将 ERLANG_HOME 指向实际使用的 junction 根或安装根，随 PATH 提交。更新前以当前用户隐藏运行固定系统 PowerShell `-NoProfile -NonInteractive -EncodedCommand`，60 秒内尝试设置 `HKLM\SYSTEM\CurrentControlSet\Control\FileSystem` 的 LongPathsEnabled DWORD 1，失败不阻断，不单独提权。不能把 Java、Gradle、Composer 的处理应用到这 12 个模块。
4. 仅 PHP 更新在提交后尝试 `F/Php.win/index.ts:135–237` 的 getIniPath。现有 php.ini 直接用，否则先 development 再 production 模板，启用 ext 路径，按源码固定清单和次序只追加存在的 DLL，仅 Xdebug 为 zend_extension。缺少时复制内置 tmpl/cacert.pem 到 D/server/CA，写两项 CA 路径，清 user_ini.filename，执行和输入各 120 秒、内存 256M、上传和 post 各 200M，再写 php.ini 和 php.ini.default。失败仅诊断。
5. 结算后仅确知提交才通知系统。刷新失败仍按本次动作更新旧视图并警告，不重放写入。正常响应替换 allPath 和 appPath，本地按 flag 记录或移除 item.path，合并其他值，追加 Setup.fetchList 且不等其结束即提示成功。拒绝、取消、失败都清忙并报错。

### 别名

`C/ServiceManager/EXT/{alias.vue:1–65,88–123,aliasEdit.vue:1–47,80–176,store.ts:91–145}`。关闭行菜单再打开 600px 的 type-version 别名对话框。加号、按名复制并提示、路径定位、编辑和删除确认。显示路径 `D/alias/<name>` 无后缀。编辑器 trim、必填、同 service.bin 内排除当前 id 后校重、忙时不重复提交，保存成功才关闭。只有另一个模块 Composer 选解释器，本组 PHP 自身也没有该选择框。

`F/Tool.win/alias.ts:10–122`。建 D/alias，尽力移旧 .bat 并从旧表删对应 id。新建或编辑写 `<name>.bat`，@echo off、chcp 65001>nul、双引号包实际 service.bin 后传 %*，只替换其中 php-cgi.exe 为 php.exe。新增 uuid(8) 插首。即便删除也写系统 FLYENV_ALIAS 为 D/alias，明确成功立即异步 EnvSync.clean，再 addPath 保留 `%FLYENV_ALIAS%`，cleanAlias 清二进制或解释器已消失的项。成功才更新 setup.alias 和保存配置。前一步机器变量已提交但后续失败仍要在结算后通知，UI 仍报失败。不能因打开列表而提交系统变量，也不能因原版同 bin 校重就放弃新版的名称、归属、防覆盖和链接保护。

## PR07　Rust 起点从正式入口逆查

以下定位均为 Rust 固定提交。`/tmp/flyhelper.start` 另列存量改动，包括 `crates/modules/php/src/discovery.rs`、`src/modules/PHP/{Module.tsx,Wire.ts,contract.json}`、`src/components/LanguageProjects/Projects.tsx`、`src/modules/Rust/RustupPage.tsx`、`src/modules/StartupGroup/Page.tsx`。这些文件不能把工作区既有改动归成本轮补齐，亦未以当前实现 diff 证明可用。

|起点源码|已有基础、实际阻断及保留条件|
|---|---|
|`src/app/Composition.ts:146–158`，`src/modules/<目录>/Module.tsx`、`crates/application/{Cargo.toml:31,63–75,src/composition.rs:551,676–689,1186–1243}`|TSX 已有 12 项。Erlang、Bun、Perl、Ruby 第 20 行，Deno、DotNet、Zig 第 21 行，Rust 26，RoadRunner 27，SwooleCli 25，Flutter 28 均只声明 macOS。PHP 71 开 macOS/Linux，项目见 103、301–304、357–389 的 macOS 判定。应用依赖 js-runtime 和 interpreters 及其 provider 注册仅 macOS，PHP 直接依赖但宿主注册受 Unix 限制。只放开页面无法形成 Windows 调用链|
|`src/components/LanguageProjects/Module.tsx:62–110,169–205`、`crates/core/src/language_projects/{run.rs:258–281,run/variables.rs:11–63}`|已用模块客户端、文档读写、projects、带 revision 的 saveProject/moveProject/removeProject。shellPermission 仅识别以斜线开始的确认路径，成功仍可附 environmentError。WSH-11 的 zsh、私有 home、数据根和授权保护继续适用各自范围。非 Unix 启动明确返回 platform，运行时环境装配也限 Unix。Windows 需分别核保存、脚本同步、编辑、运行和停止|
|`src/components/ServiceManager/{Installations.ts:92–128,Index.tsx:74–79,271–287,425–483,AliasDialogs.tsx:95–121,145–285,Commands.ts:8–18}`、`crates/application/src/{lib.rs:4–5,328–332,registry.rs:186–203,installed.rs:105–117,164–206,command_env.rs:87–151,154–210}`|现有表格与 provider 有环境及别名，commandEnvironment、setCommandPath、changeAlias 受 macOS 限制。提交前核 revision、新鲜扫描的 bin 和目录以及 provider 命令身份，解释器只能由模块允许。ProjectRuntime.aliases 只供项目子进程使用，不能算机器别名。不可为接线开放任意命令、脚本、注册表值或任意路径|
|`crates/modules/js-runtime/src/{discovery.rs:13–72,lib.rs:130–164}`、`crates/modules/interpreters/src/{discovery.rs:14–94,164–340,lib.rs:329–404,rust_roots.rs:10–93}`|普通探测 env_clear，Unix PATH，已有缓存指纹。Deno、Zig 对版本格式更严，Erlang 使用 Unix 探测参数，不能直接套用 Windows。Rust 排除 Rustup 代理，受管目录要求匹配安装凭据，保留真实工具链、取消和身份检查|
|同目录 `dotnet_probe.rs:47–89`、`roadrunner_probe.rs`、`swoole_probe.rs:41–109`、`swoole_project.rs:56–74`、`roadrunner_project.rs:163–222,293–360`|.NET 已允许 --info 非零仍取 Host。`src/modules/DotNet/Module.tsx:31` 明确目录提示只标问题，不授权 PATH 或项目，和原版目录名兜底冲突时保持限制。RR 有探测与配置修订保护。Swoole 绑定 ini 指纹，无 ini 时少重复两次，运行默认变量已有，不能由此推定 Windows 扫描有安全写入路径|
|`flutter_probe.rs:42–94`、`src/modules/Flutter/{Module.tsx:28–74,ProjectState.ts:143–213}`、`src/modules/PHP/ProjectRuntimes.ts:5–11`、`crates/modules/php/src/projects.rs:19–102`|Flutter 探测还核元数据，已有额外创建和编辑，登记失败能重试且不重复创建，编辑校验 id 和 revision。保留这些保护及失败提示。PHP 区分 CLI 与 FPM，对绑定的 CLI 使用 -n -v 及指纹，不能让原版 bin/php 回退绕过身份核实|

最小核查单位为各模块已有页面到该模块的安装行、项目选项和可信操作，再到相应 Windows 执行方及结果回显。原版能显示的失败行应能查诊断。涉及现有保护的差异，行可见、可选、能否授权执行分开记录。未接入的真实路径须列缺口，不能用通用测试入口替代。

## PR08　历史与可复现反例

- 原版 `26f18f30`、`eda10004` 查 Rustup 自定义目录及 Rust 受管布局，`daa49327` 查纯 .NET Runtime，`eee73d52` 查 RR/Swoole，`d62527fd` 查 Flutter。`fa00b796`、`ccb3505e` 查 where 超时与后台隐藏窗口，`ed81b3b0`、`817241a3`、`b437993d` 查包装、共用和专用探测缓存。`661dcea7`、`55e9a1d1`、`f84aed13` 查 Windows 本地优先级、冲突和提交边界。
- 固定原版 `scripts/{windows-git-bash-test.ts,renderer-operation-boundaries-test.ts:437–480,language-project-ports-test.ts,version-delete-test.ts,version-delete-ui-test.ts}` 覆盖普通 Git Bash 不请求特权、setDirEnv 阶段、单在途与警告、端口、删除。`885e2c2b` 移除的一批旧断言应从 `043533fa41973ca81e9bb3863a99314fb637bbe3` 取 `scripts/{dotnet-runtime-version-detection-test.ts:22–25,rust-windows-install-test.ts:42–76,bin-version-cache-test.ts:101–188,365–426,windows-path-read-test.ts:19–96,windows-path-write-test.ts:33–185}`。tool-alias-path-test 的 Unix 断言不证明 .bat 行为。
- Rust `crates/application/tests/{command_env.rs:102,190,269,php_projects.rs:441,interpreter_projects.rs:12,project_actions.rs:106,174,213,291,project_shell.rs:33,142,211,245}` 核对命令切换重开、伪造行、授权、PHP CLI 与 FPM 分离、冷启动、文档修订、目录共享、迁移和确认。需另验 Windows。

建议在隔离 Windows 环境逐模块执行以下反例。

1. 同版本双根、链接同目标、深度边界、where 超时后刷新。分别放置 erl.exe 不可运行、仅 cargo、仅 PHP CGI、.NET 纯 Host 8.0.28、Zig dev、RR 第二参数才成功、Swoole 仅 PHP 输出、嵌套 Flutter，核探测次数、错误行与绑定身份。
2. 共享项目含单引号及空格，分别新增、仅改备注、换版本、改端口、手工保存、取消授权、停服失败、删除。比对脚本、目录、进程环境及旧行。Flutter 登记失败重试不得重建。
3. 服务行双击、别名重名、UAC 取消、PATH 连续冲突、已提交后刷新失败，核文件、变量、通知次数与重开状态。

本次仅静态前审，未运行构建、测试、GUI 或系统动作。Windows 实机、同状态截图及实现后审均待验。
