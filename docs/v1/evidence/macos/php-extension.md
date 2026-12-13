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
