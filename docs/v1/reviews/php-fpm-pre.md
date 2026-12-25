# PHP-FPM、Host 与 HTTPS 独立前审

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。准入第一段为 Unix 已安装 PHP-FPM 的发现、两条明确绑定的服务以及对应私有配置和日志。macOS arm64 已用两个真实版本跑通请求，以下是原版与测试条件。Linux 为源码覆盖，Windows 使用独立执行链。

| 原版入口 | 实际业务及首段验收要求 |
| --- | --- |
| PHP/Module.ts、Index.vue、aside.vue、VersionActions.vue | 语言模块允许多个安装同时运行。五个主入口分别为项目、服务、版本、Composer、新建项目。服务行可定位安装目录并打开 php.ini、禁用函数、错误日志和扩展。侧栏与启动组要针对实际安装身份。打开安装表、扫描全部候选、用户选中一个安装、在两个项目中分别使用版本，是独立操作。 |
| fork/module/Php/index.ts 的 allInstalledVersions | Unix 查 php-fpm、用户目录、普通安装与 MacPorts 的 /opt/local/sbin/php-fpm*，去重后以各可执行文件 -n -v 获取 FPM 版本；MacPorts 按后缀关联 CLI、php-config 和 phpize。不能用环境 PATH 中某个 php CLI 的版本为另一套 FPM 背书。真实调用原方法，指定两个已装发行目录，返回 8.4.23 与 8.3.32 以及 84、83。目录包含空格，原二进制只读。 |
| getIniPath 与 _startServer | Unix 先利用相应 CLI 的 php_ini_loaded_file，再查 php-config --ini-path；按 FPM bin 字符串 sha256 前 16 位选择私有 php.ini，首次复制可读源或默认模板。FPM 配置、run、log 按 major.minor 的数字组合分别创建，已有用户配置保留。启动参数是 -p var -y conf/php-fpm.conf -g var/run/php-fpm.pid -F -c 私有ini。测试须核对实际子 PID、可响应的 FastCGI 及请求所见 php.ini。仅有 CLI、无效配置、进程提前退出须报告原因。 |
| 生命周期与归属 | Php/lifecycle.ts 按完整安装 bin 排队；Php/ScopedStop.ts 与 9a80af44 的升级停止要求 PID/EXE 及子树证据。8.3 与 8.4 可并行。两套同 minor 安装虽有不同 bin 和 ini，原版 FPM 配置、PID 和 /tmp/phpwebstudy-php-cgi-83.sock 却共享，因此产品要在启动前拒绝已占用的同一端点，或为两个实例分别提供并登记端点。失败不得覆盖已有 PID、配置或 socket。停止 A、迟到的 A 停止确认和全应用关闭要分别验收，外部 FPM 保留。 |
| Nginx、Apache、Caddy、Host 与 HTTPS | Unix Nginx/Host.ts 把有 phpVersion 的站点关联到 enable-php-<数字>.conf，使用对应 Unix socket；通用 enable-php.conf 在显式启动后也会更新。Apache 使用 proxy:unix 加 fcgi，Caddy 使用 enable-php-select。HTTP/TLS 的站点应取同一 PHP 绑定。Host 的别名、站点模板覆盖、rewrite、证书和系统 hosts 各另有所有者。Host/SSL.ts 串行签发并通过 helper 处理信任；首段可用临时证书和直接回环地址测 HTTPS。系统 hosts、信任库、真实站点和用户 Web 服务器均未变更。 |
| 版本来源与平台 | 原 Homebrew 同时查核心 PHP 和 shivammathur/php，保留完整 tap；历史 d3728173 修复同名来源。MacPorts 采用 ^php数字*$ 与分类/摘要筛选。静态 Unix 包另含 FPM 与 CLI 两份产物。Windows 扫 php-cgi.exe，用 php-cgi-spawner.exe、每安装的 workerCount 和 90<数字> TCP 端口，php-cgi 与 FPM 参数不同。Windows 静态安装与扩展另见 84a1a1f5、06df2f1e。首段不等同于上述来源管理、安装、扩展、Composer 或多平台迁移。 |

## 可复验的真实链路

[macOS 原版模板实测脚本](../../../tests/parity/verify-original-php-fpm.py)读取固定 Git 对象中的 php-fpm.conf、enable-php.conf 和 nginxSSL.vhost。在临时根中替换公共 /tmp socket 和各路径，用两个已安装的真实 php-fpm 与一个独立 Nginx 进程实测。只为普通 PHP 请求提供必要的 fastcgi 参数。证书只加入本测试 TLS 客户端的信任上下文。原有两项 FPM、系统服务、自定义站点、keychain 均不参与进程管理。本次没有运行原桌面完整 Host 保存流程，也没有用 Nginx 的返回代替 Apache/Caddy 的实测。

```sh
python3 tests/parity/verify-original-php-fpm.py \
  --original-checkout ../FlyEnv \
  --fpm "$HOME/Library/PhpWebStudy/app/static-php-8.3.32/sbin/php-fpm" \
  --fpm "$HOME/Library/PhpWebStudy/app/static-php-8.4.23/sbin/php-fpm" \
  --nginx /opt/homebrew/bin/nginx --openssl /opt/homebrew/bin/openssl
```

实际结果为两份 FPM 配置 -t 和 Nginx -t 通过。四次 HTTP/TLS 响应分别读回 8.3.32、8.4.23、SAPI fpm-fcgi、各自的私有 php.ini 路径和传入的查询参数。停止第一主进程后，第二版本再次通过 HTTP 和 TLS；所有临时进程随后退出。第一次试验发现 nginx -t 创建的空 PID 文件会使基于“文件存在”的等待过早返回，最终脚本等待 PID 内容等于本次真实 Nginx 子 PID 后再发请求。

另在固定原仓库运行 FLYENV_TEST_PHP_FPM 指向 8.3.32 的 node_modules/.bin/tsx scripts/homebrew-upgrade-php-stop-test.ts，三项 PASS，包括真实进程标题/EXE 归属、另一前缀同 minor 的 FPM 仍运行、迟到旧根不触及它。产品接入后应重新从正式模块路由和窗口完成以上矩阵，并对同版本两条目录、无 FPM 的 CLI、冲突端点、无效配置、配置保存后重启、项目无绑定与外部进程补负例。Linux 和 Windows 分别需要原生运行证据。

## PHP 单目标的共享 FPM 行为补记

2026-12-25 由 `/root/php_pre` 从固定原版独立复核 `php.fpm-owner`，并对照本轮起点 `e022165d4d9f7b7a7f7141b7c4220cb66206e7ff`。补记晚于既有共用服务的实现。起点无 PHP 行为相关的工作区改动。以上历史夹具和窗口证据各按其运行时的入口和覆盖范围引用。本节是源码核对及断言计划，实机通过以本轮或仍适用的已登记证据为准。

- `Php/index.ts:667–714` 从用户和系统目录发现 FPM，去重后按实际文件执行 `-n -v`，保留坏行诊断及 MacPorts 同后缀 CLI 配对。`versionBinVersion` 复用成功探测缓存。验收应有两套可运行安装、坏行、同版本不同路径及暖扫命中和失败或替换后重探的对照。用只有 CLI 的目录验证 FPM 表没有错误地列出可启动的池。
- `getIniPath` 按 FPM 程序路径确定私有 ini，首用复制对应 CLI 找到的配置或模板。`_startServer` 使用指定 FPM、该 ini、按版本系列准备的 pool 和 PID 路径前台运行，原版 socket 按系列生成。`_stopServer` 依靠实例身份确认进程树退出。PHP 行读取表和文件，PHP-FPM 行控制所点进程，PHP 项目侧栏控制独立的 CLI 项目。用两条真实程序检查 FastCGI 返回的版本、配置路径和生效值，观察定向保存/重启、停止一条和应用退出，核对其他实例与用户文件。
- Rust 起点沿用 `OwnedProcess`、程序指纹、私有配置修订和 0700 socket 目录。保存产生的重启受实例代次约束。实测仍需区分文件写入、进程归属、服务就绪和下游请求成功，覆盖无效配置、失效修订、迟到停止、恶意或陈旧 PID/socket 及同系列冲突。原版启动成功后还刷新 Nginx 的通用 `common/conf/enable-php.conf`。Rust 受管站点解析当前安装的私有 socket，手写站点对旧公共模板或 socket 的依赖仍是可观察差异，保持保护并单列依据与验证。

PARITY {"target":"module.php","behavior":"php.fpm-owner","platform":"macos","reviewer":"/root/php_pre","categories":["CACHE","CONFIG","DATA","DEPENDENCY","FAILURE","FILESYSTEM","LIFECYCLE","NETWORK","PERFORMANCE","PERMISSION","PLATFORM","PROCESS","UI","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/fork/module/Php/index.ts","expected":"共享安装表按真实 FPM 文件探测并保留版本及 CLI 配对，所点安装使用对应私有 ini 和版本 pool 前台运行，按实例身份停止，原版成功启动后刷新 Nginx 通用 PHP 配置","scope":"macOS PHP 服务行及所点配置日志，PHP-FPM 共用发现和进程归属，直接 FastCGI 站点绑定与 Nginx 通用模板副作用，及 PHP 项目进程隔离","forward":"php.fpm-owner.forward","reverse":"php.fpm-owner.reverse","start":"e022165d4d9f7b7a7f7141b7c4220cb66206e7ff","dirty":{}}

### 通用 include 发布方案

`/root/php_nginx_pre` 对照固定原版与增量起点 `642c69919ef5e3b4036f4aef0141deb8dc8ed653`。原版在 FPM 就绪后等待模板写入，再返回启动结果。写入失败会上报，已启动的进程继续存在。原版 Nginx 正式站点改用专用文件，通用文件供手写配置使用。启动操作不重载 Nginx，停止不移除文件。

PHP 保有实例锁并在就绪后通过应用组合调用 Nginx 配置所有者。Nginx 只发布其受管目录内的通用文件，使用该安装的私有 socket。缺失时无覆盖地创建；原版或新模板的完整生成内容方可替换。已有编辑保留，路径归属冲突使发布返回错误，已就绪的 PHP 继续由原实例管理。不改动已有站点、版本专用配置、系统文件和 Nginx 进程。验证两版 HTTP、重启重选、老模板替换、拒绝外链和普通自定义文件保留，以及启动和发布失败各自的效果。
