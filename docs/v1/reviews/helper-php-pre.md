# Windows PHP 受保护文件入口独立前审

原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`，已核两端 HEAD。先从固定原版调查，再核 Rust 固定对象、起点 `/tmp/flyhelper.start` 和 [受保护资源前审 PHP-01](helper-resources-pre.md)。未读主清单、实现 diff 或后审。

原版 `C=src/render/components`，`P=C/PHP`，`F=src/fork/module`，`W=F/Php.win/index.ts`。`src/main/core/ServerManager.ts:26–28`、`src/main/utils/ServerPath.ts:105–130` 取运行根 D，BaseDir、AppDir、PhpDir 依次为 D/server、D/app、D/server/php。`V=version.path`，`K=version.phpBin ?? version.path`。

## PHW-01　哪些步骤真正会进权限分流

|入口动作|普通操作与可见结果|权限拒绝后实际去向|
|---|---|---|
|PHP、PHP-FPM 服务行菜单及打开目录|菜单前刷新 PATH，打开调用 shell.openPath(V)|没有 PHP 文件特权请求。机器 PATH 和别名另有显式动作|
|Config 获取路径、缺失时首次生成 ini 与 .default，独立 initCACertPEM|fork 的 existsSync、readFile、mkdirp、copyFile、writeFile|均普通权限。初始化失败不会用 Helper 重写模板、补 CA 或补 .default|
|禁用函数初次取列表、错误日志定位|fork 取缓存路径或 getIniPath，存在才普通读 ini 再解析|不走渲染 fs IPC。定位失败不再用管理员读 ini|
|配置读取、加载 .default、加载自定义文件、禁用函数保存前重读、读取实际日志|旧 `fs.readFile` 取 UTF8。除保存前重读外，各有前置的 exists 或 stat|主进程第一次读遇 EACCES/EPERM 才进入 `tools/readFileByRoot` 分流。最终失败按旧协议返回空串|
|配置保存、另存、禁用函数保存、日志清空|`fs.writeFile` 写文本，日志清空写空串|主进程第一次写遇 EACCES/EPERM 才进 `tools/writeFileByRoot`。最终未确认 true 均拒绝，不应显示成功|
|存在性、大小、文件选择、定位、监听、候选增删改、表单输入|existsSync、stat、原生对话框、showItemInFolder、watch、localForage、内存|没有受保护元数据、监听、通用执行或目录授权动作|
|服务更新 PATH 后 PHP 配套、FastCGI 启动前、扩展读取或修改自身配置|复用 W 的 getIniPath 或专属普通文件逻辑|这些 PHP 文件动作本身不提权。服务停止、PATH 提交分别验独立权限契约|

### 路径和权限边界

1. `src/fork/BaseManager.ts:160–209,261–271,355–365` 分派 php 到 Php.win、tools 到 Tool.win。W:1–22 → `src/fork/Fn.ts:47–68` → `src/shared/fs-extra.ts:1–36` 用普通文件 API。`src/shared/ForkPromise.ts:17–36` 捕获同步及异步异常。
2. 渲染 `src/render/util/NodeFn.ts:26–35,241–255,286–305` → `src/main/core/AppNodeFn.ts:610–618,649–652,700–763`。先按发起进程的普通权限操作。读路径先 `pathFixedToUnix` 即 normalize，见 `src/shared/utils.ts:54–56`。写使用传入路径。Windows 只对 EACCES/EPERM 调 `Helper.send('tools',...)`。ENOENT、EBUSY、ENOSPC、EIO 不交权限分流。旧读最终失败返回空串，`readFileStrict` 会拒绝但这三页未用。写失败传 code、msg、errorCode，渲染还兼容旧 false 终态并抛错。
3. `src/main/Application.ts:132`、`src/fork/runtime.ts:38–47` 注册正式 Windows 权限提供方。`src/fork/Helper.ts:326–351` → `src/shared/WindowsPrivilegeOperation.ts:39–68,164–224,240–269`。受限动作的根只从 main 提供的 BaseDir、AppDir 的父目录去重，常规都为 D，空集合不回退目录名推断。先校验和建立本次目标说明，再以当前权限复核及再试 Node 读或写。读会去首个 BOM，写先递归建父目录、再校验、再写。第二次成功无需询问。仅确认权限拒绝且当前未提升才依据用户设置或首次选择走 UAC 或 Helper。取消、非权限错误、已提升仍拒绝、方法准备或执行失败不静默换路、不重放。提示取目标路径，不带文件正文。等待和执行使用对应权限租约。
4. `src/shared/WindowsHelperFallback.ts:280–378,423–446,519–588,780–790,1945–1949`。只接受完整盘符或带 server/share 的 UNC 绝对路径，按规范化、忽略大小写、目录分隔边界核对业务根。拒绝盘根或共享根、控制字符、首尾空白、上溯分量、设备命名空间或保留名、替代数据流、歧义字符、尾点空格、敏感系统路径以及祖先或目标链接。动作构造前和执行前都有限制，UAC 脚本另查 reparse point。主进程普通读取在此之前已 normalize，不能据此声称所有原始路径分量都原样到达路由。底层通用白名单另有精确系统 hosts 兼容例外，PHP 没有将任意配置、日志或另存指向它的产品权限。已有宿主保护应继续约束目标身份。
5. Helper 路径 `src/helper-go/main.go:873,927` → `module/tool.go:168–192,542–565`、`utils/whitelist.go:530–534`。服务端独立验证 read/write 范围，先直接执行，失败才试内部临时文件拷贝，退出清理。UAC 和 Helper 均只处理对应动作，不能由调用者传任意脚本。`php.iniFileFixed` 的 Go 历史分支不能证明 Windows 菜单执行它，见 `src/helper-go/contract/helper-contract.json` 的 legacy-disabled。
6. 外部安装、日志、对话框目标可用普通权限。选择版本或文件、配置 error_log、缓存路径均不扩展特权根。不授予 chmod、rm、二进制写或同目录任意写。

## PHW-02　双入口、布局及菜单

`C/{PHP,PHPFPM}/{Module.ts,aside.vue,Index.vue}`、`src/render/core/Module/Module.ts:523–559`。PHP、PHP-FPM 侧栏位置 5、6，各记 tab。php-fpm 独立显示，共用 php 安装行和状态。任一可见即扫描，隐藏 FPM 单独触发停止。`C/StartupGroup/class/StartupGroupRuntime.ts:88,127–131` 也指向 php。

- `P/Index.vue:1–55`。项目、服务、版本管理、Composer、新建项目。服务为 1，`ServiceManager/base.vue` 传 fetch-data-when-create，并插 `P/VersionActions.vue:1–80`。表头版本 140、路径、备注 140、环境 100、别名 120、操作 100。行尾先打开、编辑 php.ini、禁用函数、错误日志、扩展，再接公共菜单。动作将点击行传给 AsyncComponentShow，打开目录直接用该行 path。
- `C/PHPFPM/Index.vue:1–34`。服务为 0，版本管理为 1。`P/List.vue:1–207,232–319` 调 Setup('php')，标题 PHP-FPM。顶部自定义目录和刷新，加载时禁刷新并转动，表格有遮罩。列为版本 140、路径、环境 100、别名 120、服务 100、操作 100。无备注。无版本显示错误路径提示，前 3 行下方、其他上方，延时 600ms，路径可打开。服务忙显示 loading，运行时停止和重启，空闲启动。更多菜单文件项和 PHP 同序，Windows 隐藏 php-fpm.conf、FPM 日志、慢日志，扩展后插 FastCGI 进程数，再接公共菜单。
- `C/ServiceManager/{base.vue:1–192,EXT/index.vue:1–46,76–116,EXT/store.ts:66–119,146–291}`。22px 更多，深色 left-start 无箭头，17px 菜单图标。before-enter 请求 PATH，插槽后添加到 PATH、设置别名、Windows 删除。FPM 仍传 php，别名按 bin 取名逗号连接。`F/Tool.win/alias.ts:16–93` 生成 .bat 时 php-cgi.exe → php.exe，写 FLYENV_ALIAS 和 PATH。详见 [PR06](helper-project-routes-pre.md)。
- `C/PHPFPM/{FastCgiWorkersAction.vue,FastCgiWorkers.vue}`、`W:94–120`、`F/Php.win/FastCgiWorkers.ts:51–102`。挂载和打开前取数，默认 4，整数 1–64。按安装路径普通权限排队更新 PhpDir/fastcgi-workers.json。运行且不忙时另询重启。
- `P/Extends.vue:1–27,51–67,189–198` 的 80% 扩展抽屉顶栏 Memo 图标、`P/DisableFunction.vue:18–23,466–475` 右上 php.ini 均可叠开同一行 Config，不引出扩展下载权限。
- `src/render/style/index.scss:527–585,2656–2685,2739–2777`。三个文件抽屉均宽 75%，无系统标题、关闭销毁。host-vhost 满宽高纵向，导航 55px、左右 pl-3 pr-5，返回区域含 24px 内缩 3px 的图标，hover #fdab1f，ml-3 标题显示功能、版本和安装路径，长标题截断。正文 flex-1 裁剪。配置及日志不点遮罩关闭，底栏高 60px、左右内边距 20px。禁用函数未设置遮罩关闭覆盖，沿用默认，操作在顶部。中英文来自 `src/lang/{zh,en}/{php,conf,base,common}.json`，延时和提示按实际组件核对。

## PHW-03　ini 路径、首次生成、CA 和缓存

`P/Config.vue:52–105,374–376`、`C/Conf/setup.ts:36–57,78–90,350–352`。弹出后默认 typeFlag 为 php，按 `php:K` 查 ConfStore.phpIniFiles。非空直接用，未再 getIniPath。无值则向 app-fork:php 发 getIniPath 并传本行普通对象。响应解绑，code 0 时存路径并 save，失败解析成空字符串。默认文件为取得路径再加 .default。ConfStore 连同 typeFlag 对应的显示模式写入本地 `PWS-CONF-STORE`，初始化解析失败忽略。原版这里无过期时间和主动清理，缓存仍有值但文件已删会禁用编辑，不自动回到创建分支。

禁用函数和错误日志传的却是裸键 `K` 对应缓存，读取不到传空串。仅禁用函数成功后回填裸键。只打开一次 Config 没有为其他两页填裸键。两者在非空路径已失效时也不重试 getIniPath。切换同版本不同安装不能按版本串共用缓存。渲染缓存值不能替代 Rust 后端对当前安装的核验。

### W:122–237 的两条 CA 路径

- 每开 Config 抽屉另发 `app-fork:php/initCACertPEM`，不等待路径查询，不以此作为打开前置。若 `D/server/CA/cacert.pem` 不存在则普通建目录、复制内置 `Static/tmpl/cacert.pem`，异常吞掉并返回 true。回调仅解绑。已存在不覆盖。没有下载、信任证书、安装 CA 或系统证书库操作。
- getIniPath 直接检查 `V/php.ini`。有则只返回路径，不读内容、不补 .default 或 CA。没有先看 `V/php.ini-development` 再 `V/php.ini-production`。前者存在则先完整初始化并复查 ini 是否存在，仍无时才试后者。读取或写入抛错会结束请求，不是捕获后自动改用另一模板。都无则拒绝 `common.error.phpiniNotFound`。Config 将请求失败显示为缺文件状态，禁用函数和日志的失败表现见下。
- 初始化按 UTF8 读模板，首次字面替换 `;extension_dir = "ext"` 为启用行。按以下固定顺序仅在 `V/ext/php_<名>.dll` 存在时追加换行及 `extension=php_<名>.dll`，xdebug 唯一用 zend_extension。无自动去重，无外部扩展列表，无 opcache 特例。

  `redis, xdebug, mongodb, memcache, pdo_sqlsrv, openssl, curl, gd, fileinfo, zip, mbstring, mysqli, pdo_mysql, pdo_odbc, intl, exif, simplexml, xml, dom, xmlreader, xmlwriter, json, bcmath, sodium, soap, ldap, imap, sockets, pdo_pgsql, pdo_sqlite, sqlite3, iconv, ftp, gettext, shmop`

- 在初始化本身另将 CA 路径反斜杠转正斜杠，建目录，缺文件复制同一资源。这条路径未吞异常，失败会阻断后续 ini 写入。对 `;curl.cainfo =` 和 `;openssl.cafile=` 各替换第一处并写带双引号的路径。然后 IniParse 按 PHP 区依次设置 user_ini.filename 为空、max_execution_time 为 120、max_input_time 为 120、memory_limit 为 256M、post_max_size 为 200M、upload_max_filesize 为 200M。
- 先写 `V/php.ini`，后写 `V/php.ini.default`，两份同内容。若第二份失败，第一份已经存在。再次 getIniPath 会复用第一份并跳过缺失默认文件。原版初始化不会检查预先存在的 .default 是否为用户文件。与新版数据保护冲突须单列，不能擅自放开覆盖。

### 相邻调用者

- `F/Tool.win/path.ts:552–580` 在 PHP 更新机器 PATH 成功后才尝试 getIniPath。导入或初始化失败只记诊断，PATH 仍为已提交，随后按刷新结果提示。移除 PATH、普通扫描 `W:595–649`、单开别名对话框均不调用此初始化。
- `W:517–548` 启动先 #initFPM，再 getIniPath，补缺失 php-cgi-spawner.exe，再删旧专用运行副本、从 V/php.ini 复制到 `V/php.phpwebstudy.90<num>.ini`，按当前 worker 数启动。编辑目标是原 ini，不能将运行副本或 PhpDir 的其他配置当目标。`W:55–67,651–719,739–749` 已载入、扩展目录、本地及库操作也会取 ini。扩展编辑另有 `IniMutation` 冲突检测，不能把它解释为原版通用 Config 或禁用函数走同一锁。
- `C/FrankenPHP/VersionActions.vue:1–39` 仅 Windows 的另一入口传 typeFlag=frankenphp，取 `frankenphp:K` 并发 app-fork:frankenphp/getIniPath，仍另发 php/initCACertPEM。`F/FrankenPHP/{index.ts:42–71,PhpIni.ts:1–59}` 独立处理模板，补或修正 extension_dir、过滤已启用扩展、保留末尾 LF，无这里的六项 PHP 默认变更和模板内 CA 改写。仅说明共享消费者，不能把两个初始化逻辑合并或据此扩建整个模块。

## PHW-04　编辑器、默认与导入导出

`P/Config.vue:1–35` → `C/Conf/{drawer.vue:1–147,setup.ts:70–393}`。上方标题 `php.ini - <版本> - <安装目录>`。正文为 v-show 的原始 Monaco 及仅常用设置模式挂载的 p-2 滚动区。底部 gap-3，小号单选图标组“配置文件 / Raw File”“常用设置 / Common Settings”，默认原始，按 typeFlag 恢复上次模式。接定位、保存、加载默认一组，再接加载自定义、另存一组。均上方提示延时 600ms，图标 w-5 h-5，保存有红点，无 URL 动作。Ctrl+S 与保存按钮调用同一函数。

1. 先分别判断当前文件与默认文件存在性。路径缺失或不存在时正文为 `base.configNotFound`、编辑只读，定位、保存、加载默认、自定义加载、另存均禁用。原始/常用切换按钮没绑定该 disabled。默认按钮还要求当前 .default 存在。非 Windows 的 /etc、/private/etc、/opt/local 显式禁用条件不套用到 Windows。挂载及 disabled 改变后 nextTick 读取，默认配置仅判 exists，未点击不读其正文。
2. 当前配置普通 `fs.readFile` → 设 config 基线 → 创建或更新编辑器，语言默认 ini，关闭换行，CtrlCmd+S。onDidChangeModelContent 比较 editor 值与基线控制脏点。切显示模式保存偏好。关闭时销毁编辑器。原版无额外放弃修改确认。定位是显示所在文件夹，不执行文件。
3. 保存时若禁用或编辑内容和基线完全相同，直接返回。否则 `fs.writeFile(原路径,当前编辑器文本)`。仅成功时更新基线、清脏、记录时间、安排重启并显示成功。未等待重启成功。此组件只有 then，未给失败写入独立的 MessageError 分支，不能把失败回传改成成功。重启边界见下。
4. 默认只加载 `<实际 ini>.default`，disabled 或无此文件的按钮不可用。直接调 getDefault 且 defaultDisabled 为真才提示 `base.needSelectVersion`。PHP 不传 defaultConf。点击后 `fs.readFile`，先按是否不同设 changed，再替换内存 config 基线且刷新编辑器，未写磁盘。因 save 比较基线，刚加载后无进一步编辑直接保存会返回。不能假定此动作立即恢复文件或重启进程。后续输入触发的脏点按新基线计算。
5. 加载自定义的系统对话框用 openFile、showHiddenFiles，取消或无选中不做事。只取第一项，先普通 fs.stat，严格大于 5 MiB 提示 `base.fileBigErr` 并退出，等于上限允许。然后 `fs.readFile` 进入与默认同一更新顺序，不改变原文件路径。stat 自身无提权。原版 stat 回调在判断 err 前访问 stats，选完文件即失效时可能异常，不能据此推定无条件读取。
6. 另存用 showHiddenFiles、createDirectory、showOverwriteConfirmation，默认名称确为 `apache-custom.conf`，Config File 过滤扩展 ini。取消或无路径返回。对话框确认后才读取编辑器当前文本并 `fs.writeFile(选中路径,文本)`，成功仅提示，不更换编辑目标、不清原脏点、不更新基线、不重启。原版没有“另存一律可提权”的豁免。
7. 默认文件存在性和点击后实际读取分开验证，首开不可为预读 .default 额外弹授权。

### 保存后的重启目标

`P/Config.vue:20–29` 传 version，`C/Conf/drawer.vue:77–105` 也声明 version，然而构造给 ConfSetup 的 p 时未带它。`C/Conf/setup.ts:131–180` 因而实际取 `BrewStore.currentVersion('php')`。`src/render/store/brew.ts:101–125` 若无 current 且有 installed，取首个并保存 current，已有 current 则按路径和版本找。此值在抽屉 setup 时取得，可能与点击行不同。只有模块为服务、有 current、运行且未忙才在保存后约 800ms 尝试 restart。原版 clearTimeout(timer) 后没把新句柄赋回，不能据此承诺密集保存会合并。重启返回后如期间又保存则再调，catch 的重试上限为一次。`src/render/core/Module/ModuleInstalledItem.ts:233–239` stop 非 true 就返回，不继续启动，返回错误串与抛异常的重试路径不同。原版跨行风险已确定，保留 Rust 版本与运行代次校验。

## PHW-05　常用设置的读写

`P/Config.vue:105–372`、`C/Conf/{drawer.vue:128–138,common.vue:1–51,commonItem.vue:1–97}`。无分组折叠。网格列数默认及 md 为 2，lg、xl、2xl 分别 3、4、5，gap-4。每卡头部有启用复选、可选择文字的截断名称、15px 问号和顶部说明。未启用时禁用对应输入、选择及文件按钮。按原定义顺序如下，值为首次未找到时的表单候选，不是模板写入值。

|顺序|字段和初值|控件|
|---|---|---|
|1–5|log_errors On、error_log 空、display_errors On、short_open_tag On、file_uploads On|error_log 是文件输入，其余下拉 Off、On|
|6|cgi.fix_pathinfo 1|PHP-CGI 区，下拉 0、1|
|7–11|max_execution_time 300、max_input_time 60、memory_limit 128M、post_max_size 20M、upload_max_filesize 20M|trim 文本|
|12–15|max_file_uploads 20、default_socket_timeout 60、error_reporting `E_ALL & ~E_NOTICE`、date.timezone PRC|trim 文本|
|16–17|curl.cainfo、openssl.cafile，均为带双引号的 BaseDir/CA/cacert.pem|各在 curl、openssl 区，文件输入|

未另标区的项都用 PHP 区。文件图标打开普通 openFile、showHiddenFiles，默认使用字段值。取消无变化。取首项，CA 两项先 pathHandler 包引号，再 normalize。选择只更新内存，不读取目标或导入证书。

- 监听 type、disabled、configIndex，在可编辑且常用模式时取实际 editor 文本。文本变化或首轮才重建设置，先停旧 watcher。按 IniParse.get 结果是否为字符串决定 enable，沿用原对象的值兜底。深度 watch 500ms 防抖，重写所有卡到内存，启用的 set，关闭的 remove，文件项额外包双引号。再写回隐藏的 editor，仍须点击保存。没有卡片触发的后台写盘。建议核立即保存、切换到原文后再改、关闭前尚有待执行回调。
- `src/render/util/IniParse.ts:1–60` 构造即 CRLF 转 LF。get 用正则和等号拆串，找首个键名严格相等的匹配，无区段限定。set 全文替换匹配行，未找到才在首个未注释区头后插入或追加区。remove 全文删除匹配行。原版表达式直接拼键名、允许部分 # 前缀、未按区精确锚定。重复键、同前缀、行尾注释、嵌套引号、已有引号的 CA 路径再包一层都可能受影响。不可为追随这些副作用删除新版对未编辑内容的保护。

## PHW-06　禁用函数

`P/DisableFunction.vue:1–95,274–520`。顶部返回、禁用函数与版本及目录，右侧两个主按钮 php.ini、保存。正文 p-3 卡片，左侧可清空的 trim 搜索，右侧加号。表格置于复选组内，满高，函数、居中状态复选、居中 150px 操作栏含铅笔和红色删除。候选与实际选中项是两套独立状态。

1. `97–283` 固定 169 个候选，首项 exec，末项 wordwrap。按原序初始化，再异步从 localForage 的 `app-php-disablefunctions` 读取，若真值包括空数组则覆盖。读取失败保留初始值。这是共享候选，不分安装根。加载不自动写该设置。
2. 并行调用 `app-fork:php/disableFunctionGet`，传本行和裸键 K 对应路径。`W:891–912` 非空则直接用该路径，否则 getIniPath。路径存在才用普通 UTF8 readFile 及 ini 包 parse，先 `config.PHP.disable_functions` 再顶层，按空值合并操作符选取，PHP 区空串不会回退。逗号切分、trim、丢空、不排序不去重。不存在返回空对象。仅 code 0 且带 iniFile 才存裸键 K、保存 ConfStore、赋实际路径和选中列表。失败无路径，不显示保存成功。选中项排在前面，然后候选中未选的原序追加。中英文搜索都转小写，函数名包含搜索串或搜索串包含完整函数名均命中。
3. 添加和编辑用提问框，确认前 trim，非空、与其他候选严格区分大小写校重、符合 `^[a-zA-Z_][a-zA-Z0-9_]*$`。空、重名、非法分别显示 `php.disableFunction.{emptyFunction,sameName,invalidName}` 并保留弹窗。编辑原名未变直接关闭。新增在候选首位插入，编辑原位置替换，删除经警告确认后滤掉该名。先后区别是新增及删除在持久化成功后更新视图，编辑先更新、失败回滚。成功或失败各有提示，取消无改动。
4. 原版的编辑、删除仅针对候选。ini 中存在而候选没有时 index 为 -1，点击编辑或删除直接返回。候选改名或删掉不改当前复选列表，因此已勾选旧名可以继续显示。仅勾选不会改候选或写 ini。右上 php.ini 再开 Config，关闭后没有自动重取禁用列表。
5. 顶部保存无 iniFile 直接返回。否则通过渲染旧读重读**当时**的 ini，以 IniParse.set 在 PHP 区设置 `disable_functions = <当前复选按序逗号拼接>`，空选仍写空值。再等 `fs.writeFile`，成功提示、失败显示异常，不关闭、不重新加载、不重启。读取和写入分别遵循 PHW-01，初取列表权限不足并不自动开放此保存路径。若先前成功、保存前重读被拒，原版空串可能发展成覆盖。此为数据保护冲突，不可把空串当读取成功后继续覆盖。

## PHW-07　错误日志

`P/ErrorLog.vue:1–76` → `W:240–253`。打开后用本行和裸键 K 对应路径一次性发 `app-fork:php/getErrorLogPathFromIni`。路径兜底和普通读取与禁用函数相同，取 `config.PHP.error_log ?? config.error_log ?? ''`，不查 log_errors 开关，不将路径重写成某个安装目录的默认日志，不更新 K。code 0 才赋 file。没有为缺文件建立新的日志。刷新只读已经解析的日志文件，不重新解析 php.ini。

- `C/Log/{index.vue:1–30,setup.ts:10–89,132–178,tool.vue:1–28}`。初始可能先显示 `base.noLogs`。文件变化先清 currentFile 再 nextTick 赋值，异步普通 exists，文件存在时取全量正文。只读 Monaco 开启换行，内容改变下一 tick 更新，无明确的 5 MiB 上限。初读结束后关闭旧 watcher、建立当前监听，change 时再读，刷新也会重建监听，卸载销毁编辑器并关闭 watcher。`src/render/util/NodeFn.ts:37–56`、`src/main/core/AppNodeFn.ts:765–792` 只监听 change，路径为 watcher 键，未承诺并发同路径抽屉共享、轮换或异常重连。
- 底部按打开、刷新、清除排列，20px 图标内缩，提示延时 600ms。无路径或不存在均禁用。检查中动作返回，失效调用报 `base.logFileNotFound`。打开是定位，刷新为 getLog，清空直接 `fs.writeFile(file,'')`，未增加确认。成功才清显示文本并提示。普通不存在与存在的空日志区分，后者动作仍可用。
- **第二通道的反例。** `C/Log/setup.ts:65–81,91–129` 的 read.catch 写有 app-fork:tools/readFileByRoot，但旧 readFile 对常规失败解析为空串，通常不会进入 catch。清空失败时 Windows 确会另发 app-fork:tools/writeFileByRoot，判断响应 code。`F/Tool/index.ts:104–131` 有此名，实际 Windows 选的是 `F/Tool.win/index.ts:33–310`，没有这两个方法。`F/Base/index.ts:58–67` 缺方法拒绝 `No Found Function: <名>`，所以旧 UI 可能以这条消息或失败兜底覆盖原始错误。这里没有第二次 UAC、提权重试或先删再建的授权。不得把这条 fallback 当成通用高权限文件 API。

## PHW-08　Rust 固定起点反查与保护冲突

`/tmp/flyhelper.start` 既有 PHP 模块、VersionDrawer、Wire、契约、Conf/Log、扩展、扫描和测试改动，不能归成本次新增。下称 `R=crates/modules/php/src`、`T=src/modules/PHP`。复用已有保护和控件，按 Windows 入口适配。

|对象和定位|已有实现、必须区分的行为|
|---|---|
|`T/Module.tsx:62–76,103–149,211–303,357–397`、`crates/application/src/composition.rs:551,676–689`|已有 php 和 php-fpm 共用 provider，状态按 bin，界面平台仅 macOS/Linux，宿主 PHP 注册在 Unix 下。pools 的 FPM 专属三项未按 Windows 隐藏。只放开平台标识不能证明真实操作可达|
|`T/{Module.tsx:148–201,223–298,VersionDrawer.tsx:8–26}`、`src/components/ModulePage/VersionDocuments.tsx:31–64,90–139`|已有 75% 抽屉、选中行、独立禁用函数和扩展入口、initCaCert、documentTarget 及配置和日志文档。请求回调检查页面存续，失败可重试。当前按 bin、版本、目标 kind 维护。保留身份，不把渲染传来的 V、缓存路径或相同版本号视为授权|
|`R/document.rs:74–113,180–274,278–301,334–408`|校验扫描记录、canonical 路径、指纹和适用的包归属。Unix 从 CLI 或 php-config 配置导入私有副本，未命中用资源，目录按 bin 哈希定位，补私有 FPM 文件。CA 用内置资源和不可覆盖发布。默认值来自编译进程序的 php.ini。Windows 原版针对安装目录和实存 .default，不能把 Unix 私有文件生成规则当作其授权。保留锁、文件身份、修订、私有目录及不可覆盖保护，不增加初始化提权|
|`T/Ini.ts:1–55`、`T/PhpSettings.tsx:35–47`、`R/{ini.rs,disabled.rs:43–127,185}`、`T/DisabledFunctions.tsx:111–225`|已有相同 17 项及 169 个候选。保留按有效指令编辑、跳过非全局段、保留其他行和换行、候选和选择分别校验 previous 的保护。候选文件 disable-functions.json 与当前行 ini 分离，候选防重复、校验名称。读取异常、并发编辑、候选持久化失败不得变成清空用户文件。TSX 选中项有去重和忙碌/错误状态，原版首读可保留重复|
|`src/core/Module/ConfigRestarts.ts:26–100`、`T/Module.tsx:149–171`|保存前捕获该 bin 和 generation，提交修改才调度，800ms 合并，检查状态代次，取消过期操作，按适用原因至多重试一次。保留准确行保护，不能为重现原版漏传 version 而跨行启动或停止|
|`src/components/Conf/index.tsx:111–164,291–345`、`src/bridge/ModuleClient.ts:70–98`、`ext/flyenv-native/src/lib.rs:465–478,557–590`|已有默认、导入、另存及模式记忆。默认正文在挂载预取，导入/默认替换草稿，保存语义和原版基线替换有差异。按当前名称推导 PHP 的非 macOS 提示名 php-custom.ini，原版提示 apache-custom.conf。原生选择器拥有实际路径，不能让前端直接提供任意受保护目的地|
|`crates/application/src/lib.rs:595–617`、`crates/core/src/files.rs:17–43,161–290`|导入选中常规文件，5 MiB 及读取身份检查。Unix 另有限制链接。导出 8 MiB 限制，拒绝应用根内、非普通目标并保护覆盖。同根时，原版允许的业务根与新版另存可写目标无交集，不能为制造提权成功案例开放受管目录。普通用户可写的外部目标仍按原生选择器和保护范围处理|
|`R/document.rs:302–333,410–454`、`src/components/Log/index.tsx:59–66,86–166,245–255`、`crates/core/src/files.rs:647–664`|既存 PHP 日志仅该安装私有 var/log 直接子文件且扩展 log，相对路径从私有 var 解。区分无配置、缺失、空文件。每 850ms 增量刷新，清空前确认并比对 cursor.id，错误日志不接受无确认的普通 clear。不同于原版原串、全量监听及直接清空。保留目录隔离、实际文件身份与确认保护，不能因 error_log 指向外部文件就获得读写权限|

## PHW-09　历史、可复验输入与状态

- 原版 `03f53646`、`c18ae1c9` 分别引入禁用函数 UI 保存和 Windows 的普通读解析。`2976bfdd` 在 PHP-FPM 的 action 插槽加入 FastCGI 数量。`04e7f0a3` 将 Config 的路径查询及缓存按类型隔离。`f84aed13` 为主进程增加严格读取、访问拒绝分流和写失败终态。`548e4c52` 核对日志第二 IPC 的响应，`96a8f0bf` 收紧 Unix 分支。当前 `scripts/windows-helper-path-args-test.ts:16–27` 区别 PATH 数据与文件路径上溯。`scripts/php-windows-extensions-test.ts:518–536,561–599` 覆盖扩展锁和并发修改，不直接覆盖这三页。
- `885e2c2b` 已删除的断言从 `043533fa41973ca81e9bb3863a99314fb637bbe3` 查 `scripts/{windows-privilege-routing-test.ts:93–170,windows-helper-send-test.ts:240–245,358–396,php-fastcgi-workers-test.ts:14–76,frankenphp-php-ini-test.ts:18–49}`，核对普通优先、UAC/Helper 分路、非权限错误、超时、真实入口和专属模板。固定原版脚本未找到覆盖完整 PHP 三抽屉及旧 read 空串组合的直接用例。
- Rust `crates/application/tests/{php_fpm.rs:36,387–435,446–609,wire/php.rs:147–164,franken_catalog.rs:252–275}` 分别查多实例、伪造行、日志轮换与外部文件、候选和选中陈旧值、导入导出保护。`R/disabled.rs:185` 有有效键和换行断言。对比固定原版 `P/DisableFunction.vue:103–271` 及 `R/disable-functions.txt`，仅移除列表语法后 169 项原序逐行相同。

建议用同版本两套隔离安装 A、B 和受控故障重复以下操作，记录 UI、IPC 次数、授权选择、前后文件内容及进程身份。

1. 隐藏 PHP 仅保留 PHP-FPM 后进服务，及反向切换。按 Windows 菜单验证五项、FastCGI 插槽、公共项及三个隐藏项，直接和从禁用函数、扩展嵌套打开同一 B 的 ini。比较冷启动、热缓存、已删文件、同版不同目录。A 运行 B 停止，保存 B 绝不能重启 A。
2. 已有 ini 无默认文件、仅 production、两模板同时存在、development 读拒绝、CA 复制失败、第二份写失败各跑一次。核模板顺序、35 个 DLL 候选、六项初值、CA 是否覆盖、部分成功保留、默认按钮和再次打开，初始化不应请求提升。
3. 在普通读写、首次权限拒绝但再次普通成功、UAC 取消、Helper 拒绝、已提升仍拒绝、磁盘满、外部根、同名前缀根、等待中替换链接下分别测主文件、默认、自定义、另存。检查首开不预读受限默认、5 MiB 与多 1 字节、加载后直接保存与编辑后保存的差异、无修改和失败不得重启。
4. 两版本共享候选而复选不同，加入仅见于 ini 的名称、段内空值和重复键。搜索、编辑改名、删除、取消、持久化失败、重开、嵌套编辑后保存、重读被拒和并发修改。确认未选候选不会写 ini，失败不能清除其余配置。
5. 测 error_log 为空、缺失、空文件、追加、轮换、外部路径、其他安装、链接、清空取消和拒绝。初取 ini 被拒不弹权限，已定位且允许范围内的实际日志读取拒绝才可能分流。清空不能删除文件、截断换名后的新文件或重复弹 UAC，关页后监听应回收。

本次只读源码、历史与断言，并静态比对候选。未运行 cargo、NSH、GUI、授权、服务或系统写入。真实 Windows 效果、截图和实现后审仍待验，不能由此宣告完成。
