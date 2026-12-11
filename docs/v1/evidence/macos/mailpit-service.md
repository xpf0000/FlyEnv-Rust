# Mailpit 本地收件与网页入口验收

固定原版的环境配置、临时收件模式、永久数据库、网页入口和双版本实跑见[前审](../../reviews/mailpit-service-pre.md)。

## 普通用户数据与服务

- 每个应用数据根有自己的 mailpit 所有者、配置、默认文件、日志、运行代目录和安装偏好。服务在独立进程组中运行精确选择的二进制，两个正常实例实测均为 macOS arm64。私有根权限为 0700。
- 默认 Web 与 SMTP 分别在 127.0.0.1:8025 和 127.0.0.1:1025。端口必须不同且不小于 1024。启动及启动后的网页入口均核对活的 Web/SMTP TCP 连接归属同一受管子 PID，并验证 HTTP readyz 与 SMTP greeting/EHLO。支持带路径的网页根目录；实际入口随已运行的 Plan，编辑但尚未应用的端口不会改变现有链接。
- 默认使用本次服务运行代目录的临时 SQLite。成功停止或切换版本时清除该临时邮箱；切换迟发失败时保留上一代计划和数据库用于恢复。指定 MP_DATABASE=data/inbox.sqlite 后可跨应用重启及版本使用同一收件箱。
- 原生配置编辑器支持原文、公共默认、导入/另存、检查及保存后重启。解析以活动的 MP_ 环境项为准，等号后的值完整保留；重复项以最后一次赋值为准。日志取实际运行计划的 MP_LOG_FILE，停机后取已保存配置。可在专有根及 data/logs 下指定 SQLite/日志文件。路径、日志及 SQLite 辅助文件需满足现有受管文件检查。
- 首段接入扫描、安装偏好、普通服务/组目标、配置与日志。静态下载、Homebrew 源、44 项表单的全部控件、POP3、UI/SMTP TLS、外部认证/存储、自动转发与 Webhook、Podman 和独立实际浏览器交接仍待专项验收。首段按普通本地收件模式处理其他设置，出现未支持的活动键会给出错误。

## 真实 Rust 验收

```sh
export FLYENV_TEST_MAILPIT_BINS="$HOME/Library/PhpWebStudy/app/static-mailpit-1.30.1/mailpit:$HOME/Library/PhpWebStudy/app/static-mailpit-1.31.2/mailpit"
cargo test --locked -p flyenv-application --test mailpit_service -- --include-ignored --nocapture --test-threads=1
```

首轮实际 AppContext 中 A PID 24980，B PID 25032，重开后 PID 25056。Web http://127.0.0.1:50552/capture/ 与 SMTP 127.0.0.1:50553 均仅由当前同一子进程响应。夹具自本地 SMTP 投递，使用 .invalid 地址；收件 ID 和正文通过本地 HTTP API 核对。Web 或 SMTP 任一监听被外部测试 socket 占用时旧 PID/邮件仍在。另用只保留真实版本探测、故意在前台退出 41 的夹具触发迟发失败，原版本实际重启并保持原临时邮件 ID。成功更换实际安装后默认收件箱为空；显式 SQLite 在重启后保留原邮件。AppContext 正常退出后两监听均关闭。由于当时磁盘不足，首轮以 cargo rustc 的 -Cstrip=none 和 -Csplit-debuginfo=off 链接同一个测试并直接运行，退出 0。

最终使用上列标准 cargo test 命令重跑，3/3 通过、退出 0。双版本实库在 Web 51457/capture/、SMTP 51458 运行，三个真实 PID 为 27572、27628、27655。同组其他测试核对禁止外部路径/链接、限制监听和转发/回调、缺失日志、重复/注释/等号值、配置 revision 冲突、旧版探测的离线 fallback 与缓存。Clippy （-p flyenv-mailpit --all-targets -- -D warnings）、格式、TS、check-wire.py --self-test（35 个 DTO/枚举及 63 个模块方法）和 check-architecture.py --runtime --self-test 均退出 0。

## 两个正常 AppKit 窗口

```sh
python3 tests/ui/verify-mailpit.py --mailpit \
  "$HOME/Library/PhpWebStudy/app/static-mailpit-1.30.1/mailpit" \
  "$HOME/Library/PhpWebStudy/app/static-mailpit-1.31.2/mailpit" \
  --screenshots-dir /tmp/flyenv-mailpit-native-accepted
```

最终退出 0。第一个 App.tsx 窗口从 Email Server → Mailpit 选 1.30.1，编辑并检查配置、启动双监听、显示网页入口，真实 HTTP 返回 Web 首页。经 SMTP 捕获夹具后停止再启动，默认临时邮箱清空；在运行中保存 MP_DATABASE=data/inbox.sqlite 后保存和启动实际生效，SMTP 消息正文可从当前 HTTP API 读回。点击另一安装行实切 1.31.2，同一消息 ID 保留；进入日志编辑器能搜索到本轮端口。第二个 App.tsx 进程恢复已选 1.31.2，启动后复读原 ID，最后由窗口停止。

| 管理入口 | SMTP | 初始 PID | 换版 PID | 重开 PID |
| --- | --- | --- | --- | --- |
| http://127.0.0.1:51549/capture/ | 127.0.0.1:51550 | 27857 | 27990 | 28071 |

[正常服务表及网页入口](mailpit-service.png) · [已保存配置](mailpit-config.png) · [真实日志](mailpit-log.png)

窗口初次宿主构建遇磁盘不足；另一次运行时测试源变动触发开发热重载。最终运行在已冻结源码上完成。系统默认浏览器未被自动打开；生产 URL 路由、按钮显示以及同一 URL 的真实网页内容分别由 Rust 和窗口夹具验证。
