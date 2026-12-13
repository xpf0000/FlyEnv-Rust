# PHP 两入口版本管理实测

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。对照[原版两入口](original/php-service/measurements.md)和[系统来源](original/php-catalog/measurements.md)。PHS1–5 与 PHB1–6 分开验收。

## 真实发行

用独立 HOME、FLYENV_POC_HOME 与 FLYENV_DATA_ROOT，FLYENV_TEST_PHP_FPM 指向已有的 8.4.23。FLYENV_TEST_FPMS 按 8.3.32、8.4.23 顺序以冒号分隔。FLYENV_TEST_NGINX 和 FLYENV_TEST_OPENSSL 分别指向本机 Nginx 和系统 OpenSSL。

```sh
cargo test --locked --offline -p flyenv-php --lib -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline -p flyenv-application --test php_fpm -- --ignored --nocapture
```

Cargo 离线只约束依赖解析。第一条 11/11 通过，78.16 秒，实际联网。第一次下载遇到 302 被拒，复核 dl.static-php.dev 到 files.static-php.dev 的同路径跳转后限定放行。正式目录返回 6 行，真实下载 8.4.23 两包。解压后执行 CLI 和 FPM，验证相同版本独立路径、重复发布拒绝、仅停被移除的实例、另一实例持续响应、缓存重装无下载、旧身份失效和私有 ini 保留。另验坏包、缺包、版本不符、完成后取消。第二条 1/1 通过，两个真实池经 Nginx 同时返回各自配置的 HTTP 和 TLS 结果。

## 正常窗口和受控系统包

```sh
cargo test --locked --offline -p flyenv-application --test php_packages --test mongodb_packages
python3 -B tests/ui/verify-php-versions.py --catalog "$input/php.json" --archives "$input" --screenshots-dir "$output"
```

input 下的 php.json 是向 https://api.one-env.com/api/version/fetch 发送 JSON {"app":"php","os":"mac","arch":"arm"} 所得的原始响应。归档来自该响应的 8.4.23 URL 及对应 CLI 地址，分别另存 fpm.tar.gz 与 cli.tar.gz。窗口路径使用这组真实响应和归档预热全新私有缓存。下列 SHA-256 仅用于辨认本次输入，未取得发行者签名或摘要。

| 文件 | SHA-256 |
|---|---|
| fpm.tar.gz | 1a417db44f0eb0b40a9f8cd862f24ecfabdea87f85863f30d218c4876bb688ef |
| cli.tar.gz | 4a5dca6df0211f7fb21425cf1c867968b2dfb7c079f98cf37770c5728e0bf709 |

1200×800 AppKit 中从 PHP-FPM 安装，回 PHP 检查两份可执行文件与服务行。取消卸载保留目录，输入 Force Delete 后移除，缓存保留。Homebrew 和 MacPorts 使用临时 PATH 下的可执行夹具，实跑查询和受控 PTY。两个入口共用两个来源的查询，各 search 一次。检查同名冲突禁用、系列升级警告与取消。MacPorts 校验主包和四个伴随包、旧版参数与失败即停。未修改系统包或添加系统 tap。Intel Mac 未验。

复测拒绝首次添加 tap，关闭并重新打开同一私有数据根，不再提示。手动添加时受控 PTY 只记录一次 brew tap shivammathur/php。应用与目录回归先复现三处失败。补齐查询结果不完整时的防护后，目录 36/36，PHP 包集成 1/1 通过。

[冲突](php-versions/brew-conflict.png) · [缺 tap](php-versions/missing-tap.png) · [系列警告](php-versions/series.png) · [FPM MacPorts](php-versions/fpm-port.png) · [命令](php-versions/port-tooltip.png) · [安装完成](php-versions/installed.png) · [服务行](php-versions/installed-service.png) · [二次确认](php-versions/removal.png)
