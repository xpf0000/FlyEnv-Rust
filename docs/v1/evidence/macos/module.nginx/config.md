# Nginx 配置与兼容 · macOS arm64

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。隔离目录，真实 Nginx，App.tsx 开发宿主。下列命令均退出 0。更早的执行按未变的生产路径沿用，[主记录](../module.nginx.md)保留复测原因。

- b8059a6b6462a721e8ccdb59a62a9e561816dcfb。cargo test --locked -p flyenv-application --test workflow factory -- --ignored --test-threads=1 验回环 HTTP 两个 MIME 和原文。python3 -B tests/ui/verify-nginx-default.py 实窗恢复、重读、保存、缺副本重开。此后仅变动启动准备及控制，未修改 ConfigProvider.default_text、恢复按钮或 MIME 资源。
- 0ae767d1cdd27b4bdd3a8fdcfddab2b9a184b6e2。cargo test --locked -p flyenv-application --test workflow startup_prepares -- --ignored 走正式路由，先 check，首次 start 因受管日志不可写失败，已补的 83 文件保留。手改后重试、停止，核对 host.json 不变。兼容文件限旧站点，未创建公共 socket，不代表历史手工引用可直接使用 Rust 私有 PHP 实例。受管站点 PHP-FPM 8.3.32 实际响应另见主记录。
- e5850d5c8414f3a0d789533b9877e1e8609e24bc。cargo test --locked -p flyenv-nginx --test factory 真实文件系统注入初始化中断，阻断 pathinfo.conf 外链，重试保留手改的 mime.types 和 fastcgi_params，读回其他辅助文件。python3 -B tests/ui/verify-nginx-assets.py 在新根实窗读取原版 git show 中的 zip，对照 14 份文件和主副本。挂载后默认副本换成外链，点击后文本含 nginx.conf.default，编辑器仍为 120，未加载 177。

PARITY module.nginx nginx.goal.mime nginx.goal.mime.forward b8059a6b6462a721e8ccdb59a62a9e561816dcfb 实际响应 style.css 为 text/css，unknown.flyenv 为 application/octet-stream，正文一致。

PARITY module.nginx nginx.goal.mime nginx.goal.mime.reverse e5850d5c8414f3a0d789533b9877e1e8609e24bc 已有自定义 mime.types 在初始化中断后仍逐字保留，默认副本与原版一致。

PARITY module.nginx nginx.goal.restore nginx.goal.restore.forward b8059a6b6462a721e8ccdb59a62a9e561816dcfb 挂载后改副本再恢复，草稿为 173，主文件仍为 120，显式保存后才变为 173。

PARITY module.nginx nginx.goal.restore nginx.goal.restore.reverse e5850d5c8414f3a0d789533b9877e1e8609e24bc 缺副本重开时禁用恢复，挂载后替换为外链则报错，草稿仍为 120 且未写主配置。

PARITY module.nginx nginx.goal.php nginx.goal.php.forward 0ae767d1cdd27b4bdd3a8fdcfddab2b9a184b6e2 重复 83 仅补一个缺失文件，模板含 phpwebstudy-php-cgi-83.sock，重试保留手改。

PARITY module.nginx nginx.goal.php nginx.goal.php.reverse 0ae767d1cdd27b4bdd3a8fdcfddab2b9a184b6e2 单独检查未生成，已有 82 和失效链接未改，零、字符串、其他类型和待复核项未补写。
