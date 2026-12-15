# Swoole CLI 受管包及扫描

macOS 15.0.1 arm64。原版固定 c39c72d，[隔离原版与官方包基准](original/swoole-cli/README.md)覆盖双语、项目命令和元数据。以下测试使用临时应用根和现有的 Rust 下载、版本缓存、项目及文件所有权检查。

## 版本发现

以官方 5.1.8 目录和一个有子目录 runtime/swoole-cli 的私有夹具调用 InterpreterModule 的扫描接口。三项通过。验证 Swoole 版本优先于 PHP，嵌套程序两次扫描命令只执行一次，旁边新增和编辑 php.ini 会失效，带配置命令失败后可从 stderr 读取版本，移除 ini 后失败可重试。外部根没有生成 php 或覆盖配置。

```sh
FLYENV_SWOOLE_DIR="$RUNTIME" FLYENV_SWOOLE_VERSION=5.1.8 cargo test --offline --locked -p flyenv-interpreters --lib swoole_probe -- --include-ignored
```

## 官方 Static

OneEnv 返回 17 项 arm64 版本，选择 5.1.8。首次直接请求 GitHub tag 接口遇到 403 rate limit exceeded，未发布到受管目录。按 [上游记录](original/swoole-cli/macos-asset-metadata.tsv) 加入已发布的 21 条摘要，独立逐项校对通过。其余历史包仍需上游提供可核实的校验值。

| 来源 | 归档网络字节 | SHA256 | 结果 |
| --- | ---: | --- | --- |
| 预先放入临时缓存的官方包 | 0 | 8caec360b3c36a6e325c9aa2ac6353b1c30c21aa47f90ed78a85657054569cef | Installed，20.00 秒 |
| 全新临时根 | 18408876 | 8caec360b3c36a6e325c9aa2ac6353b1c30c21aa47f90ed78a85657054569cef | Installed，11.91 秒 |

两次都校验归档、实际执行 --ri swoole，等待状态到 Installed，warning 为空。确认 swoole-cli、独立 php、php.ini、php-fpm.conf、composer、cacert.pem 六项存在。证书写入最终安装路径。在 ini 写入注释后实扫，配置逐字节保留。使用安装收据显式确认移除该版本，检查目录已退出。耗时是整个测试的时间，包含配套资源下载。

```sh
FLYENV_SWOOLE_ARCHIVE="$ARCHIVE" cargo test --offline --locked -p flyenv-interpreters --lib swoole_release::tests::official_install_and_uninstall -- --ignored --nocapture
cargo test --offline --locked -p flyenv-interpreters --lib swoole_release::tests::official_install_and_uninstall -- --ignored --nocapture
```

首行 ARCHIVE 指向已校验的官方 swoole-cli-v5.1.8-macos-arm64.tar.xz。第二行进程没有 FLYENV_SWOOLE_ARCHIVE。版本 6.2.5 在当前系统无法加载，见原版基准。以上只覆盖 Rust provider。普通窗口、跨页任务、配置恢复和项目进程按实际执行结果另记。

## AppKit 及专项

`python3 -B tests/ui/verify-swoole-cli.py --binary BINARY --screenshots-dir OUTPUT` 首次 Service 因手写测试偏好缺少 selected 失败。补齐空选择后正常窗口通过。英文浅色 1200×800 添加项目，从 Hyperf 切回 Native，选择官方 5.1.8，自动加入已存在的 server.php。使用原版命令在回环端口启动真实 Swoole HTTP 服务。HTTP 响应逐字段断言扩展版本、工作目录、PHPRC、SSL_CERT_FILE、CURL_CA_BUNDLE。停止后连接失败，下一次中文深色 900×800 重开仍能启动、停止和取消编辑。版本页只显示静态数据源，本项显示三行隔离目录夹具。安装证据见上方 provider 结果。

- `nsh test tests/ui/SwoolePresets.test.tsx --target macos` 通过 2 项，包含六类命令、路径转义、旧项目推断和明确 Custom。
- `cargo test --offline --locked -p flyenv-core --lib language_projects::run` 通过 6 项，含前后台分支、终端脚本文字检查和既有运行身份保护。sudo 只在记录器检查文本。
- `cargo test --offline --locked -p flyenv-interpreters --lib swoole -- --include-ignored --nocapture` 传入上述目录、5.1.8 和官方归档，7 项通过。增加同目录优先级、嵌套包、缺失或多候选、带标记临时目录和旧记录重复加载等断言。
- 原版每次启动清除 stdout 和 stderr，现有受管项目继续追加输出，保留上一次退出的诊断。强制删除安装目录明确包含已编辑配置。未声明当前机器可以加载 6.2.5，也未以 arm64 代验 Intel Mac。

## 独立审查后复测

- 在旧版键名和过期命令的重开用例中，首次实现会立即改写记录。后续改为读取快照时仅在内存恢复。两次运行因并行编辑 Rust 引发 NSH 重载断开，待工作树静止后复跑整份 verify-swoole-cli.py 退出 0。断言第二次真实 HTTP 返回正确结果，取消编辑后磁盘仍保留旧键和 stale.php 原值。两次均已停止服务并确认端口关闭。
- [英文编辑](swoole-cli/en-edit.png) · [英文下屏](swoole-cli/en-lower.png) · [英文运行](swoole-cli/en-running.png) · [中文编辑](swoole-cli/zh-CN-edit.png) · [中文下屏](swoole-cli/zh-CN-lower.png) · [中文运行](swoole-cli/zh-CN-running.png)。改用可选择文本后英文命令区无原有蓝灰色块及行号空白，滚动到底后下屏位置上移。真实复制和外部路径选择待测。
- 追加坏项目、修复重试与 3456.0 断言。cargo test --offline --locked -p flyenv-interpreters --lib swoole 通过 6 项，跳过先前另行实测的 2 项。针对 flyenv-interpreters 的 clippy --lib --tests -- -D warnings 通过。cargo test --offline --locked -p flyenv-application --test project_terminal 通过 4 项，nsh test tests/ui/PhpProjects.test.tsx --target macos 双语 2 项通过。共享桥检查 63 个类型、276 项方法，架构检查、tsc 与迁移检查通过。
