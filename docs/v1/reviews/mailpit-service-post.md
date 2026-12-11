# Mailpit 本地收件服务后审

审查对象为 `7c9a1df`（集成 `8f629ce`），对照原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。macOS arm64 的本地收件闭环通过。后审在日志清空中复现了一处数据损失，修订 `790d7dc` 和对应回归已通过。[版本前审](mailpit-service-pre.md) · [正常窗口运行记录](../evidence/macos/mailpit-service.md)

## 原版行为和界面

固定源码的 `src/render/components/MailPit/Index.vue` 从已安装行的运行标记决定是否显示网页入口。它读取保存的配置，按端口拼接回环 URL。`Config.vue` 提供原文和常用项目。`Logs.vue` 在挂载时取得 `fetchLogPath` 并将路径交给公共 LogVM，原版 `Log/setup.ts` 的清空直接写该路径。`src/fork/module/MailPit/index.ts` 从活动的 `MP_` 赋值构造进程环境，三平台模板在 `static/tmpl/{macOS,Linux,Windows}/mailpit.conf`。历史 `2897056a`、`5cd69a6d`、`dd1b66f6` 与环境/启动方式的演进见前审。

单独运行 pinned Electron 组件，注入与新版真实窗口一致的两条安装记录，1.30.1 已选且运行，1.31.2 已安装。旁接只读 store 和文件适配器，真正渲染原版 MailPit 与 ServiceManager。DOM 校验四个页签、两行路径和版本、选中行与打开邮箱按钮，再注入停止状态确认邮箱按钮消失。原版和新版服务截图都是 1200×800 pt、2×。原版图只展示右侧业务组件。新版普通窗口提供 Service、Config、Log；独立 Version 页、原版全部常用项还待迁移。[行快照](../evidence/macos/mailpit-review/rows.json) · [原版服务](../evidence/macos/mailpit-review/original-mailpit-service.png) · [新版服务](../evidence/macos/mailpit-service.png)

已逐张复核现有 AppKit 服务、已保存配置和日志截图，并核对实际双窗口测试脚本和最终日志。其两个独立应用进程恢复同一配置和安装偏好，Web 51549 和 SMTP 51550 分别属于初次、切换、重开的同一 PID。此次独立跑的是 Rust 应用入口、真实协议和原版 Electron；AppKit 图来自实施者的正常窗口。系统浏览器交接与 Windows/Linux 运行仍待实机验收。[配置图](../evidence/macos/mailpit-config.png) · [日志图](../evidence/macos/mailpit-log.png)

## 真实协议与故障

- 独立复跑固定原版模板。Mailpit 1.30.1 和 1.31.2 分别使用 PID 34077、34081，Web 53638、SMTP 53639。真实 SMTP 接收 `.invalid` 夹具，HTTP 验证正文。任一端口被独立监听者占用时，两版本均退出 1。停机重开丢弃临时邮件；原有 SQLite 中两封邮件及各自 ID 完好。
- 新版使用已验证的精确可执行文件、独立进程组、私有 HOME/TMP 和 `env_clear`。运行和打开网页都核验两个连接属于当前服务 PID，并读取 HTTP 就绪响应与 SMTP 欢迎/EHLO。`/capture/` 首页、API 与 SMTP 均实测可达。冻结版应用回归 3/3，修订后 5/5。后者 Web 53020、SMTP 53021，普通运行的 PID 32106、32157、32203。对两个端口分别制造冲突，旧邮箱链接、PID 与邮件保持；另一版本启动后就绪失败能恢复上代邮箱。
- 独立终止刚获真实响应的受管 Mailpit，观察 `status=error`、PID 和网页 URL 消失。端口可重新绑定，第三方持有 SMTP 时应用重启失败且网页入口继续为空。释放后，1.30.1 从 32231 到 32243，临时邮箱清空；1.31.2 从 32255 到 32267，显式 SQLite 中的邮件 ID 保留。只向本次私有测试的数据根、回环监听和自有子进程发起操作。
- 配置的有效赋值保留第一个等号之后的完整值，重复键最后一次生效。Web/SMTP 端口必须不同且为回环非特权端口，日志与 SQLite 置于受管目录。已回归目录外路径、链接、外部绑定、SMTP 中继、Webhook 和 POP3 凭据拒绝。关闭版本联网检查、SMTP 反向 DNS、远端 CSS/字体是后台生效的策略。外部转寄、完整认证/TLS/POP3、包来源安装及跨平台支持没有纳入本段。

## 清空日志的复现和修订

冻结版先显示 `a.log`（`first log`），在确认期间把 `MP_LOG_FILE` 保存为 `b.log`（`second log`）。原生回调丢掉读游标，Rust 清空时重新解析配置。独立应用路由即便携带 A 的身份，仍成功返回 B 的路径，B 长度变成 0；冻结产物对新增回归确实失败。

修订后，原生 LogView 在打开确认框前保存游标，Mailpit 提交 `logClear {kind, expectedId}`。模块锁住配置，打开本次解析的受管文件，在同一文件句柄上核对身份并完成截断。切换到 B、同一路径轮转后替换为新文件，两种情况均返回 `conflict`，原文件及替换文件字节完整。重新读取 B 的当前身份才能清空。旧客户端只给 `kind` 的行为保留；其他尚未实现带身份清空的 provider 收到显式身份时会拒绝。此处的修订由发现问题的后审者实施，仍需另一人独立复核该改动。

## 复跑

```sh
export FLYENV_TEST_MAILPIT_BINS="$HOME/Library/PhpWebStudy/app/static-mailpit-1.30.1/mailpit:$HOME/Library/PhpWebStudy/app/static-mailpit-1.31.2/mailpit"
cargo test --locked -p flyenv-application --test mailpit_service -- --include-ignored --nocapture --test-threads=1
python3 tests/parity/verify-original-mailpit.py --original ../FlyEnv \
  "$HOME/Library/PhpWebStudy/app/static-mailpit-1.30.1/mailpit" \
  "$HOME/Library/PhpWebStudy/app/static-mailpit-1.31.2/mailpit"
python3 tests/parity/verify-original-renderer.py --views mailpit --original-checkout ../FlyEnv \
  --mailpit-fixture docs/v1/evidence/macos/mailpit-review/rows.json --screenshots-dir /tmp/mailpit-original-images
```

`cargo clippy --locked -p flyenv-application --test mailpit_service -- -D warnings`、TypeScript `--noEmit`、`check-architecture.py --self-test`、`check-wire.py --self-test` 均通过。
