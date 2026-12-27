# 站点列表与跨分组复测

环境和测试变量同[对照记录](README.md)。

## 应用文件、复制和批次核对

复测 a1ec1dd5。权限和路径边界沿用[私有映射记录](../../../modules/module.hosts-main.md#私有映射与独立写入)。

- DATA05 站点 11、12、13 分别是 same.test:18081、Same.test:18082、other.test:18083。拒绝向数据根另存且没有输出。首次导出两条大小写冲突均无旁件，第三条写出且内容正确。修改第三方目标再导出，三条旁件都跳过，外部改动未覆盖。两次 JSON 字节相同。换根按 ID 恢复后，分别读到 page-11、page-12、page-13。原登记和三份源文件逐字节不变。
- MAIN20 [英文浅色复制](en-mappings-copied.png)、[中文深色复制](zh-CN-mappings-copied.png)。在正式窗口从“更多”复制，pbpaste 读到两行 IPv4，依次为 second.test、renamed.test alias.test，只有一个可关闭提示。应用根 app.hosts.txt 共六行，先 second.test、再 alias.test、renamed.test，各自 IPv4 后 IPv6，无尾换行。复制不重写文件和登记。本机用临时 AppKit 包装程序仅在末次剪贴板仍为测试输出时恢复原值。
- MAIN21 从空根新增 demo.test，别名 api.demo.invalid 和 sub.localhost，仅前两个有效名称进入预览。改别名为 new.demo.invalid 后旧名称移除。删除末项和退出均保留空预览，网络开关在未绑定时未发起安装。初次应用启动两开关都关且已有有效登记，无需点击菜单。破坏登记不覆盖上次内容，重定向预览不改外部数据。清理系统失败保留原预览，系统启用失败仍有私有文件，预览写失败独立报告系统错误。
- 站点库 59 项含 Vision、应用库 129 项通过（另 11 项按测试条件忽略）。system_hosts_preview 两项含真实 macOS 系统文件只读断言通过。六个库和站点全部 target Clippy、应用层 system_hosts_preview Clippy、架构 runtime 和 self-test 通过。全局迁移检查仍停在 Apache 旧后审摘要，未给其他目标重签。

```sh
cargo test --locked --offline -p flyenv-hosts --lib -- --include-ignored
cargo test --locked --offline -p flyenv-application --test system_hosts_preview -- --include-ignored
cargo test --locked --offline -p flyenv-application --lib
python3 -B tests/ui/verify-site-dns.py --screenshot "$D/dns/split.png"
python3 -B tests/ui/verify-site-main.py --screenshots-dir "$D/map-en" --copy-mappings
python3 -B tests/ui/verify-site-main.py --screenshots-dir "$D/map-zh" --copy-mappings --zh-dark
```

## 项目交接、重试和菜单

- MAIN22 575ff78a。a1ec1dd5 在 Tomcat 分组完成 PHP 项目后，15 秒内未出现 site-root，工具栏停在不可用状态。修复后，[打开同一个 Web 编辑器](project-tomcat-after-create.png)，回填 public 子目录、Laravel 重写。第一次取消，字节不变。再次打开并保存 from-tomcat.test，[原分组仍为 Tomcat](project-tomcat-after-save.png)，工具栏恢复。切换 PHP 能查到同一 ID，重复交接后取消不新增行。核对实际登记端口、目录、重写及私有映射。Composer 回执由离线夹具提供，分组、选择器、表单和 Rust 保存为真实实现。本次未下载模板。
- WEB15 575ff78a。应用目录已有未受管文件。菜单编辑 101 号并将备注改为 Committed。[Nginx 失败](web-failed.png)时保留登记和私有映射，无关文件内容仍是 preserved。修复前点击刷新后 1 个重试按钮变为 0。修复后[刷新](web-reloaded.png)、切换 Tomcat 再切回后仍只显示一条 Nginx 错误和一个重试。移走本次测试冲突文件，点击[重新应用](web-retried.png)，实际 flyenv-sites.conf 包含 shop.test，错误和重试按钮清除。登记及私有映射内容相同，冲突文件的内容保持。测试未启动对外服务器。

```sh
python3 -B tests/ui/verify-site-project-handoff.py --screenshots-dir "$D/handoff"
python3 -B tests/ui/verify-site-operations.py retry --screenshots-dir "$D/retry"
```

- MAIN23 5ede1da4。在英文浅色及中文深色正式窗口，普通站点[英文](native-en-more.png)和[中文](native-zh-more.png)均按原版六项排列。Tomcat [英文](native-en-tomcat-more.png)、[中文](native-zh-tomcat-more.png)顺序相同。按屏幕坐标断言导出、导入、复制、定位、模板、新项目，常态 site-apply 数为 0。行菜单依次为打开、编辑、生成子站点、链接、日志、排序、定时任务、删除。私有安装不可见时四个逐引擎配置项都不存在。双语行菜单见 MAIN02。失败重试独立见 WEB15。启动不读写系统 hosts 的前提是未绑定且没有启用选项。
- MAIN24 同一提交。打开 [英文模板子菜单](native-templates.png)和[中文模板子菜单](native-zh-templates.png)，依次选择 Apache、Nginx、Caddy 的普通和 SSL 版本。每次都有文本、可用的默认值与保存按钮，退出后有对应非空私有文件，站点登记未变。最初把模板当成单站编辑器，预期未编辑时 Save 不可用，与 Configuration 代码模式的原有规则不符，按实际控件语义更正探针。[PHP](en-project-php.png)、[Node.js](en-project-node.png)、[Python](en-project-python.png)、[Go](en-project-golang.png) 顺序和搜索框均存在，关闭重开仍在 Go，取消没有写入项目。
- MAIN25 d09f23ff。用户确认所有登记完全按原版六项，移除旧登记的常态显式应用。在[旧格式](native-legacy-more.png)及[新旧混合](native-mixed-more.png)两次逐一检查六项 ID、纵坐标递增、site-apply 数量为 0。打开菜单不生成配置且登记逐字未改。原样编辑保存 101 后 Nginx 配置包含 shop.test，原 ID 和相邻新行保持不变。中间版本的 hasLegacyWebSites 字段与专属判断已移除。首次定位漏写 site- 前缀，实际界面六项均可见，修正探针后通过。WEB15 同步复测，失败时打开更多仍仅有列表上一处重试，再试失败保留一次提示，排除冲突后成功。72 项站点库测试、工作树和暂存源码类型检查、协议自测 82 类和 634 方法及架构运行和反例通过。

```sh
python3 -B tests/ui/verify-site-main.py --menus --screenshots-dir "$D/menus-en"
python3 -B tests/ui/verify-site-main.py --menus --zh-dark --screenshots-dir "$D/menus-zh"
python3 -B tests/ui/verify-site-operations.py old-format --screenshots-dir "$D/old-menu"
```

## 首站失效与编辑原样保存

- MAIN26 · cf56fc49。新增 PHP 回执夹具在保存中触发实际列表刷新，沿用 JDK 21 及 Tomcat 10.1.63。5ede1da4 [直接添加 Tomcat 时提示旧修订](handoff-stale-before.png)，修正后从同一分组再次新增成功，[两类登记共存](handoff-after-tomcat.png)。检查取消、回填、唯一编辑器、私有映射及普通无并发路径。没有联网安装项目。
- WEB16 · cf56fc49。普通行的菜单调整影响手工换证操作。临时目录在相同路径替换整对证书和密钥。编辑器不改字段保存，读回登记相等，别名 curl 和 OpenSSL s_client 校验 Nginx 49422、Apache 49424 均返回新叶且不返回旧叶。保留 49420、49421、49423 的 HTTP 断言、配置编辑、单行移除和退出后端口回收。

```sh
JAVA_HOME=$(/usr/libexec/java_home) python3 -B tests/ui/verify-site-project-handoff.py --screenshots-dir "$D/concurrent" --distribution "$FLYENV_TEST_TOMCAT"
python3 -B tests/ui/verify-site-project-handoff.py --screenshots-dir "$D/normal"
python3 -B tests/ui/verify-host-sites.py --nginx /opt/homebrew/bin/nginx --httpd /opt/homebrew/bin/httpd --openssl /opt/homebrew/bin/openssl --screenshots-dir "$D/rotate" --original-fixture "$D/rotate/rows.json"
```

## 设置任务的所有者及部分失败

- NET04 · 552e8ed0。SiteNetwork.test.tsx 实窗、可控传输。首次取消未装，重试时安装一次，发布失败再次操作无需重装。两个编辑操作同时请求授权只弹一次，返回一成一拒。补验旧 v50 读取迟于 v51 到达的情况，界面保留 v51。释放 owner 后完成预检，既不改状态也不调用安装或发布。五项通过。跨组重连及在途刷新另见 WEB15、MAIN26。
- NET05 · ed08b414。Rust 宿主使用测试专用进程和独立临时目标。沿用私有端点 11 项，补验两个目标并行。异根票据无效，第一写入已派发且被挂起，第二写入可独立完成。第一目标关闭不会清除第二目标。各计一次同步、一次清理。同目标两线程只能消费一次，取消、过期、更换 inode 或账户绑定均拒绝，退出排空。提交回执丢失不重发已执行操作，清理后仅重试 DNS。这个夹具不接触系统服务。
- NET06 · f49eeb97。Go 的 TestSiteNetworkIndependentFailures 各模拟一侧失败和刷新拒绝。DNS 冲突时 hosts 仍有成功收据，托管块损坏时 DNS 保持运行。刷新警告分别保留且每批只调用一次。TestSiteDNSLiveLoopback 使用真实 UDP 与 TCP，端口占用、原有规则、变动及重绑保护单测均通过。系统服务安装、真实 resolver 和系统文件另验。

```sh
nsh test tests/ui/SiteNetwork.test.tsx --target macos
cargo test --locked --offline -p flyenv-hosts --lib writer::unix::tests
(cd helper-go && export GOPROXY=off && go test ./... && go test -race ./... && go vet ./...)
```

## 安装状态与站点重写

- MAIN27 · 86a25fc6。无引擎入口以 MAIN23 为准。补验[空表](en-empty-menu.png)时导出禁用、导入可用。加载两条后导出可用，同时发现四个真实安装，[行菜单](en-installed-menu.png)完整 12 项按纵坐标依次为打开、编辑、子站、链接、Nginx、Caddy、Apache、FrankenPHP、日志、排序、定时任务、删除。没有改写登记、选版或启动服务。实际配置及链接访问分别见 WEB01、WEB02、WEB15 及 MAIN18。
- WEB17 · 98540818。原版 36 个站点文件排序与 UTF-8 逐字核对，原有 PHP 建站七项独立。把 36 份按站点渲染到一份私有配置，本机 Nginx 语法测试成功。8 项重写断言及 8 项旧表导入通过。旧表匹配正文但无标记，或伪造标记或正文，都不能激活新规则。选择规则会保存原文，运行只采用编译文本。
- WEB18 · 98540818。新增 Livewire、Filament 特殊 location 后，扩展 php_create_rewrite_reaches_front_controller_only_for_its_site。50176 同一目录、同一监听下，两个目录分别尝试 server.php、private.phtml、.env、public.txt。PHP 活动站点实际返回 fpm-fcgi，静态站点查脚本为 404，另外两个敏感路径均为 404，公开静态文件都能读。两个框架的动态路径和查询参数均到达原控制器，清除规则的另一站点仍为 404。

```sh
python3 -B tests/ui/verify-site-main.py --screenshots-dir "$D/installed" --installed /opt/homebrew/bin/nginx /opt/homebrew/bin/caddy /opt/homebrew/bin/httpd "$APPS/frankenphp/1.10.1/frankenphp"
python3 -B tests/parity/verify-original-site-rewrites.py --original ../FlyEnv
cargo test --offline --locked -p flyenv-hosts --lib nginx::rewrite_tests -- --include-ignored --nocapture
cargo test --offline --locked -p flyenv-hosts --lib store::legacy::
cargo test --offline --locked -p flyenv-application --test host_sites -- --ignored php_create_rewrite_reaches_front_controller_only_for_its_site --nocapture
```

## 重写文件、监听与编辑

固定原版 c39c72df。延续 WEB17 的 36 份模板、WEB18 的受保护脚本实际请求。首次核查只证明移除旧外部文件后保存可重开。后审要求保留原文件，并复验脏草稿、清空、大小写和关闭。以下结果覆盖这次变动。既有任意编辑片段仍不得直接执行。

- MAIN28 · 1dc1d5b6。独立目录，ID 101、102 的 shop.test 分别使用 18081 和 18082，另有域名文件。101 缺文件时[未读取另一条的正文](rewrite-editor.png)。[目录分组](rewrite-groups.png)自定义在前，重名以完整路径选择。选[内置 nette](rewrite-nette.png)后创建空交换文件，等两轮显示仍为 nette。监听[文件新增](rewrite-added.png)、原位替换及[删除](rewrite-removed.png)。手工输入不在允许列表的指令后[保存受阻](rewrite-untrusted.png)，关闭提示、取消编辑，登记字节不变。
- MAIN29 · 同一修订。先读取 101.conf 的 Laravel，改为 [Livewire](rewrite-outside.png) 后无需重开。取消不写登记。保留该文件，再选 Filament 后保存，[重开](rewrite-reopen.png)仍为 Filament，原文件和 102 行不变。稍后外部改为 [nette](rewrite-late-update.png)，编辑器同步。清空后先取消，保留旧选择，随后 [保存清空并重开](rewrite-cleared.png)，空值持久化，旧文件并未截断。未请求系统授权，未改系统 hosts，未启动外部服务。交换文件的创建通过写入临时文件触发，未用此测试启动第三方 IDE。
- DATA06 · 旧文件、重定向、硬链接、目录越界、同域多端口、大小写 ID 冲突、旧域名与 ID 重名、改名、删除独立编辑文件等反例。第一次复核时仅大小写不同的 ID 相撞时会更新另一行的文件。禁用候选时也会每次查表。补两个回归断言均先失败后通过，rewrite 筛选 18 项通过。另有 1 项需要真实引擎，见 WEB17 和本次带 Nginx 的 72 项全量库检查。192 个自定义文件连续 60 轮检查，累计扫描和读表各 1 次。过期版本和旧自定义登记每个身份各 60 轮只读表 1 次，恢复登记后读到新内容。SiteEditor 实窗探针先等到至少两次读取，关闭 2.3 秒后计数保持不变。
- MAIN30 · 替换只读预设后，初次核对发现 AppKit 的未选择提示为空，窄窗在滚动过程中截取的重写区也会偏离原版。增加未聚焦提示，记录真实滚动位置。m169 中文深色 800 × 800 与 m170 英文浅色 1440 × 800。抽屉均为 500 pt，端口顶部 55，添加代理 634.5（目标 635），代理输入 696。编辑、保存阻止、保留和丢弃的断言都通过，登记原文不变。[中英文同态对照](README.md#主入口的后续复测)采用该次新版图。沿用 MAIN08 的原版基线，配置、工具栏和权限差异不变。

```sh
python3 -B tests/ui/verify-site-main.py --drawer-width 800 --zh-dark --screenshots-dir "$D/dark"
python3 -B tests/ui/verify-site-main.py --drawer-width 1440 --screenshots-dir "$D/light"
python3 -B tests/ui/verify-site-rewrites.py --screenshots-dir "$D/rewrite"
nsh test tests/ui/SiteEditor.test.tsx --target macos
cargo test --offline --locked -p flyenv-hosts --lib rewrite -- --nocapture
cargo clippy --offline --locked -p flyenv-hosts --all-targets -- -Dwarnings
python3 scripts/check-wire.py --write --self-test
```


1dc1d5b6 补验。使用 `FLYENV_TEST_NGINX=/opt/homebrew/bin/nginx cargo test --offline --locked -p flyenv-hosts --lib -- --include-ignored`，72 项全部通过，含 Vision 解码和 Nginx 语法。独立后审核过空候选、大小写、外部文件和清空重开。本次扩展 siteRewriteFiles、siteRewriteTemplate 和 saveSite 的可选来源戳，未带此字段的旧请求沿用原语义。在 Wire 的 macOS 实际路由调用中创建独立目录再选读。自测匹配 82 个 DTO 或枚举、634 个模块方法，保留有旧数据才发 hasLegacyWebSites 的断言。新旧调用方和两份 TS 视图通过 tsc，架构运行和负例、nsh check、nsh build App.tsx 通过。NSH 原有的字体和 Tokens 平台提示仍在。
