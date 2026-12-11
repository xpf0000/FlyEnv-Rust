# 安装表 PATH 目录与首选命令

macOS arm64。查询共用的 Installation 回执保留 `inPath`，另返回 `inEnvironment`。后者表示安装的命令目录列在本次进程 PATH。PHP 使用 CLI 目录。旧回执允许缺少新字段。[原版调查、已用契约与基线](../../reviews/service-table-environment-pre.md)

| 私有环境 | 原生回执与 OS 验证 |
| --- | --- |
| 真实 Homebrew httpd 2.4.66 与 Apple httpd 2.4.59 各有一个目录链接 | A:B 时 A 为 (true, true)、B 为 (true, false)；反转顺序后 A 为 (true, false)、B 为 (true, true)。元组按 (inEnvironment, inPath) 排列。两次按命令名运行 `httpd -v` 的输出均与显式路径相同。 |
| 文件 shim 指向 A，B 的目录在 PATH | A 为 (false, true)，B 为 (true, false)。不把文件别名当作整个安装目录。 |
| 相同进程、PATH 字符串保留，目录链接从 A 原子换到 B | 显式刷新后 A 为 (false, false)，B 为 (true, true)。先前缓存的规范目录集合只在原查询内有效。 |
| 真实 PHP-FPM 8.3.32 只有 CLI/bin 进入 PATH | FPM 行为 (true, false)，三个顺序组合均符合原版 PHP 的 CLI 规则。 |
| 真实 Homebrew Caddy，实际可执行文件的目录在 PATH | 同一 AppContext 的 Caddy 扫描也返回 (true, true)。 |
| 相同文件名的 Redis 受控版本 | 原有首选标记及删除首项后次项接任断言通过；新增文件 shim 与真实目录区分断言通过。 |

运行命令以两个安装好的 httpd、一个可选的真实 FPM 和 Caddy 路径为参数。测试只打开各自子进程中的私有 PATH 和临时应用数据目录。

```sh
FLYENV_TEST_APACHE_BINS=/opt/homebrew/opt/httpd/bin/httpd:/usr/sbin/httpd \
FLYENV_TEST_FPM="$HOME/Library/PhpWebStudy/app/static-php-8.3.32/sbin/php-fpm" \
FLYENV_TEST_CADDY=/opt/homebrew/opt/caddy/bin/caddy \
  cargo test --locked -p flyenv-application --test installation_environment --test discovery_environment -- --include-ignored --nocapture
cargo test --locked -p flyenv-redis --test discovery -- --nocapture
cargo test --locked -p flyenv-shared --test directory_batch -- --nocapture
cargo test --locked -p flyenv-platform visited_directory_preserves_source_depth_and_separate_module_rules -- --nocapture
```

A8.6 的启动管理器调用 2 次；双模块加载、强刷、清列表及四次查询渠道均新增 0 次；显式重探和管理器同路径替换分别新增 2 次。八个并发读者实际枚举 1 次、命中 7 次，双模块别名/循环用例实际枚举 1 次、命中 1 次、跳过 4 次。PATH 增量对每个不同条目取规范目录和文件类型，结果只在本次请求中共享，不增加目录枚举、版本命令、shell 或包管理器调用。Linux、Windows 与 login shell 或系统注册表环境源另验。

正常 Apache 窗口在两套真实安装的 Env 单元格上分别读到 “Directory in PATH · First match” 和 “Directory in PATH”。切选、真实进程切换及已保存偏好均独立于 PATH 顺序。原生 `nsh test tests/ui/ServiceTable.test.tsx --target macos` 三项通过，1080×640 pt 宽表能区分目录与首选，540×550 pt 详情给出同样的状态；缺少新增字段的旧行只报告为首选。截图保留两种安装行状态。[A 运行、B 选中](apache-audit/apache-cross-selection-retested.png) · [B 已运行、A 仍是命令首选](apache-audit/apache-switched-service.png)
