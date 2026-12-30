# Windows 安装行如何触发帮助程序

独立前审，范围为 PHP、Composer、Gradle、Erlang、Java、Node 的安装发现、别名、切换和直接附带动作。依据原版 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，先从入口到副作用独立追踪，再查 Rust `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 与 `/tmp/flyhelper.start`。原版下文默认路径前缀为 `src/`，组件相对 `render/components/`，模块后端相对 `fork/module/`。编号供逐项比对。

本轮仅做源码和历史静态调查，未看主清单、实现差异，未运行构建、GUI、脚本测试或 Windows 操作。结论为已确认来源、入口与起点差异，尚待主清单比对、平台测试和独立后审。单独查到扫描函数、别名服务或管理员协议，均不足以证明正式窗口可达。

## WCS-01 目录选择和授权来源

`main/core/ServerManager.ts:27`、`main/utils/RunPath.ts:24–82`、`main/utils/ServerPath.ts:105–147` 选择一个运行根 D。

1. 有非空 `FLYENV_DATA_ROOT` 取其绝对路径。否则 Windows 开发模式取 `resolve(__static, "../../../data")`。
2. 便携版使用 `PORTABLE_EXECUTABLE_DIR`。其下已有 `PhpWebStudy-Data` 优先，否则取 `FlyEnv-Data`。
3. 安装版 E 为 `app.getPath("exe")` 的文件路径。依次检查 `A = resolve(E, "../../PhpWebStudy-Data")`、`resolve(A, "../../PhpWebStudy-Data")`，前者存在即停。均不存在时取 `resolve(E, "../../FlyEnv-Data")`。原实现将这三个候选的反斜杠改为斜杠。

`AppDir = D/app`，`BaseDir = D/server`，`PhpDir = D/server/php`，`Cache = D/server/cache`，`env` 与 `alias` 在 D 下。用户配置和 Electron session 目录见 `main/index.ts:9–20`，不可把配置根当业务运行根。`main/core/ConfigManager.ts:147–199` 的 PHP 自定义搜索目录初值为空，其余用空数组回退。`ServiceManager/customPath.vue:69–131` 按 `setup[flag].dirs` 独立保存，允许选目录、创建目录、显示隐藏项，取消无变化。新增、替换、移除列表项后深度监听保存并标记安装列表失效，关闭时有变化才回调刷新。移除仅撤掉搜索目录，不删除其文件。

测试同时布置两个旧目录与新目录、便携根加环境覆盖、显式隔离数据根、不同卷、Unicode/空格目录。断言每个派生路径来自同一个 D。自定义目录和 PATH 命中只是版本来源，不能据此扩大受保护的文件操作范围。

## WCS-02 正式入口与控件

`render/App.vue:1–10,62–86` → `Main.vue:1–16` 的标题栏、首次模块引导、路由、满高容器内侧栏和内容。90% 抽屉供工具箱，安装表从模块进入。各下列 `Module.ts` 的语言模块均无 Windows 排除。侧栏依次核实可见性、当前模块与选中页签。`render/style/index.scss:2656–2685,2739–2777` 的 version-manager 为上下弹性布局，高度和上限 100%，头不收缩，左右分列，主体零内边距、填满并裁剪，service-table 满高，当前值 `#409eff`，长路径省略。

| 编号 | 正式源组件，页签按 0 起算 | 画面与动作 |
| --- | --- | --- |
| WCS-02a | `PHP/Index.vue:9–32`、`Java/Index.vue:9–38`、`Erlang/Index.vue:9–26`、`Nodejs/Index.vue:9–14` 的 1，`Gradle/Index.vue:9–21` 的 0 | `ServiceManager/base.vue:2–194`。标题及 24px 文件夹，右侧刷新图标，加载时禁用并转动。版本 140、路径自适应、备注 140、环境 100、别名 120、操作 100。版本与路径按应用环境高亮，路径可打开目录，空版本显示错误提示。`PHP/VersionActions.vue:2–20` 依次注入打开、编辑 php.ini、禁用函数、错误日志和扩展。 |
| WCS-02b | `PHPFPM/Index.vue:9–17` 的 0 → `PHP/List.vue:28–208` | 共用 `php` 的版本、PATH、别名。版本 140、路径、环境 100、别名 120、服务 100、操作 100。无备注，版本和路径无上述 current 绑定。启动、停止、重启的忙态与 PATH 独立。 |
| WCS-02c | `PHP/Index.vue:22–31` 的 3 → `VersionManager/all.vue:1–86,120–126,173–184` → `VersionManager/local/index.vue:18–164` | Composer 在 PHP 中。Windows 有本地与静态来源，`VersionManager/setupAll.ts:15–23,139–178` 优先已有 `LibUse[typeFlag]`，默认本地。本地表版本 200、路径、备注 140、环境 100、别名 120、操作 150。`local/setup.ts:40–79` 对版本和路径用系统目录列表及 bin 父目录判断当前。切换来源和选中版本不触发机器写入。 |
| WCS-02d | `Nodejs/Index.vue:12` 的 2 → `Nodejs/List.vue:6–28` → `Nodejs/default/index.vue:1–14,48–129` | 另一套 Node 管理器，Windows 只有 FlyEnv。表头及行高均 59，自适应宽高。版本单元点击复制命令，当前列点击切换。详见 WCS-06。 |

共同的环境列和表头提示延迟 600ms，17px 勾选图标按应用已设、仅系统已设、未设悬停展示主色、警示色、悬停样式，操作中显示该 bin 的加载态。别名列按 bin 拼接逗号分隔名称。`ServiceManager/EXT/index.vue:2–116` 提供 22px 更多按钮，左上定位的深色弹层、无箭头，展开前刷新 PATH。先呈现页面插槽，再呈现添加到 PATH、设置别名、Windows 删除。菜单的 PATH 项选中仍显示 `base.addToPath`，点击交给同一切换逻辑。别名项先隐藏弹层，再打开列表。删除版本属于另一个业务动作，有独立归属保护。

## WCS-03 安装发现与状态归属

`ServiceManager/setup.ts:31–35,67–75,136–145,199–211`、`VersionManager/local/setup.ts`、`render/core/Module/Module.ts:29,126–309`。模块拥有安装列表、已取标志、并发等待者和超时。服务页传 `fetchInstalled(true)`，数据目录未就绪时走既有重试。无重试标记的调用直接返回 false。已取数据可复用，显式刷新先清标记，同一轮请求合并，fresh 等前轮结束后再取，60 秒超时处理晚到结果。发 `app-fork:version/allInstalledVersions([flag], setup)`。`Version/index.ts:67–88,162–219,311,410–430` 选择相应平台模块、清目录缓存，分模块聚合，每个失败任务独立回退空集合并补 typeFlag。

`fork/util/Version.ts:21–72,354–498`、`fork/util/Dir.ts:65–85`、`fork/Fn.ts:406–420` 规定如下搜索顺序。

1. 先收集本模块自定义目录，再用 `where.exe <精确文件名>`，隐藏窗口，60 秒超时。按输出行 trim，存在的文件取真实路径父目录追加。查找失败仍扫描其余来源。两类目录逐个查，最大深度 1，然后查 `AppDir`，最大深度 2。入口深度 0，最大深度那一层仍检查文件。
2. 每层依次检查自身、bin、sbin 下该名字，取第一个实存普通文件的真实路径命中后终止该层向下遍历。子目录可为指向目录的链接。已查目录按真实路径去重，浅扫描已覆盖的同一目录随后可能被跳过。不要把所有根强行合一或按版本号消重。
3. 由真实 bin 向上找最近的精确 `bin` 或 `sbin` 段，取其父为安装根，未找到取可执行文件父目录。真实 bin 去重，`versionFilterSame` 从尾部弹出，遇更早重复则跳过。同版本、不同路径保留。`versionFixed` 按点分段取整数，非数字回退 0，比较后降序。num 为前两段拼接转数值，缺失为 null。
4. `fork/TaskQueue.ts`、`fork/util/Version.ts:96–177`、`fork/util/BinVersionCache.ts:10–69`。普通探针并发受 CPU 数限制，任务结算释放。有效非空版本以规范路径、mtimeMs、size 复用，Windows 路径统一斜杠和小写。缓存异常回退实际探测。命令工作目录为该 bin 父目录，输出合并 stdout 再 stderr，转 LF，取第 2 捕获组并 trim。执行失败保留命令和输出错误，未匹配可得 undefined。上述 60 秒 where 限制不能证明每个程序探针同样设置超时。
5. 原版 `enable = version !== null`，故 undefined 与 null 不等价。服务表仍能显示错误行和路径，不能凭 UI 选中态放宽 Rust 文件授权。复用同 path 与 version 的行时保留 run、running。只对 isLocal7Z 应用排除列表，另同步静态安装标记和备注。非 PHP 默认版本若路径与版本不再匹配启用行，选第一条有版本且启用的行，按选项保存。该逻辑没有机器 PATH 写入。

## WCS-04 六类真实文件和版本探针

下表相对于 AppDir，v 代指版本数字串。线上 installed 判据只用于对照目录，扫描不能依赖在线查询、下载、安装或软件包数据库。探针全部在普通进程执行，不交给 Helper 执行用户指定程序。

| 编号与源文件 | 默认安装位置与实际发现 | 版本与例外 |
| --- | --- | --- |
| WCS-04a `Php.win/index.ts:595–648` | `php-<v>/php.exe` 是在线行存在标记，已安装行扫描 `php-cgi.exe` | `-n -v`，匹配 `PHP `、2 至 5 段数字、空格。PHP 别名执行 CLI，不能运行 CGI 代替，也不能只凭 CLI 生成已安装行。 |
| WCS-04b `Composer/index.ts:28–155` | `composer-<v>/composer.phar`，安装时复制 phar 并写 bat，扫描只找 `composer.phar` | 读 UTF-8 文件找 `public const VERSION = '2.7.1';` 形态的 2 至 5 段数字。普通失败信息换行转 `<br/>`，仅成功值入缓存。不执行 phar、PHP 或启动脚本。 |
| WCS-04c `Gradle/index.ts:30–109` | `gradle/<v>/bin/gradle.bat`，找 `gradle.bat` | 探测前排除安装路径含 `gradle-completion` 的行。`--version`，匹配 `Gradle ` 后 2 至 5 段数字，允许后缀。 |
| WCS-04d `Erlang/index.ts:26–104` | `erlang-<v>/bin/erl.exe`，找 `erl.exe` | 用真实 bin 的上两层目录名去掉第一个 `erlang-`，不执行 erl，不用 `epmd.exe`。例如 `C:/otp/27.2/bin/erl.exe` 得 `27.2`。`Erlang/Index.vue:22–24` 虽传 has-static=false，`VersionManager/index.vue:83–85` 在 Windows 仍表示静态页。 |
| WCS-04e `Java/index.ts:29–122` | `<type>-<v>/bin/java.exe`，type 缺省 `Java`，找 `java.exe` | `-version`，原正则见第 86 行，双引号开头、双引号或下划线结束。stderr 的 `java version "1.8.0_382"` 取 `1.8.0`。不会要求固定供应商前缀。 |
| WCS-04f `Node.win/index.ts:517–588` | `nodejs/v<v>/node.exe`，通用列表找 `node.exe` | `-v`，v 后 2 至 5 段数字，允许行尾附带内容。Windows `allInstalled()` 明确为空，不追加 fnm/nvm 记录。 |

反例应覆盖只有 php.exe、只有 php-cgi.exe、同版两个根、cmd/bat/exe 同名冲突、损坏 PHAR、版本常量跨读取边界、补全目录带探针、带下划线的 Java 8、含数字与文字的 Erlang 目录、错误输出、缓存失效和并发刷新。单独检查默认根、PATH、外部自定义安装源能否保留真实路径与来源身份，排除重新扫描后替换文件。

## WCS-05 环境列和机器写入

`ServiceManager/EXT/store.ts:21–24,66–90,146–296`、`Tool.win/index.ts:169–170`、`Tool.win/path.ts:49–125,135–322,400–581`、`fork/util/PATH.win.ts:154–193,272–328`。

- 读请求合并，20 秒超时移除监听，成功后 60 秒冷却。allPath 来自机器 PATH 中能解析的目录，appPath 来自 D/env 子项实际目录加 Windows 本地 `flyenv-app-env-dir` 记录。判断系统 PATH 通常用 bin 父目录，PHP 用 `dirname(phpBin ?? join(path, "bin/php"))`。应用标记还可匹配 bin 本身、安装根、bin 或 sbin。点击时另按 appPath 严格匹配 `item.path` 或 `item.bin` 才移除，否则更新。不能把系统继承的黄色状态视为移除条件。按 item.bin 防重入，重复调用直接 resolve。
- 添加先建 D/env，读取旧 junction 或目录符号链接，选中项按名称忽略大小写。只删除确认的旧链接。批量查询环境目录和安装目录卷格式，两者都为 NTFS 才期望 junction。由普通进程建 `D/env/<flag>` 指向安装根，核实真实目标，再次读取不匹配或期望存在却缺失时中止机器写入。非 NTFS、UNC 或查询失败走真实安装根。普通目录不能当旧链接删除。预处理早于机器授权，即使后续取消也要核对已发生的改变。
- WCS-05a 仅 Composer 在 phar 父目录依序补缺少的 `composer.bat`、`composer`，已有文件不覆写。前者用 php 启动同目录 phar 转发参数，后者用 bash 脚本解析所在目录后 exec php。按 `%COMPOSER_HOME%/vendor/bin`、`%APPDATA%/Composer/vendor/bin` 顺序尝试展开，首个绝对路径对应的原始变量表达式以 Windows 分隔符加入优先项尾部，无目录存在条件。
- WCS-05b 仅 Java、Gradle、Erlang 各写 `JAVA_HOME`、`GRADLE_HOME`、`ERLANG_HOME`，值为选中链接路径或回退的安装根，与 PATH 同次提交。仅 Erlang 在提交前用系统 PowerShell 的固定编码动作尝试将 FileSystem 的 LongPathsEnabled 写为 DWORD 1，隐藏、非交互、无 profile，60 秒超时。当前权限失败吞掉，不再提权。没有依据为其他模块设置 HOME、开启长路径或更改注册表其他键。
- 按机器 PATH 原串读取快照，写前复查链接目标。当前有效链接按模块名忽略大小写排序，同名再按原名。物理回退参与排序。逐根加入存在的 bin、sbin、同时具有 python.exe 和 Scripts/pip.exe 时的 Scripts、最后根目录。失效链接只供清理。移除可证归属旧根、新根、对应真实根与本次安装根的绝对项，再前置上述优先项。避免纯前缀误删同名兄弟目录，保留无关原值、顺序、重复和空段。移除操作只处理本次链接及安装根，不重建所有优先项，不清 HOME 或额外删除 vendor 表达式。
- `tools/setSystemPath` 带条目、配套变量与期望原串。仅第一次 `system_path_changed` 可重新读快照再构造一次。提交成功立即发起 `EnvSync.clean`，不等回执。仅添加 PHP 执行 WCS-07。刷新失败返回 refreshError，保留已提交结果，绝不回放写入。完成或拒绝后只有已明确写入才异步通知环境改变。
- 前端终态撤监听、清单行忙态。失败提示并 reject。成功合并系统和应用列表，按模块更新本地目录记录，缺失刷新列表时保留其他项。正常时另发 `Tools/SystenEnv` 的 `Setup.fetchList()`，不等列表返回即提示成功。刷新异常时只报已保存但刷新失败，不发该次列表请求。模拟未提交、取消、结果未知、写后刷新失败、同名路径被替换及第二次冲突，核对通知、清缓存和机器写入次数。

## WCS-06 Node 的第二条切换路径

`Node.win/index.ts:210–245,344–410` 与 `Nodejs/default/setup.ts:33–100,117–153`。FlyEnv 的 localVersion(default) 仅列 AppDir/nodejs 中名字以 v 开头并含 node.exe 的直接子目录，去首个 v 后 trim，按版本降序。nodejs 根缺失时返回空列表与空 current。D/env/node 及其 node.exe 存在才在真实目录运行 `node.exe -v`，取 stdout 去 v。独立列表不等同通用服务页，PATH 中的外部 Node 不应凭空进入本表。

版本单元复制 `export PATH="<AppDir>/nodejs/<v>/bin:$PATH"`，原显示没有 v 前缀，不能将它当作 Windows 写入目标。当前列已选勾也可点击，其他已安装行悬停可选，忙时显示加载。全局 switching 加行 switching 防重复。传给公共 updatePath 的 `path` 为 `AppDir/nodejs/v<v>`，`bin` 却为该目录下 `bin/node`。这是原版交互参数，实际验证应关联此目录的真实 node.exe，不能授予任意字符串执行权。成功启动重新取本地列表，finally 清忙态。

安装成功后返回 versions、current 和 `setEnv = !exists(D/env/node)`，环境目录已存在但无 node.exe 时也不自动切换。先回填本地状态，setEnv 为真时触发同一路径，随后清通用列表缓存并刷新和提示安装成功，不等待 PATH 结果。卸载没有此自动动作。Windows 隐藏 fnm/nvm，外部管理器探测跳过。下载和安装器的完整迁移属于 Node 业务，此处保留它与切换的联动验收，不据此增加扫描网络请求。

## WCS-07 PHP 配套 ini

`Tool.win/path.ts:556–579` 在添加 php 的机器写入明确成功后，动态加载 `Php.win/index.ts:135–238` 并等待 getIniPath。下面步骤均为普通文件操作，失败仅作诊断，继续刷新并通知。没有依据为这些步骤调用受保护文件写入、安装根证书、联网下载或重试提交。

1. 安装根已有 php.ini 则直接返回，不修复缺失的默认副本或 CA。否则先试 `php.ini-development`，再试 `php.ini-production`。每次选用模板后若 ini 已存在即返回。两者都不可用时拒绝并带 `common.error.phpiniNotFound`。实际读写错误与模板缺失要区分，不能以授权窗口掩盖。
2. 模板 UTF-8 文本先将首个 `;extension_dir = "ext"` 去掉分号。顺次检测安装根 `ext/php_<名>.dll`，实存才在内容末尾追加换行和 `extension=php_<名>.dll`。仅 xdebug 为 zend_extension。原版不对已有扩展行去重，不遍历启用所有 DLL。顺序如下。

   `redis, xdebug, mongodb, memcache, pdo_sqlsrv, openssl, curl, gd, fileinfo, zip, mbstring, mysqli, pdo_mysql, pdo_odbc, intl, exif, simplexml, xml, dom, xmlreader, xmlwriter, json, bcmath, sodium, soap, ldap, imap, sockets, pdo_pgsql, pdo_sqlite, sqlite3, iconv, ftp, gettext, shmop`

3. 确保 `D/server/CA` 存在，缺少 cacert.pem 才复制 `Static/tmpl/cacert.pem`，模板路径用正斜杠。分别替换首个 `;curl.cainfo =` 和 `;openssl.cafile=`，结果为 `curl.cainfo = "<路径>"`、`openssl.cafile="<路径>"`。`static/tmpl/Windows/cacert.pem` 与 Rust `crates/modules/php/src/cacert.pem` 同为 Git 对象 `0bf312fe5cc8c49d1791c220e13e1b7cf21539e9`。
4. `render/util/IniParse.ts:1–5,31–53` 先将 CRLF 转 LF。依次写 `user_ini.filename = `（空值）、`max_execution_time = 120`、`max_input_time = 120`、`memory_limit = 256M`、`post_max_size = 200M`、`upload_max_filesize = 200M`。匹配范围跨节，全局替换可匹配的键行，包含井号前缀，分号注释保留。缺键紧接首个未注释的 [PHP] 节头插入，连续缺项将呈逆序。若节不存在，trim 后追加节和键行。比较输出时包含空白、重复键和末尾换行。
5. 先写 php.ini，后写同目录 php.ini.default，内容一致。原实现主文件缺失时即使已有 default 也会写副本。若第二次写失败，第一份和 CA 的效果仍在，PATH 不变回旧值。保护已存在文件、外部目标和链接的 Rust 约束若与此冲突，保留约束并单列影响。

## WCS-08 别名与权限边界

`ServiceManager/EXT/alias.vue:2–124`、`aliasEdit.vue:2–47,84–175`、`store.ts:98–144`。列表窗与编辑窗宽 600。标题含模块和版本。列表加号、名称 120 可复制并提示、仅 Composer 的 PHP 版本 120 有绑定时可定位 CLI、可定位的路径、编辑和删除 100。删除有确认弹层，取消不发请求。列表显示 `D/alias/<name>` 未拼 .bat，磁盘脚本有 .bat。编辑 trim 名称，原 UI 判空且仅同 bin 不同 id 重名报错。仅 Composer 提供可过滤 PHP 下拉，优先系统默认，候选来自已安装 PHP，Windows 拼 `join(i.path, "php.exe")`，显示版本和路径。提交时输入只读、下拉和按钮禁用，成功关窗，失败报错和恢复。`setup.alias` 以 service.bin 为键，仅成功后更新并异步保存。

`Tool.win/alias.ts:10–121` 先准备 D/alias。编辑或删除按旧 id 移除旧脚本及记录，删除文件失败由 removeFixed 吞掉。新增或编辑写同名 .bat，`@echo off` 再切换代码页 65001，双引号路径转发 %*。PHP 用 php.exe 替代 php-cgi.exe。Composer 显式解释器时先执行引用的 php.exe 再传 phar，系统默认时直接引用 phar，没有额外 php 前缀。新记录生成 8 位 id 并前插，旧 id 匹配则替换，无匹配回插。

即使删除也调用 `tools/setSystemEnv("FLYENV_ALIAS", aliasDir)`，单变量成功立即触发环境缓存失效，再 `addPath("%FLYENV_ALIAS%")`，已有相同优先顺序则不写 PATH。随后 cleanAlias 清掉目标 bin 缺失的组，以及各组缺失指定 PHP 的记录和脚本。单变量提交后，即使后续 PATH 或清理失败，业务终态之后仍发环境通知。仅存 renderer 的 cleanAlias 方法声明不能证明另有启动清理。未见安装表扫描时自动清理别名的调用。

`fork/Fn.ts:322–340`、`shared/WindowsPrivilegeOperation.ts:58–70,163–285`。旧链接和别名文件删除先校验并普通删除，失败经 tools/rm，访问拒绝与其他错误区分，已提升时不重复 UAC。别名删除吞错与 PATH 链接删除向外抛错有区别。受保护数据根由主进程提供的 BaseDir、AppDir 的父路径派生。显式机器写入用当前提升状态或所选 UAC / Helper，后者的准备与签名 RPC 不适用于独立 UAC。缓存、通知由业务调用管理。不可增加常驻管理员要求、通用受保护目录或任意命令执行接口。机器 PATH 原始片段可包含相对路径、变量和空段，文件写入另受路径防护。

## WCS-09 Rust 起点反查与处置

下列为指定 HEAD 的存量。任务起点已有修改包括 `crates/modules/php/src/discovery.rs`、PHP 扩展与测试、`src/modules/PHP/Module.tsx`、`src/modules/Nodejs/Versions/Index.tsx`、`src/components/ServiceManager/RowButton.tsx`、`src/components/VersionManager/Combined.tsx` 等，依据 `/tmp/flyhelper.start` 仅确认文件范围，不能把文件现状归为本包修改。

| 覆盖 | 起点来源 | 需保留或补齐 |
| --- | --- | --- |
| 01、03 | `crates/platform/src/paths.rs:44–126`、`discovery.rs:21–32,69–126,142–220,318–454` | Windows 应用资料默认 LOCALAPPDATA/FlyEnv-Native-PoC，FLYENV_POC_HOME 需绝对路径。ServerPaths::for_profile 在非 macOS 返回 None。发现层另查 FLYENV_DATA_ROOT 与便携两个根，先 app 深 2，再进程 PATH 直接候选，再自定义深 1。与原版单根选择、where 和顺序不同。候选已做真实文件、剩余深度去重和批量缓存。保留显式隔离配置及嵌入上下文保护，不能让验证目录隐式取得真实用户配置或写权限。 |
| 02、04 | `src/app/Composition.ts:149–157`、`src/modules/{PHP,Composer,Nodejs,Gradle,Erlang,Java}/Module.tsx`、`src/components/LanguageProjects/Module.tsx:65–109`、`crates/application/src/composition.rs:532–552,676–689,1208–1218,1279–1316` | 已有共享安装表和模块结构。PHP/FPM 元数据限 macOS、Linux，后端注册在 unix 分支。Composer 通过 PHP 注入仅 macOS。Gradle 和 Erlang 的 UI 与注册仅 macOS。Java、Node 注册存在，但 Node 额外版本页仅 macOS。要从正式模块提供商接入，不能只注册孤立操作或把模块专属判断搬到公共外框。 |
| 04a、04b、07 | `crates/modules/php/src/discovery.rs:39–75,136–213`、`document.rs:177–195`，`crates/modules/composer/src/discovery.rs:15–72,129` | PHP 以 php-fpm 探测，独立指纹标识 phpBin。原有 CA 复制保留用户替换并校验私有文件，位置为自身 owner/CA，不覆盖 Windows 切换后的 ini 流程。Composer 已分块读文件、可取消、支持 PHP 解释器，匹配数字每段 1 至 5 位。Windows 必须按 phar 文件身份查，不能自动追加 .exe。 |
| 04c、04d | `crates/modules/gradle/src/lib.rs:117–165`、`crates/modules/interpreters/src/{lib.rs:2,58–72,465,discovery.rs:23,37,168,231}` | Gradle 已排除补全与未归属包，Unix 候选为 gradle，Windows 需要 .bat。Erlang 位于 interpreters，现有 erl -version 仅针对 Unix。二者不得照搬 SDKMAN、MacPorts 或 Unix 参数。 |
| 04e、04f、06 | `crates/modules/java/src/lib.rs:92–164`、`crates/platform/src/java.rs:8–68`、`crates/modules/node/src/lib.rs:189–246`、`src/modules/Nodejs/Versions/State.ts:115–151` | 共享搜索自动附加 EXE_SUFFIX，已有 java.exe 和 node.exe 基础。Java 要求父目录 bin，识别固定供应商输出，保留下划线后版本，探针还限定 JAVA_HOME、移除注入参数。保留程序安全措施，单列列表版本显示差异。Node 已有切换防重和安装后自动路径逻辑，使用 /node 及 Unix legacyBinding 方式，缺第二条 Windows 入口。 |
| 05、08 | `src/components/ServiceManager/{Index.tsx:74–79,227–285,393–480,Commands.ts:26–86,AliasDialogs.tsx,AliasInterpreter.tsx}`、`crates/application/src/{lib.rs:4–5,installed.rs:99–113,163–208,command_env.rs:52–207}` | 既有 commandEnvironment、setCommandPath、changeAlias、repairProfiles 依赖 macOS 编译分支。保留 Ready 列表、revision、精确 bin、规范根归属、真实文件和 CLI 指纹、事务中复核代次、解释器双行选择及 CLI 不得冒充服务二进制。Windows 机器写入不能套用用户 shell 的 .bashrc / .zshrc 确认。 |
| 05、08 | `crates/core/src/command_env/{mod.rs:172–180,237–259,300–342,aliases.rs:32–78,117–180,slots.rs:118–206}` | 保留隔离、写入串行、修订冲突、同名保护、别名目标和脚本归属及已绑定版本卸载保护。旧脚本只可解析展示，不能读取任意脚本取得写权限。原版别名 UI 仅按单 bin 判重、先删旧文件，Rust 全局防覆盖与错误恢复更严格，记录兼容差异。 |

## WCS-10 历史与可复现反例

- `817241a3`、`e771c376` 共享与文件型探针缓存，`ccb3505e` 后台控制台隐藏，`c81ebe1f` Gradle 排除，`eda10004` Windows Node 外部管理器隔离。`Php.win` 的 ini 关联历史可由 `git blame` 第 136–212 行追到 `924d7d10`、`ade8411f`、`9f8dd196`。`661dcea7` 活动路径局部优先，`55e9a1d1` 冲突感知，`f84aed13` 权限与环境通知分层，`6fe1e4df` 改为按目录实际解析、去重，跳过非目录和单项不可读。
- 固定原版 `scripts/windows-helper-path-args-test.ts:4–27` 的 #788 将 PATH 原始片段及 CAS 原串透传，拒绝有父路径穿越的受保护写入。`php-windows-extensions-test.ts:37–39,315–317` 验证扩展目标与自定义 CLI。`version-delete-test.ts:46–73,100–108` 保护外部根及链接目标。后两项不可推导“自定义目录不能绑定命令”。
- `885e2c2b` 前的 `043533fa41973ca81e9bb3863a99314fb637bbe3:scripts/` 保存历史断言。`bin-version-cache-test.ts:304–353,391` 路径大小写、命中与异常回退、Composer 缓存。`rabbitmq-enumeration-timeout-test.ts:40–43` 仅证明共享 where 超时。`node-tray-issues-test.ts:23–52` Windows 禁外部管理器。`java-online-installed-status-test.ts:42–60` 在线文件标记。`windows-path-write-test.ts:111–204` 失效链接、普通目录、物理回退、优先项、Composer 变量和冲突识别。`windows-privilege-optimization-test.ts:24–46` 批量卷查询、同盘缓存、失败可重试。
- Rust 应复用 `crates/application/tests/{command_env.rs:102,190,269,composer_alias.rs:63}`、`crates/core/src/command_env/{aliases/tests.rs:29–212,slots/tests.rs:27–119}`、`crates/modules/gradle/tests/gradle.rs:27`、`crates/modules/interpreters/tests/discovery.rs:109–115`、`crates/modules/node/tests/selected.rs:10`。这些存量断言具有 macOS 或 Unix 限制，不能当作 Windows 实测。
- 后审应在可回滚的 Windows 环境用同数据、语言、主题、尺寸分别从 WCS-02 四类入口复拍。覆盖初始、长路径、加载、无版本错误、三种环境状态、菜单、别名两层与取消、指定 PHP、当前 Node 再次点击、权限取消和刷新警告。以真实调用次数、外部目录未被删改、前后机器 PATH 原串、HOME、链接、脚本、ini 与默认副本、CA 不变项及重新打开状态判定。只测后端构造或只看截图均无法覆盖整条路径。

未验项包括主清单差异处置、Rust 正式 Windows 可达性、运行时 UI 同态、UAC / Helper 与实际磁盘和注册表结果。该范围没有授权扩建六个模块的完整项目、服务、联网安装、扩展或包管理业务，相关页面仅在确实触发上述动作时纳入联动检查。
