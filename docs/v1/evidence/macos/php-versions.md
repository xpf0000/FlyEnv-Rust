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

## 未信任的 Homebrew PHP 配方修复

用户实窗中 `brew info shivammathur/php/php --json --formula` 拒绝加载。本机只读命令复现相同诊断。原版 `c39c72d` 的 `Php.brewinfo` 固定 Core 和可选 tap，批量失败时逐项读取。Rust 起点 `793c0b0c` 在该失败下只重试 Core，缺少可操作的 tap 行。独立前审核实原版和 MongoDB 的 `ed04a9f1`、`8861ecd2`。按用户要求，PHP 复用版本页终端与单配方准入，点击修复直接执行，并用独立行显示库名和来源。

```sh
python3 -B tests/ui/verify-php-versions.py --brew-repair-fixture --screenshots-dir "$OUT"
cargo test --locked -p flyenv-core --lib package_manager::catalog
cargo test --locked -p flyenv-application --test php_packages --test mongodb_packages
```

macOS arm64 AppKit 四步通过。可读 Core 与两个受限 tap 行同时显示。修复命令文案消失，另一条夹具警告仍可见。首次命令退出 7，按确定回表后可重试。重试期间切到服务再返回，仍是同一内置终端。退出后所点行恢复元数据，同名 Core 冲突重新显示，另一受限行保留。真实 PTY 的私有管理器日志记录精确的单配方参数。应用集成另验带 `@8.4` 的修复、未确认、其他来源、整 tap、失效行与范围外配方的拒绝。系统 Homebrew 信任设置未写入。

Rust 目录 45 项、PHP/MongoDB 包集成、核心 Clippy、TypeScript、NSH、架构检查及协议自检通过。严格 PHP 目标门禁报告历史 `php.fpm-owner` 的独立后审签章需要随当前工作区重新核对，本轮只复验版本页增量。

共享版本表复测使用上述 PHP AppKit 脚本的浅色和 `--theme dark` 两种外观。安装状态未知时显示黄色圆圈叹号，悬停显示说明，成功刷新后所选行的图标消失，另一条受限行保留。另以 `verify-mongodb-sources.py --mode controlled` 验证同一 UI 和内置终端，以 `franken_catalog` 验证单配方直查、缺配方名的拒绝诊断、精确修复和失效行拒绝。独立前后审核对原版版本表、三种查询策略、诊断归属和 Rust 执行参数。修复和装卸使用私有管理器夹具。

用户随后要求取消点击后的重复目录查询。PHP 集成断言记录旧实现额外调用 `tap`、`search`、`info` 和 `--cellar`，修改后修复请求仅追加一条 `trust --formula`。PHP、MongoDB 和 FrankenPHP 的受控 PTY 测试通过，覆盖修复失败和已经信任的配方。macOS AppKit 验证终端显示修复状态、离页返回、失败重试和退出后刷新。独立前后审核对执行范围及共享终端行为。

## 刷新图标

原版 `VersionManager/index.vue` 和 `all.vue` 根据当前来源读取状态旋转图标。按用户要求推广到同类刷新按钮。目录、配方元数据、日志轮询和其他页面各自使用现有读取状态。独立后审指出元数据晚于基础目录返回、日志增量读取及终端任务与查询混用，已补齐。旧请求结束时由请求序号保护当前元数据读取状态。

在 macOS arm64 使用上面的修复夹具分别运行默认浅色和 `--theme dark`。暂停查询，验证刷新按钮忙碌、切到 MacPorts 后停止、切回后恢复。对 2400×1600 截图的 `100x100+2250+160` 区域运行 `magick compare -metric AE`。两帧间隔至少 350 ms，浅色加载时 536 个像素变化，深色 542 个，两个主题空闲时均为 0。目视核对箭头方向随时间变化。

`nsh check App.tsx`、`python3 -B scripts/check-architecture.py` 和 `git diff --check` 通过。以 `nsh test tests/ui/<名称>.test.tsx --target macos` 验证 PackageCatalog、PackageCatalogUpgrade、LogReader、ConfigActionsReview、TomcatHosts、Hermes 共 30 项。另用 `python3 -B tests/ui/verify-podman.py --section onboarding --language en --screenshots-dir "$OUT"` 核对刷新期间的安装引导。PHP 的 ConfigScrollbar、ConfigActionsReview、LogReader、PackageCatalog 共享探针已重跑。全局迁移检查仍有旧探针回执，PHP 目标检查停在历史后审签章。
