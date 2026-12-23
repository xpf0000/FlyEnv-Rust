# module.nginx 独立增量后审 · macOS arm64

post-nginx-independent。初审仅核[前审](module.nginx-pre.md) NG08、NG09，结论开放。原版 c39c72df，Rust def1b833 至 d1c5e592，起点见前审。比对两仓状态、源码、测试、zip 资源、实测日志和六张截图。未重跑原版或全套测试。

## d1c5e592 的问题与后续复核

1. **恢复后站点可能停止服务。** d1c5e592 的 sites.rs 接受引号包裹的文件名，prepare.rs 的 inspect 对任意引号、反斜杠或行内块返回 None。已有有效的 `include "flyenv-sites.conf";`，或规范引用旁有 `server { return 200 "ok"; }` 时，restore_template 返回无引用的出厂稿。保存后因 include 文件仍存在，can_upgrade 为假，重启可成功却不再提供站点。后加的 quoted-red 日志证实组合输入首个断言失败。需复测单双引号、独立行内块、注释、字符串伪指令、嵌套块、手删引用及外链，恢复后再验实际站点响应。
2. **默认副本可能过期。** 原版 Nginx/Config.vue 传入副本路径，Conf/setup.ts 在点击时读取。Rust src/modules/Nginx/Files.tsx 传入 configTools，components/Conf/index.tsx 挂载时取值，缺 reloadDefault 时点击直接用缓存。保持页面打开，改副本或保存删除站点引用后再恢复可使用旧稿。需验证点击重读、删除或替换为链接、迟到结果与新编辑隔离。
3. **自动修复会改变无关换行。** Rust prepare.rs 按 http 行选择插入换行，core/src/files.rs 的 save_checked_config 会将混合 LF/CRLF 文件统一换行。单测仅验证纯 CRLF 的内存结果。应以混合输入通过正式启动读回原始字节，除插入内容外保持一致，无法保证则保留原文件。启动修复产生新 revision 时也需验证已开编辑器再次保存的冲突处理。
4. **启动准备尚缺两项。** 原版 src/fork/module/Nginx/index.ts 在 Unix 准备前生成缺失的 PHP 配置，随后创建 run、修复主配置、准备 common 和 vhost 日志，再启动。Rust 新增路径只处理部分临时路径。不可把现有站点 FastCGI 或日志读取成功当作这两项的实测。

## 按前审行为反查

下表名称均以 nginx.goal. 为前缀。日志名对应本轮隔离目录 tmp.OG7io6VOxB。临时结果须另存长期证据后才能用于关闭。

| 行为 | 已核实的正向效果 | 反例、差异和待验项 |
| --- | --- | --- |
| template | 原包 static/zip/macOS/nginx-common.zip 与 macos/nginx.conf 都为单 worker、1024 连接、hash 512/128、200m、sendfile on、keepalive 120。factory 中新根启动，lsof 对 master 查 TCP 监听空，停止后配置不变。 | 原包 user root owner 被省略，五项临时路径提前写入，访问日志改相对路径，站点延迟挂载。普通用户无提权。不能据此确认初始文件完全一致。 |
| mime | 模板 include mime.types 及 application/octet-stream 兜底一致，unit2 查落盘长度 5231。 | 需真实已知和未知扩展名响应头、已有自定 mime 文件重试不覆盖。 |
| assets | 逐字节比对 9 份资源及 5 份同内容 .default，共 14 项一致。files.rs 用 persist_noclobber，先辅助文件，最后主配置。 | 未逐一读回 14 项，未实测中断重试、私有校验失败。原版 SetupNginxConfig 异步解包并捕获异常，Rust 初始化错误沿 with_discovery 返回，须核实非必要文件失败影响范围。 |
| default-file | unit2 证实新根主副文本一致，重开保留手改，缺副本返回 None，链接报错。 | 原版 main/utils/NginxConf.ts 按主配置缺失触发。Rust 保留 initialized 标记保护，初始化后删除主文件不重建，已有主文件也不补副本。旧根缺副本不再提供起点的内嵌稿。 |
| restore | ui、ui2 的常用项保存及恢复步骤通过，137 恢复到 120。site2 在 configDefault 两次请求间检查主配置不变。 | 两次请求未实测窗口取消。问题 1、2 未决，缺副本禁用仍需实窗。 |
| sites | site2 通过 hosts 与 nginx 桥生成站点，恢复草稿含一次引用，保存并重启后 HTTPS 仍返回 certificate fixture，副本字节不变。 | 原版通配引用与 Rust 受管文件机制不同。Rust 仅两种精确模板可首次自动挂载，已有 include 文件时不可自动补回。上述实测仅覆盖简单布局。 |
| temp | service.rs 在选定 bin 后、validate 和停止前进入 prepare_temp_paths。factory 证实单独 check 不变，启动只补一次 proxy_temp_path。unit2 覆盖局部自定义、嵌套、重复块、歧义及函数二次执行。 | run 在模块打开时创建，启动前删除未复验。未按原版替换 user。复杂语法跳过。写锁和 revision 复查可见，仍缺并发编辑、修复失败后状态、再次实机启动及问题 3。 |
| php | 原版按缺类型或 php 的非空版本去重，已有文件不覆盖。 | 未找到对应启动生成路径。需混合站点、重复版本、已有自定义片段及写失败测试。 |
| log-prepare | 原版 96a8f0bf 与 ServiceStart.ts 只处理普通文件，跳过 .previous-，vhost 限 .log 且排除 Caddy、FrankenPHP。 | Rust validate 仅沿用 PID、access、error 文件检查。需验证可写父目录内不可写 root 文件备份及重建，非 root 不可写失败、排除项和链接不变，不提权。 |

## 实测边界

- unit2 为 4 个模块单测及 1 个 discovery 测试通过。factory、site2 各 1 个定向测试通过。workflow 的 config_restart 通过，workflow 集合 7 过 1 败，缺 FLYENV_TEST_NGINX，pty 单独重测通过。retry 是独立 TerminalProviders 测试。
- ui 在 log-tools、ui2 在 brew-version 未找到可操作控件。ui3 用 focus.py 跳过前段，后段验证显式监听样本的 HTTP、访问日志、持久化和重开。不能记为连续全程通过。
- shots 的 v1-common-fields 可见 120、200m、128、512。poc-config 展示显式自定义监听和 60，poc-access-log 有测试请求，poc-homebrew 有退出码 0。poc-settings-zh 有 Homebrew 退出码 0 提示，poc-relaunch-zh 下方出现“操作失败”。需查明失败来源。没有原版同状态对照和恢复取消截图。其他平台未验。

## 起点 diff 之后的工作区复核

- 问题 1 的既有反例已修复。核对 prepare.rs 逐字符处理引号、转义、注释和块深度。quoted-red 失败后 unit3 五项通过，含三种文件名写法及嵌套、字符串和注释反例。host_sites.rs 将主配置改成单引号引用并加行内带引号的返回值，site3 证实保存、重启和站点 HTTPS 成功。合法未加引号的 `root /var/www/${host};` 仍可能把变量看作块，手删及外链还需专测。
- 问题 2 的 default-red 日志来自 tests/ui/verify-nginx-default.py。打开配置后修改副本，点击恢复等候 173 在 5 秒内失败。
- 问题 2 在工作区改为 Files.tsx 传入 reloadDefault。default-green 五段实窗步骤通过，挂载后读取 173、重新加载放弃草稿回到 120、再次恢复保存 173、移除副本重开后禁用恢复。该脚本的主配置比较覆盖丢弃草稿及保存，挂载中替换链接和迟到结果仍未验。
- 问题 3 在工作区改为混合换行直接跳过，新增内存断言。未见正式启动保留混合换行原始字节的实测，不签结。

## b8059a6b、8884734d 与缓存增量复核

原版仍为 c39c72df。下列复核补充上述历史记录。在本节使用同一临时目录的新增日志，未运行原版。没有给未验场景补签。

### NG08、NG09 修复

- b8059a6b 的 inspect 增加了未加引号的变量识别，unit4 中含 `root /var/www/${host};` 的引用测试及混合换行跳过测试均通过。默认副本和带引号引用的正式路径复核见 default-green、site3。mime 中两个实机测试通过，显式回环监听返回 style.css 的 text/css 和 unknown.flyenv 的 application/octet-stream，均核对正文。未证明所有辅助文件异常重试或 NG09 缺口关闭。
- ui4 四段连续通过，覆盖单字段落盘、恢复、显式样本 HTTP 及日志、重开中文暗色和备注，已复看 finalshots。trace2 三次 mcp.fail 从 configuration、status、tools 进入 report，与 src/modules/MCP/State.ts 相符。重开时“操作失败”在修改备注前已出现，只能定位到 MCP 报错路径，底层失败原因未证实。tsc-code 为 0，nsh2 仍报 Neo4j/Module.tsx:76 对 ProcessStatus.generation 的 TS2339。两者不能合并为类型检查通过。

### NG03 版本切换

- **switch**。原版 Module.onItemStart 先等所有停止成功、检查 isActive、更新当前并异步保存。8884734d 在 ServiceProvider 仅开放 Nginx 行切换，Store.startInstallation 绑定旧 bin 停止，检查停止结果后选版，再请求启动，偏好写入不阻断启动。switch-red 在第二行可用断言失败，switch-green 在 App.tsx 两个相同版本不同路径的副本上检查 PID 文件、ps 的可执行路径、旧 PID 消失、偏好、停止清理与重开选择。该测试未验证旧停失败、新启失败及偏好写失败。
- **flight**。8884734d 比较 service() 与 previous 对象身份存在竞态。Bootstrap 每 1500 ms 轮询，serviceBusy 也会被观察，InstalledController.refreshStatus 可写回新对象。Nginx stop_if_current 发 quit 后最多等待 8 秒，期间正常 stopping 更新会使成功停止后的判断报 busy，目标未启动。用持续两秒以上的请求拖延退出，等轮询后释放，再核对新 PID 与偏好。模块失效、真实新实例和同一实例状态更新应分别判断。
- **group、group-selection、mcp**。命名启动组 serviceTargets 允许切换，切换走 control，冷启走 startVersion，两者进入相同选择逻辑。普通全局 groupControl 已运行直接返回，不能由行切换结果推断启动组已验。MCP 不走新 TSX 行切换逻辑。上述路径的并发、失败及系统结果未验证。

### NG04 静态归档缓存

- **cache-hit**。原版 Nginx/index.ts 使用 static-nginx-V.tar.xz，Base/index.ts 先显示 100 再尝试本地解包。macOS 工作区只为对应 tar.xz 启用 nginx/cache，仍从原目录获取下载描述。命中先校验私有文件并复制进本次 staging。cache-green 的命中零字节但 percent 为 null，StaticTable 会显示不确定进度。后续 InstallContext.extract_cached 在解包前设置 Installing 和 100%，失败重置。cache-unit 通过，注入 fetch 计数命中 0、归档错误 1、权限错误 0，同时断言解包与重试进度。注入计数不能证明实际离线环境或目录请求次数。
- **cache-retry**。cache-red 卸载后读取归档报 NotFound。cache-green 真实安装、卸载、重用、截短一半后重下恢复相同字节、缓存路径链接拒绝且外部文件不变。Rust 只在 archive、archivePath 或另读损坏流时清理，目录项需与源文件同设备和 inode，失败只再调用一次 fetch。新下载先用硬链接保留完整缓存，再尝试解包。链接失败只记警告，可能安装成功但下次仍需下载。原版既有解包异常普遍重试，Rust 保留本地失败保护。合法包错误布局、父目录链接、缓存替换、实际流中断和重下再次失败仍需反例。
- **cache-retain**。卸载后仍读到缓存，复用后再次卸载比对完整字节。static2 验证两个版本可执行文件和收据、重开和独立卸载，执行早于缓存代码，不能证明不同版本缓存隔离。cache-core 仅运行 managed_zip 的 invalid_cache_is_replaced_after_install_check_fails，cache-clippy 记录检查至 flyenv-nginx 完成，均不代替增量实机验证。

### 增量复验记录

- 缓存提交 8f515938。cache-final 的实机 workflow 在已下载 2742 字节时取消，再安装、服务、卸载和复用。命中终态为 installed、bytes 0、percent 100.0，截断和外链分支同一用例通过。缓存进度问题已有修复与复测。
- 切换新增持有上游连接 3 秒的测试。switch-delay-red 首次失败发生在 339 ms，查询尚未出现的 service-stop-B 控件即抛错，早于预期释放时刻，不能证明轮询竞态。需先等待控件出现并检查实际旧进程退出及目标 PID。

## 延迟切换与启动准备复核

### NG03 flight · 6e82ec6a

更新过等待条件的 delay-observed 在 10.3 秒后仍未见目标停止按钮，排除首次测试过早查询。6e82ec6a 改为核对模块代次、原服务或停止操作代次及 PID，允许同一进程的停止中快照。delay-green 用代理上游持有连接 4 秒跨过 1500 ms 状态轮询，切换步骤 3.8 秒通过。脚本检查新旧 PID、命令路径、偏好、停机清理和重开选择。轮询误判在这条路径已修复，不能延伸为所有并发与启动组场景通过。

### NG09 · 6e82ec6a 后的工作区

- **调用顺序**。service.rs 在选定可执行文件后进入 SiteAction::Start，复用 composition.rs 的同一次读取与 hosts::render_nginx 结果。在临时路径处理、受管 include 和 -t 之前准备 PHP 片段。独立 Check 和 Apply 不创建 PHP 片段，Apply 引起的实际重启仍进入 Start。准备错误进入 validate 既有失败分支，保留已完成的文件，不提前停止运行实例。
- **php**。store.rs 的 Document.list 过滤其他字符串类型，正整数版本进入 NginxSiteText，跳过待复核站点。先收集版本再解析私有 socket，按遇到顺序去重、原子创建缺失文件。cmp 对照原版 static/tmpl/macOS/enable-php.conf 字节一致。模板中的旧 /tmp 路径仍不指向 Rust 私有 PHP 实例。未更改托管站点 socket，未为手工引用新建公共 socket。站点清单读取错误仍按既有保护上抛，原版单独取 PHP 列表时吞掉读取异常。
- **范围变更**。据主审转达，用户取消 root 日志备份，要求启动失败提示原因。以上历史记录中的备份要求不再作为待办。本次增量仅复核 PHP 和延迟切换，不对后续错误提示实现作结论。
- **实测**。hosts9 的 3 项 rewrite 回归通过。site9 的 native_sites_stage_static_tls_and_active_php_by_id_and_keep_other_sites_on_conflict 通过，包含受管 PHP-FPM 启动和请求 /info.php?q=actual。prep9 的 startup_prepares_only_legacy_php_sites_and_preserves_local_logs 通过，覆盖只检查不补写、重复 83、已有 82、其他类型、待复核、零、文本版本和失效链接，重试保留手改 83、host.json 和混合换行主配置。prep9 对应用户调整前的工作区，仅引用 PHP 和主配置断言。删去日志准备后的最终路径需按新版本另验。

## nginx.goal.log-prepare · macOS arm64 独立结论

post-nginx-independent 核对 0ae767d1cdd27b4bdd3a8fdcfddab2b9a184b6e2、[用户决定](../approvals/module.nginx-log.json)、最新前审和[启动权限证据](../evidence/macos/module.nginx/log-start.md)。仅本项按 USER_APPROVED / REMOVE 通过。用户要求取消原版 root 日志备份，保留启动失败原因提示。此决定取代前文备份待验项。核对原版 ServiceStart.ts 和 Nginx/index.ts 后反查 Rust 的 control、prepare_sites、validate、spawn，实际代码未引入日志目录预扫、属主分支、改权或提权。日志关键路径仍受 checked_private_file 保护。

- nginx.goal.log-prepare.forward 通过。ui-permission2 三段正式窗口步骤通过。实窗脚本在同一条文本中断言 access.log 和 Permission denied。[截图](../evidence/macos/module.nginx/permission.png)显示权限拒绝、服务 Error 与启动按钮，浮层限四行，长路径尾部被截断。恢复写权限后可启动、停止并清理 PID。permission10 验证运行中重启返回 permission，原 master 仍 running 且 PID 相同。重启校验失败发生在停止之前。livepid2 证实活 PID 被拒绝接管，外链指向受管目录之外返回 outsideRoot。
- nginx.goal.log-prepare.reverse 通过。ui-permission2 对照 0400 日志 inode 与正文，无 .previous-，允许 nginx -t 留下空 PID 文件。permission10 证明未引用的只读文件没有阻断重试，原文和只写文件内容不变。livepid2 复查外部文件、链接和 PID 均未改动。未使用 root 样本，移除备份逻辑由源码及普通账户反例交叉核实。Windows、Linux 及其他行为未在此签结。

补核 Module.tsx 的 monitor 增量。仅停止超时后的 stopping 状态延续原有只读 status 轮询，未改变权限失败的启动检查、重启校验、文件处理或错误通知。上述权限实测仍适用。

PARITY module.nginx nginx.goal.log-prepare post-nginx-independent APPROVED 2f4bc318fdaeafb8cfbdfeee388cd67fe57fa97cb2ef8ed36924be26a1c08e3a

## 切换失败和双版本缓存补核

逐项核对[切换和缓存证据](../evidence/macos/module.nginx/switch-cache.md)与提交 27bdd1e18985cf173f92e2fb063da5217828358c。8f515938 至该提交的 Nginx 下载、进度和版本 provider 路径无改动。以下三项在 macOS arm64 通过，未覆盖其他平台。

- nginx.goal.switch。switch-timeout 在等待旧 master 退出超时后，5 秒内未恢复目标行启动按钮。Module.tsx 保持 stopping 时轮询。timeout-green 持有上游连接直到 8 秒停止预算耗尽，显示 Waiting for active Nginx，A 的 PID、路径与选择仍有效。释放连接后 PID 文件清除，偏好仍为 A，手动重试才启动 B。switch-start 在旧进程停止后以未知指令使新启动失败，错误含 flyenv_unknown_directive，偏好为 B，修复配置后可重试。两条路径均复查 B 的实际命令、A 已退出、停机清理和重开选中 B。
- nginx.goal.cache-hit。cache-unit 对实际 cached_release 的 fetch 回调计数并检查解包前进度，cache-final 用本机真实安装检查命中 0 字节和 100%。命中分支成功即返回，发起归档 GET 的代码仅位于 fetch。该结论限归档请求，未把列表查询计作归档。
- nginx.goal.cache-retain。static4 使用 --cache-only，安装 1.28.0 与 1.27.4，核对版本和两个不同的 XZ 内容。取消卸载后再次确认，仅移除 1.28.0 安装目录，1.27.4 可执行文件保留。卸载及重装 1.28.0 后两份归档 inode 和字节均未变，两个可执行文件的 -v 分别对应自身版本。static3 的实时下载取消未出现 Retry，超时时已显示 Uninstall。static4 跳过这段取消，不能据此认定取消竞态解决。

PARITY module.nginx nginx.goal.cache-hit post-nginx-independent APPROVED e60d56f72189b03e5a0e40bccfd73fee1f8f7912d08fe2c1e1580d0f61f063c4

PARITY module.nginx nginx.goal.cache-retain post-nginx-independent APPROVED 8d0cbdc3c57710045185508e4ececaa59cdc0b09d043a1b3d2c342c0df6f2ba8

PARITY module.nginx nginx.goal.switch post-nginx-independent APPROVED 7ee57cf71357fc2e05145c113b540da59cff9513dbc7ceddaf4146ac59e75500

## NG08 与 NG09 定向签结 · e5850d5c

post-nginx-independent 核对[配置证据](../evidence/macos/module.nginx/config.md)及补充测试。以下三个行为按 macOS arm64 的前审范围通过。b8059a6b 后恢复按钮、默认副本读取和 MIME 资源未改，0ae767d1 后 PHP 片段生产路径未改。

- nginx.goal.mime。mime 的 HTTP 测试分别核对 CSS、未知后缀的响应头与正文。factory9 用 pathinfo.conf 外链中断初始化，未发布主配置，重试后既有自定义 mime.types 与手改 fastcgi_params 均保留。mime.types.default 与内嵌原件一致，assets9 将新根实际落盘的 14 份辅助文件逐项与 c39c72df 的压缩包字节比对。
- nginx.goal.restore。default-green 证明挂载后恢复读取最新副本，可放弃草稿，显式保存前主配置未变，缺副本重开时禁用。assets9 在挂载后将默认副本替换成外链，点击后出现含 nginx.conf.default 的错误，仍显示 120，未读入 177。主文件字节和外链均保留。站点引用兼容另按 sites 行为验收。
- nginx.goal.php。以取消日志备份后的 permission10 为准。check 未补写，启动时同版本 83 只补一份，后续权限拒绝未回滚该独立结果。已有 82 和失效链接保留，其他类型、待复核项、零、文本版本未生成，重试保留手改片段和原站点清单。仅确认按版本补兼容文件，未将旧公共 socket 路径视作可用的 Rust 私有 PHP 连接。

### 下载取消仍开放

held 在隔离代理的 GitHub CONNECT 后、TLS 前跨页取消，出现 Retry，连接关闭，其他版本可用，无残件。static6 实际下载 20 秒未见 Retry，屏幕为 Uninstall。本轮只证实发布前等待可取消。

PARITY module.nginx nginx.goal.mime post-nginx-independent APPROVED ced416e8409a81fdb6a4cf5e3c4eb6327f80b48465a6ef2252ddb18ae40cbd29

PARITY module.nginx nginx.goal.php post-nginx-independent APPROVED 8995da1a7118c5c82ff004ae4ffbbc1241b695e52a4c8bda5cfb20de31aae68d

PARITY module.nginx nginx.goal.restore post-nginx-independent APPROVED 15a6845301bc3a047757e8e9c9fdcb3a0521a89bc0a2a67e7526c1eb74076c81

## nginx.goal.common · macOS arm64

[常用字段证据](../evidence/macos/module.nginx/common.md)与 8fa449d5 一致。原版 Nginx/Config.vue 延时 500 ms，Conf/setup.ts 保存取现值。按 def1b833 [既有要求](../modules/conf-common.md)，CommonFields 的 toggle、change 同步更新草稿，立即切源码或保存保留有效输入，无效输入禁保存。本轮四个实现文件未改。仅常用字段按 PROJECT_REQUIRED / MODIFY 通过。

- nginx.goal.common.forward。common10 三段实窗通过。逐项检查九个选择框存在及对应控件是否可操作，核对 120、200m、128、512。gzip 选择 on 后禁用再启用，输入 144 后立即切源码，两项均可见。保存后全文与仅修改这两项的预期一致。
- nginx.goal.common.reverse。清空 keepalive_timeout 时禁止保存，切源码后及保存前主文件仍为原文。独立重跑 node tests/architecture/nginx-common.mjs 通过，覆盖嵌套、注释、重复、引号、复杂词法、空值、无唯一 http 和额外指令拒绝。未据此签结整体视觉或保存重启。

### 未签结的补测

- config9 记录离开编辑器后原 PID 18534 变为 18754，文件校验通过。原版 ModuleInstalledItem.restart 在 stop 非 true 时直接返回，常规错误字符串或 false 属于已完成的 Promise，不进入 Conf/setup.ts 的 catch。不能据该 catch 给 Nginx 普通失败开启 retryRestart。
- static7 三段窗口测试通过，1.28.0、1.27.4 缓存 inode 和字节保持。日志结尾与 --cache-only 路径相同，不能仅凭该输出判定本次经过取消。保留 static3、static6 的失败及 held 的隔离结果。

PARITY module.nginx nginx.goal.common post-nginx-independent APPROVED 87d9a807495a8f4112ee39d3bd19130e8cbfd05a7a2eb1dddb6b22ca9904ffd2

## 控制、保存和日志 · fb80b9ba

post-nginx-independent 按[生命周期证据](../evidence/macos/module.nginx/lifecycle.md)、原版入口与真实运行记录核对下列四项。结论限 macOS arm64 及列出的断言。

- nginx.goal.mcp。原版 MCPTools.startServiceImpl 按 bin 停旧，失败保留登记。Rust lifecycle.rs 在服务序列内先停，确认新目标运行才记偏好。mcp10 经真实 HTTP 工具请求验证两个版本文件路径、错误配置不改偏好、重复启动 PID 24035 不变、切到 24046、停止非当前版本不影响当前、重启 24056。挂起代理连接导致停止超时，旧 PID 仍登记为 stopping，偏好未变，未启动另一版本。释放后可重新启停并清理 PID。未将本项外推到窗口 MCP 初始化。
- nginx.goal.save。核对原版 Conf/setup.ts 的内容变更、成功写入和 800 ms 延迟。config9 通过 mod+s、切页、HTTP 正文、PID 和文件全文证实生效。独立重跑 node --experimental-transform-types tests/architecture/config-restarts.mjs 四项通过，最后成功写入后 799 ms 未重启，800 ms 触发。取消、停机、失效和替换代次均有保护。公共调度保留 busy 一次重试，Nginx 未打开普通错误重试。workflow 中 config_restart 通过，未将同次其他用例的环境失败计为通过。
- nginx.goal.read-log。核对原版 Log/setup.ts 与 LogView 的只读、刷新、定位和释放。复看 log9 三张窗口图，缺失时 No Logs 且禁操作，空文件恢复操作，错误日志可见中文和长行。workflow 的游标测试验证路径、轮转、截断和 UTF-8 分段。log-errors 粘贴未改访问日志，切到错误日志后替换旧路径为失效链接，追加新行并等 1800 ms 未见旧页错误。保持起点的 850 ms 增量轮询、有限缓冲与私有文件保护，不沿用原版读取失败时的提权回退。此次点击定位未直接拍到 Finder，历史包两路径证据见[日志阅读器](../modules/log-reader.md)。
- nginx.goal.clear-log。原版 macOS 写失败报告错误，不提权。保留起点已有的清空确认和文件身份保护。log9 取消后内容仍在，确认后错误日志为零，访问日志原文保留。log-errors 的访问日志为 0400 时报告 Permission denied，权限、inode 和正文不变。测试恢复 0600 后确认清空，仅访问日志归零，错误日志仍为 separate-error。workflow 另验多链接拒绝。

nginx.goal.group-selection 暂不签结。group12 从偏好 A 冷启绑定 B 得 25477，直接启动 A 得 25540，再经命名启动组切到 B 得 25585，核对 ps、偏好和 PID 文件，停止仍选择 B。已运行 B 时该脚本点组按钮执行停止，未覆盖再次请求 start 时跳过同一实例。Model.sequence 有跳过分支，需另验 PID 保持。

PARITY module.nginx nginx.goal.clear-log post-nginx-independent APPROVED 865dad52a935075cbb5e21f461e488bdb0a5f34ee08b2911a0d4b63bcdebd9c6

PARITY module.nginx nginx.goal.mcp post-nginx-independent APPROVED 37c93bbabaca4309938fe44fc4fa8b5d4c0aa9446b739d66f09b3e0614b8a1ea

PARITY module.nginx nginx.goal.read-log post-nginx-independent APPROVED 3ae44fe54b664a8ffd251f3e5c2f5142ed7aca5a8e924c7cbb07873a9ea1d0d7

PARITY module.nginx nginx.goal.save post-nginx-independent APPROVED 9da2397236bbb19147aaeeb0521ecd28328f33c1f8552c78c2c166812063b70e

## MacPorts 增量影响复核

fb80b9ba 后 macOS 注册 PortQuery.installed，仅 port 读取 portPresenceOnly，其余链路未改。

nginx.goal.port 暂不签结。原版 Nginx/index.ts 的可选数字后缀、HTTP(S) 描述及 /opt/local/sbin 下同名文件判断均在查询链有对应实现。port-red 捕获多余的 port installed 调用，port-green 的隔离目录测试保留 nginx 和 nginx12，排除描述不符的 nginx34，验证同名路径及不再调用 installed。标记同时改变已安装勾选、隐藏激活版本状态和剪贴板短命令。CatalogOperations 仍用已解析的管理器路径构造实际操作。未以查询测试代替实窗和安装卸载验证。

## 命名启动组补验 · macOS arm64

post-nginx-independent 对照原版 StartupGroupRuntime 的已安装成员适配和 startup-group-runner-test.ts 的 continueOnFailure 反例，核对[组实测](../evidence/macos/module.nginx/groups.md)。生产代码基于 fb80b9ba，补充调度夹具为本轮工作区 tests/architecture/nginx-groups.mjs。下列两项补足前文标记的跳过分支。

- nginx.goal.group。独立运行 node --experimental-transform-types tests/architecture/nginx-groups.mjs 通过。真实 GroupModel.sequence 和 serviceTargets 配合隔离控制器，允许继续时首项失败、Nginx 启动，整体仍失败。再次启动依次 failed、skipped，未回滚。
- nginx.goal.group-selection。group12 的真实进程及偏好路径见前文。补充夹具连续两次请求 start，控制器仅收到一次对应 bin，模拟 PID 678 保持。前者验同版本异路径的冷启和切换，后者验已运行成员的跳过逻辑。未据模拟 PID 宣称重复启动分支有实机 PID 观测，未延伸到全局开关。

PARITY module.nginx nginx.goal.group post-nginx-independent APPROVED 657969969e4b6caeb1923b024574ee4b0960914b148504642345132bba2a9ce8

PARITY module.nginx nginx.goal.group-selection post-nginx-independent APPROVED 22070617733887aa2b4a304020d16d4004d3e78ffa5de2f7b104bf78d5c952e1

## nginx.goal.port · macOS arm64 查询与判定

post-nginx-independent 复核 89344096 后的 module.rs 增量。生产入口仍将 /opt/local/sbin 和通过筛选的包名交给 join(name).exists()，只提取函数供临时目录测试。未变动读取与清空日志、MIME、恢复和保存的实现，旧证据仍适用，已更新这五项摘要。

- 原版 portinfo 与 Rust port.rs 均接受 nginx 后接零个或多个数字并要求描述含 High-performance HTTP(S) server。port-red 先证实曾额外调用 installed。port-green、exact-port 复验两个匹配项与描述反例，未再调用 installed。临时目录还验证同名前缀不匹配、非可执行文件算存在、有效符号链接跟随及目标移除后为假。
- sources13 实窗及[截图](../evidence/macos/module.nginx/catalog-nginx-port.png)显示 nginx 1.28.0、未安装、可安装，当地索引过期警告未阻止查询。核对剪贴板及切页来源保留。pty9 使用私有管理器，标记变化没有更改系统路径。仅审查询及存在判定，系统已安装行未实拍，未操作系统包。

核对 [886cb971 双向证据](../evidence/macos/module.nginx/port.md)，上述查询与文件判断通过。

PARITY module.nginx nginx.goal.port post-nginx-independent APPROVED f6d9b5e4c66e38483d0491b3266a174977e18f73f16c45b4888031c78368da4f

复核 cdfda5eb 后 download.rs 仅为 macOS 测试引入 cache_failures，生产下载、命中和卸载均未变，cache-hit 与 cache-retain 旧证据有效。

## 下载与解包增量复核

post-nginx-independent 核对原版 Base.installSoft、Nginx._installSoftHandle、Rust cached_release 和 install_release。

- nginx.goal.cache-retry。cache-extra2 覆盖五种失败。替换缓存或把父目录改为外链时抓取计数为零，外部文件不变。回环响应声明 1024 字节只返回 partial，生产流写入器报 network，无半包。新包无效与坏缓存重取后仍无效均只抓取一次，完整归档保留，暂存回收。cache-green 实测截断重取。沿用本地权限、取消及身份保护，不把本地失败当作损坏。
- nginx.goal.install。cache-green 实际传输 16384 字节后取消，重试下载 1825696 字节，重扫、启动及 HTTP 成功。结合 held、static7 及完整命令记录核实取消重试和两版程序。原版缓存解包成功后不再核实程序，Rust 保留发布保护。cache-extra2 对合法但缺程序包误期望 io，按 shared/error.rs 映射修正后 cache-extra3 实测 missing，未发布，缓存原文不变。

PARITY module.nginx nginx.goal.cache-retry post-nginx-independent APPROVED 6537ee845889ffdf3b52a7a3b31b4c82ded91d6ec108d3011376c4cba5aecb23

PARITY module.nginx nginx.goal.install post-nginx-independent APPROVED 22050ce84a37570265df24ade508ec2a194263c113af8f7d6c70b34df05ae53e

## 最终验收复核


static.cancel nginx.goal.cache-retry.reverse 跨页取消未发布，坏包重试另验。

config.effective nginx.goal.save.forward 预检失败保留旧进程，站点与 MIME 另验。

logs.rotate nginx.goal.read-log.forward 双日志轮转与清空失败均已核对。

32d035eb 的全局目录、配置、日志及安装边界见[增量后审](module.nginx-final-post.md#旧版数据目录增量)。

4d7cf37f 至 c69c75e1 [提示动画](../evidence/macos/module.nginx/toast-motion.md)。mm2 验清空成败进出透明度及位移，lg、permam 验双日志与启动失败。退出不拦操作，减弱动效仅核代码。

8fd61559 [MacPorts 复核](../evidence/macos/module.nginx/port-notice.md)。过期提醒已隐藏，1.28.0 可安装，混合诊断、空表和失败重试通过。


d5284d11 至 99191fd4 [全局提示](../evidence/macos/module.nginx/global-toast.md)。按 c39c72df 写后报成功。scm2 验顶部无路径及字节，sr5 验离页换 PID，sdf、slog2 通过。任务与普通反馈独立关闭。

ed55bffa [工具栏](../evidence/macos/module.nginx/config-toolbar.md)见 module.nginx-window-post.md。

a18827a0 [提示图标](../evidence/macos/module.nginx/toast-icons.md)。按 c39c72df 居中，三图、itest、ilog 通过。

## FrankenPHP 共享实现增量复核

7315700b 至 a826c4f0 的[独立影响审查](frankenphp-service-post.md)由 `/root/post` 完成。仅更新该表列明的既有行为摘要，保留原审查角色和证据。没有对这些目标重新迁移或扩大验收范围。
