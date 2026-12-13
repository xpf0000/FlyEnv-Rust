# macOS PHP 已加载扩展

基准 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[原版截图与尺寸](original/php-extension/measurements.md) · [独立审查](../../reviews/php-extension-post.md)。macOS arm64，私有 HOME 和数据根。两个 FPM 路径分别对应带 bin/php 的 8.3.32、8.4.23。窗口复拍用 cp -c 将两组程序放入私有临时前缀，结束删除副本。

```sh
export FLYENV_TEST_FPMS="$FLYENV_TEST_FPM:$FLYENV_TEST_FPM_2"
export FLYENV_TEST_NGINX=/opt/homebrew/bin/nginx FLYENV_TEST_OPENSSL=/usr/bin/openssl
cargo test --locked --offline -p flyenv-application --test php_fpm -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline -p flyenv-php --lib extension
python3 scripts/check-wire.py --write --self-test
node --experimental-transform-types tests/architecture/php-extensions.mjs
nsh test tests/ui/PhpExtensions.test.tsx --target macos
nsh test tests/ui/PhpDisabled.test.tsx --target macos
python3 -B tests/ui/verify-php-fpm.py --fpm "$FLYENV_TEST_FPM" "$FLYENV_TEST_FPM_2" --screenshots-dir "$output"
```

- PHE1 普通窗口实际打开 [PHP 8.3.32](php-extension/php-extensions.png) 和 [PHP-FPM 8.4.23](php-extension/php-fpm-extensions.png)，静态版无 php-config，文件夹禁用。两个入口搜索带空白的 ZLiB，只剩 [zlib](php-extension/php-fpm-extensions-search.png)。嵌套配置标题分别断言 [8.3](php-extension/php-extensions-ini.png) 和 [8.4](php-extension/php-fpm-extensions-ini.png)，关闭回到搜索结果，两个 PID 不变。一次验证因 Rust 文件变化触发开发宿主重建而中断，完整重跑通过，退出确认释放两个服务。wire 使用临时 php-config 验证缺失、相对目录拒绝和合法目录解析。组件测打开回调，尚未核实实际 Finder 窗口。
- PHE2 应用测试 6/6，含真实双池 Nginx HTTP 和 TLS。两版逐项对照独立 php -m，各 62 项。初始对照误把启动警告算入模块，修正为读取 PHP Modules 和 Zend Modules 节。单测 3/3，含 CRLF、噪声、损坏列表、缺标记、CLI 和 php-config 数字后缀。wire 自测 61 个 DTO 或枚举、169 个模块方法通过。
- PHE3 Node 验证按 bin 去重、合并刷新、过期结果、独立失败、重试与销毁。面板 3/3，禁用函数 4/4，均实际点击清空按钮。复拍将测试内 screenshots 常量指向输出目录。对照 [1200×800 英文](php-extension/en-php-extension-static.png) 和 [900×800 中文](php-extension/zh-php-extension-static.png)。[搜索](php-extension/en-php-extension-static-search.png)、[失败告警](php-extension/zh-php-extension-static-error.png)、[嵌套](php-extension/en-php-extension-static-ini.png)。抽屉 80%，搜索宽 188，首行 y178.2±1。慢刷时禁用搜索和刷新，失败保留旧行并下移 52，重试后重开读取次数仍为 3。原版最小宽度以下不做验收。

本轮 TypeScript、NSH、格式、架构自测与运行时、core/ php/ application 的全部目标 Clippy、迁移自测 7 项通过。ohmyrust doctor、deps 退出 0。audit 和 gate --strict 退出 2，静态审计仍为 91 错误、69 警告。严格检查内格式和 Clippy 通过，测试编译与执行超过 120 秒，deny 和 machete 未通过。全仓检查仍有缺口。

## PHE4 包来源

```sh
cargo test --locked --offline -p flyenv-php --lib extension -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline -p flyenv-application --test php_packages --test mongodb_packages
nsh test tests/ui/PhpExtensionTable.test.tsx --target macos
python3 -B tests/ui/verify-php-extensions.py --fpm "$FLYENV_TEST_FPM_2" --screenshots-dir "$output"
```

- 第一条在 PATH 可见 brew 和 port、已有扩展 tap 的 macOS 上 9/9。只读真实 Homebrew PHP 8.4 返回 60 行，MacPorts 的 32 行排除 lang www 后为 29 行。MacPorts 本地索引提示较旧，未更新。真实查询使用现有 Cellar 根，未声称其中已有 PHP。隔离 MacPorts 进程验证 php-config84 和变更目录，拆分文件请求后原先预期三次搜索的断言失败，现逐步验证仅重读目录不新增搜索、缺配置另查一次目录。
- 第二条通过。临时 PTY 的 tap 退出 7 再重试，确认后才执行，拒绝重复 tap 和错名。未实际变更系统包。第三条探针 4/4，[英文 Brew](php-extension/en-php-extension-brew.png) · [中文 Brew](php-extension/zh-php-extension-brew.png) · [英文 Macports](php-extension/en-php-extension-port.png) · [中文 Macports](php-extension/zh-php-extension-port.png)。Brew 操作列 190，Macports 150，首行 y178.2±1。中文 Brew 搜索宽 179.44±1，其他 188。升级、清理、删除和安装在本探针只测回调。
- 最后一条在临时 Cellar 使用真实 PHP 8.4.23 的克隆、受控 php-config 和包命令。正常 AppKit 先到[已加载](php-extension/window-loaded.png)，拒绝自动确认后未改动，显式确认后[命令失败](php-extension/window-failed-tap.png)，同页[重试成功](php-extension/window-brew.png)。搜索 XDEBUG-wide，复制指令和[模板](php-extension/window-xdebug.png)，重开只查一次包名，新增 http.so 后刷新[置顶和复制](php-extension/window-refresh.png)。移除该文件后从 Loaded 强刷，返回来源时已更新。最初测试在附加窗口用模拟剪贴板断言超时，改用 pbpaste 比对本轮写入的系统剪贴板值后全程通过。
- 首次全仓重跑在文档测试阶段遇到并行修改导致的旧依赖。随后固定 Rust 文件执行 cargo test --locked --offline 退出 0，汇总 417 passed、94 ignored（含子进程用例）。再拆分文件快照后按上列命令复测并通过协议自测 61 个 DTO 或枚举、171 个模块方法。全仓审计仍为 91 错误和 69 警告。清理本轮 61 个已退出的测试可执行文件约 3.6 GiB。

## PHE5 Homebrew 扩展操作

在 macOS arm64 的私有目录运行。以下 AppKit 命令仍使用上面的 PHP 8.4.23，包管理器是具有独立 Cellar、opt 和回执的本地测试程序。PTY、复制、目录、配置、文件描述符和窗口为真实系统效果。未对本机 Homebrew 安装、升级或清理。

```sh
cargo test --locked --offline -p flyenv-terminal --lib --test managed
cargo test --locked --offline -p flyenv-php --lib extension
cargo test --locked --offline -p flyenv-application --test php_extensions --test php_packages --test mongodb_packages
node --experimental-transform-types tests/architecture/homebrew-updates.mjs
nsh test tests/ui/PhpExtensionTable.test.tsx --target macos
python3 -B tests/ui/verify-php-extensions.py --fpm "$FLYENV_TEST_FPM_2" --screenshots-dir "$output"
```

- PTY 单测 9、受管进程 6，验证进程树收尾后只执行一次成功回调，复制期间保持互斥。退出 7 和取消后退出 0 均不触发复制。客户端离开不丢结果。PHP 单测 10 通过，2 项本机目录查询另见 PHE4。已有文件原子替换后旧文件描述符仍读到旧内容，拒绝链接越界、错误 keg 与空目录。
- 应用测试私有 PTY 六次。失败退出 7，成功但缺库保留 0 和独立错误，用户明确再次安装才生成 yaml.so。升级 Xdebug 替换旧库，HTTP 预览时没有库，之后手工加入的文件未被覆盖。清理仅移除旧 keg，既有库与 ini 内容不变。错管理器、错行、跨模块、未确认、旧预览或旧指纹均拒绝。带修订号的 2.0_1 初测返回 Homebrew version changed，修复后接受 2.0_1，拒绝 2.0。
- Node 7 组覆盖提交前取消、重挂、独立刷新、迟到预览、已提交与结果未知。重现 unknown 状态关闭抽屉后错误释放互斥，修复后不允许再次提交。
- 正常 AppKit [包状态](php-extension/updates.png) → [确认升级](php-extension/preview.png)和[清理提示](php-extension/cleanup.png)均先取消，无命令。再确认[升级完成](php-extension/upgraded.png)，实查库字节。手改该文件后清理旧版未覆盖。YAML [缺库](php-extension/partial.png)切回 Loaded 再重挂，计数仍为一次，显式重试后[已安装](php-extension/installed.png)。原版扩展表同输入的 4 组探针复测通过，清理验证取消和确认两条分支。

- 最终修订号与原版提示词复测通过。另跑 PhpExtensions、PackageCatalog、PackageCatalogUpgrade、BrewUpgradeDialog，TypeScript、NSH、格式、架构自测与运行时、四个变更 crate 的全部目标 Clippy 通过。wire 62 个 DTO 或枚举、171 个模块方法通过。ohmyrust audit 仍为 91 错误、69 警告。

## PHE6 MacPorts 与删除

```sh
cargo test --locked --offline -p flyenv-php --lib extension
cargo test --locked --offline -p flyenv-application --test php_extensions --test php_packages --test mongodb_packages
node --experimental-transform-types tests/architecture/php-extensions.mjs
node --experimental-transform-types tests/architecture/homebrew-updates.mjs
nsh test tests/ui/PhpPortTerminal.test.tsx --target macos
python3 -B tests/ui/verify-php-extensions.py --fpm "$FLYENV_TEST_FPM_2" --screenshots-dir "$output"
```

- 扩展单测 15 通过，2 项本机查询见 PHE4。MacPorts 测试以私有 PATH 和显式注册的 php-fpm84 验证真实受管 PTY。重复挂接复用同一 ID。取消、clean 退出 7、install 退出 8、命令成功但没有目标库都不写入私有 ini。成功只写该行 ini，校验 zend_extension=xdebug.so、输出目录及模板，原始 ini 未改。重复安装和忙时删除拒绝。链接到外部目录时删除拒绝，恢复后删除不改变包命令计数与配置。
- AppContext 通过正常桥接协议拒绝未确认、错行、错来源、错管理器、多余路径、旧版本、硬链和软链。普通窗口在升级与清理之后，先取消再确认[删除 YAML](php-extension/removed.png)。只移除指定库，原 keg、相邻扩展和命令记录不变。以上均为隔离包管理器，未修改用户系统包或调用 sudo。
- Node 4 组目录和 8 组任务通过。目录刷新失败的测试首次得到 true，修正后为 false，保留独立来源行，重试成功。应用请求携带 port 和所选运行时，后处理失败可查看具体错误。
- AppKit 使用原生终端与受控日志，分别复拍[英文运行](php-extension/en-php-extension-port-running.png)、[英文结束](php-extension/en-php-extension-port-finished.png)、[中文运行](php-extension/zh-php-extension-port-running.png)、[中文结束](php-extension/zh-php-extension-port-finished.png)。先测得容器高度差 2 点，调整后两种语言均通过 551±1，确认与取消高 32、y737±1。切回 Loaded 后刷新可用，返回 Macports 恢复输出，结束前后禁用来源刷新，确认返回已装行。探针只替代任务回执和日志流，单独的 Rust 测试验证真实 PTY。未在真实 /opt/local 运行写入流程。
- wire 63 个 DTO 或枚举和 171 个模块方法，格式、四个变更 crate 全部目标 Clippy、架构自测与运行时、TypeScript、NSH 与 6 组面板测试通过。回查该轮 gate 原始日志，ohmyrust audit 实为 95 错误和 69 警告。此前误记为 91。新增四处为 port_tests.rs 中的 PTY 测试 unwrap，随后在 PHP 项目回归中改为返回错误。
