# FrankenPHP 服务、版本和配置前审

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
