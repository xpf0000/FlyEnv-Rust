# FrankenPHP 内置 PHP 服务验收

> 历史服务批次及已移除脚本仅用于追溯，不作本轮门禁。当前范围见[单目标记录](../../modules/frankenphp-service.md)。

macOS arm64，原版基线、窗口操作及历史见[固定源前审](../../reviews/frankenphp-service-pre.md)。适用于两套已有 Unix 可执行文件。测试使用独立应用目录、回环高端口和产品自己生成的 PHP 页面。

## 产品后端

```sh
export FLYENV_TEST_FRANKENPHP_BINS="$HOME/Library/PhpWebStudy/app/frankenphp/1.10.1/frankenphp:$HOME/Library/PhpWebStudy/app/frankenphp/1.12.2/frankenphp"
export FLYENV_TEST_CADDY_BIN=/opt/homebrew/bin/caddy
export FLYENV_TEST_CADDY_BINS="/opt/homebrew/bin/caddy:$HOME/Library/PhpWebStudy/env/caddy/caddy"
cargo test --locked -p flyenv-application --test frankenphp_service -- --ignored --nocapture
cargo test --locked -p flyenv-application --test caddy_service -- --ignored --nocapture --test-threads=1
cargo test --locked -p flyenv-caddy --lib
cargo clippy --locked -p flyenv-caddy --all-targets -- -D warnings
python3 scripts/check-wire.py --self-test
python3 scripts/check-architecture.py --runtime --self-test
```

以上均退出 0。生产 AppContext 实例化两个独立的服务监管、数据根、配置和日志。真正的 Caddy 在另一个监听上全程保持原 PID 和 HTTP 内容。FrankenPHP 的两个实际 banner 返回三项版本，首次使用同一占用中的端口预检失败后原 PID 继续响应，切换到第二版本取得新 PID。两个引擎分别将 PHP 代码实际写出的 stdout/stderr 放入对应版本的启动日志，逐个读回和清空。退出 AppContext 之后两监听均关闭。

| FrankenPHP | PHP | Caddy | SAPI | PID | HTTP |
| --- | --- | --- | --- | --- | --- |
| 1.10.1 | 8.4.16 | 2.10.2 | frankenphp | 8854 | 127.0.0.1:56414 |
| 1.12.2 | 8.5.5 | 2.11.2 | frankenphp | 8902 | 127.0.0.1:56414 |

单测覆盖 Homebrew 标记、预发行版本、无关 banner 和不合法的日志版本标识。协议正例包含实际字典类型，负例拒绝数字值。既有 Caddy 两版本运行、冲突恢复与滚动日志三项重新执行通过。启动时，FrankenPHP 必须实际用专有当代脚本通过 PHP SAPI 响应每个监听，同时核实引擎 --pidfile 与监管回执一致。单纯的静态 HTTP 响应在前期实测曾早于嵌入 PHP 可用。

## 与固定原版的对应

- 使用原版分属本模块的 Caddyfile、.default、按所选版本的启动输出和错误文件及独立 frankenphp.log。全局日志继续由真实引擎写入（默认 100mb、5 份、720h）。此文件未开放运行中清空；两个启动流使用追加句柄。
- 默认私有配置开启两条 PHP 线程，在 127.0.0.1:8181 提供私有示例页。用户可以编辑 Caddyfile，配置校验及正在运行时的保存后重启依照选中的实际引擎。此段限制无自动 HTTPS 的高端口回环 HTTP，私有 PHP 配置/数据目录及普通用户进程。
- Web 导航沿用原版 src/render/core/AppModules.ts 的组内排序。原版 glob 先枚举 FrankenPHP 后枚举 Tomcat，二者的 asideIndex 均为 4。原生保留 Tomcat 现有 5 使该并列顺序明确；Http Serve 的原版序位为 16。
- 默认 Caddyfile 文档未逐字恢复原版双语注释。静态发行包安装和自定义 Homebrew tap、Linux/macOS 受托低端口、Windows PHP.ini、Host 生成/别名/TLS/Worker、托盘实际操作及 MCP 全日志枚举仍待各自验收。该模块的正式能力为安装扫描、服务、配置检查/文档和启动日志。

## 正常 AppKit 窗口

```sh
python3 tests/ui/verify-frankenphp.py --frankenphp \
  "$HOME/Library/PhpWebStudy/app/frankenphp/1.10.1/frankenphp" \
  "$HOME/Library/PhpWebStudy/app/frankenphp/1.12.2/frankenphp" \
  --screenshots-dir /tmp/flyenv-franken-native-final
```

最终命令退出 0。第一窗口从正常侧栏进入，选择 1.10.1、编辑并检查 Caddyfile、在端口 60954 启动 PID 16492；点击 1.12.2 的行操作后同端口由 PID 16567 提供 PHP 8.5.5。每次都实读了 PHP 页面及其 stdout、stderr 日志，在两个原生编辑器搜索当次版本的标记。第二次独立打开 App.tsx 保持选择 1.12.2、可重新启动并实际响应；窗口中的停止完成后首轮监听已关闭。默认 1200×800 窗口同时显示已验证的 PHP、Caddy 两列，缩窄后仍可在行详情查看。

| 安装 | 原生窗口 |
| --- | --- |
| 1.10.1 | [安装表](frankenphp-1.10.1-service.png) · [错误流](frankenphp-1.10.1-error.png) |
| 1.12.2 | [安装表](frankenphp-1.12.2-service.png) · [错误流](frankenphp-1.12.2-error.png) |

第一次生产宿主链接遇到磁盘空间不足；释放旧可重建产物后，普通双窗口完整执行两轮。单独运行 `nsh test tests/architecture/Registry.test.tsx` 创建另一套测试宿主，也因磁盘不足未运行其原生测试。另行用 Node／esbuild 执行同一 RegistryProbe.verify 全部断言，实际使用产品 AppModules、navigation 和内存 signal；排序、可见性、注册、销毁、身份与平台断言均通过。原生 FrankenPHP 正常窗口的结果来自上列独立生产流程。
