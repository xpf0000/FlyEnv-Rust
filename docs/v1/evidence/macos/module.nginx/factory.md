# Nginx 出厂、启动与站点 · macOS arm64

本轮改动取代早期“初始化即写临时目录”的时机。macOS 在首次启动或重启补齐，单独检查不修订。处理旧配置时保护已有 user 值、其他 include、混合换行与不明确语法。使用工作区已锁定 nix 0.32.0 的有效用户查询，不依赖环境 USER，不引入外部程序。无法取得安全的非 root 用户名时不生成 user。普通用户运行 nginx 会警告忽略 user，保留真实诊断。原版打包的 user root owner 未引入。原版全局通配站点改由既有受管 include 机制加载，不自动接管手改文件。访问日志相对 common 前缀解析。

- cargo test --locked -p flyenv-application --test workflow macos_factory -- --ignored 原断言发现新根已有临时指令。修复后启动前 run 链接指向外部临时目录时返回 outsideRoot，外部无文件。删除链接再启，创建目录和五项，首行等于 id -un 的当前用户，lsof 无 TCP 监听，默认副本未变。二启主文件及修订不变，删一项后仅 check 不改保存版本，再启只补缺。
- cargo test --locked -p flyenv-nginx prepare:: 三项通过，含 CRLF、自定义路径、多块、变量、混合换行、显式 user、手改一行拒绝自动挂载。cargo test --locked -p flyenv-nginx --test factory 和 macos_factory 分别验证 pathinfo.conf 链接导致初始化中断，重试不覆盖已写内容，主文件最后发布，已标记根手删主文件不重建，主副本编辑保持，缺副本不重建。原版缺主文件即重解包且异步吞错。Rust 保留既有私有目录所有权和独立模块构造失败边界，链接冲突会使该模块初始化失败，修复冲突后可重试。
- python3 -B tests/ui/verify-nginx-assets.py 在真实窗口对照原版压缩包的 14 个逐字节文件。主模板逐字节比对只允许移除 root、日志改相对、keepalive 间距和移除全局通配引用。运行 verify-nginx-common.py、verify-nginx-default.py、verify-nginx-permission.py 验证出厂设置、草稿与启动日志拒绝。cargo test --locked -p flyenv-application --test workflow -- --ignored startup_prepares factory_mime --test-threads=1 通过。
- 同一机上 FLYENV_TEST_NGINX 指向本机 nginx，FLYENV_TEST_OPENSSL 和 FLYENV_TEST_FPM 同[站点记录](../module.nginx.md)。cargo test --locked -p flyenv-application --test host_sites generated_site_certificate -- --ignored 先启动后建站，再测试引用带引号、恢复和重启。native_sites_stage 同参数覆盖先有站点、BOM、PHP、TLS、冲突、手删引用。原版使用全局通配，Rust 仍需首次挂载时主配置字节精确匹配，已有受管文件但手删引用不自动改写。
- 后审另发现 49dd081a 生成的旧副本恢复时引用丢失。cargo test --locked -p flyenv-nginx restore_legacy_default 先失败，精确识别旧出厂正文后通过，副本未改，无挂载时不插入。随后单独复测 verify-nginx-default.py。

PARITY module.nginx nginx.goal.template nginx.goal.template.forward cb105b6976c3a0aeb7092d0298f34c362394afd0 初始主副本相同，无预置临时路径。单 worker、1024 连接、512/128、200m、sendfile on 和 keepalive 120 均保留。

PARITY module.nginx nginx.goal.template nginx.goal.template.reverse cb105b6976c3a0aeb7092d0298f34c362394afd0 新根真实 master 运行时 lsof 未发现 TCP 监听，未新增默认端口或 root worker。

PARITY module.nginx nginx.goal.default-file nginx.goal.default-file.forward cb105b6976c3a0aeb7092d0298f34c362394afd0 首次成功初始化主副本字节相同，启动只修订主配置，默认副本保持原文。

PARITY module.nginx nginx.goal.default-file nginx.goal.default-file.reverse cb105b6976c3a0aeb7092d0298f34c362394afd0 重开不覆盖手改，已有主文件不补缺副本，已初始化后手删主文件仍保留缺失状态。

PARITY module.nginx nginx.goal.sites nginx.goal.sites.forward cb105b6976c3a0aeb7092d0298f34c362394afd0 首次启动后创建站点，HTTPS 实际返回 certificate fixture，恢复带引号引用并重启仍成功。

PARITY module.nginx nginx.goal.sites nginx.goal.sites.reverse cb105b6976c3a0aeb7092d0298f34c362394afd0 带 BOM 主文件不自动接管，手删引用不擅自补回，旧出厂副本恢复仅为已挂载站点补引用，手改副本保持不变。

PARITY module.nginx nginx.goal.assets nginx.goal.assets.forward cb105b6976c3a0aeb7092d0298f34c362394afd0 新根 14 个辅助文件逐字节匹配固定原版 zip，含映射和五个同内容副本。

PARITY module.nginx nginx.goal.assets nginx.goal.assets.reverse cb105b6976c3a0aeb7092d0298f34c362394afd0 pathinfo.conf 外链阻止发布主文件。移除链接重试后，手改 fastcgi_params、mime.types 及目录外文件未变。

PARITY module.nginx nginx.goal.temp nginx.goal.temp.forward cb105b6976c3a0aeb7092d0298f34c362394afd0 删 run 后启动重建，补五类路径和当前用户。二次启动修订不变，显式用户及自定义路径未被覆盖。

PARITY module.nginx nginx.goal.temp nginx.goal.temp.reverse cb105b6976c3a0aeb7092d0298f34c362394afd0 run 换成外链时返回 outsideRoot，外部目录仍空。单独 check 保持原修订，混合换行与歧义配置跳过。

## cb105b69 输入文件 SHA-256

- `a51a9faea7a8e546793fdbe41ee92a5b024fe073954b5fc75d795683032b5e13` crates/modules/nginx/src/macos/enable-php.conf
- `b2c3d480a58f61f3a7dc61850b461e892e36f236317765a4f2f6d558c928fa57` crates/modules/nginx/src/macos/fastcgi.conf
- `f37852d0113de30fa6bfc3d9b180ef99383c06739530dd482a8538503afd5a58` crates/modules/nginx/src/macos/fastcgi_params
- `b5f8a6d411db5e5d11d151d50cd1e962444732593adec0e1ef0a8c6eebec63ee` crates/modules/nginx/src/macos/koi-utf
- `de518a9eafe86c8bc705e296d0ef26135835b46bdc0de01d1d50a630fa5d341e` crates/modules/nginx/src/macos/koi-win
- `7f0b9e0c2320db6882b6d0db1cb3d28c41dd4ff0d1c6e17798ff19668f412598` crates/modules/nginx/src/macos/mime.types
- `aa36b331681ea499897f920c0810c758efac132aafe85cd47427eab0e3484640` crates/modules/nginx/src/macos/nginx.conf
- `49e9a46da3a83cbf73ada0ea9b7e449cb01956f74578eb8f4f8ec95d07f40847` crates/modules/nginx/src/macos/pathinfo.conf
- `f27b2027c571ccafcfb0fbb3f54d7aeee11a984e3a0f5a1fdf14629030fc9011` crates/modules/nginx/src/macos/scgi_params
- `015cb581c2eb84b1a1ac9b575521d5881f791f632bfa62f34b26ba97d70c0d4f` crates/modules/nginx/src/macos/uwsgi_params
- `55adf050bad0cb60cbfe18649f8f17cd405fece0cc65eb78dac72c74c9dad944` crates/modules/nginx/src/macos/win-utf
