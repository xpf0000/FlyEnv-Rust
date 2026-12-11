# Mailpit 本地收件与普通用户服务前审

原版基线 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。原生基线 9714cde 只有 emailServer 导航占位。两套实际 macOS arm64 安装已在隔离应用目录完成投递、打开网页、读取邮件、端口冲突和重开核对。

| 原版行为及来源 | 首段验收与边界 |
| --- | --- |
| src/render/components/MailPit/Module.ts、Index.vue、aside.vue | typeFlag mailpit，emailServer，asideIndex 13，服务/托盘声明。服务、版本、配置、日志四个页签并调用 checkVersion。仅有 running 安装时出现 Web 管理按钮；原版从 mailpit.conf 取 MP_UI_BIND_ADDR 的端口，外部打开回环 HTTP 根目录，缺字段回落 8025。原生应使用当前实际运行计划确认的端口和地址，避免配置已改未应用时指向其他服务；首段仅暴露受管本地入口。 |
| src/fork/module/MailPit/index.ts 的 allInstalledVersions、dd1b66f6 | Unix/Windows 同名可执行文件（Windows 为 mailpit.exe），自定义扫描目录、去重、并发查询、排序。先执行精确 bin version --no-release-check，旧 CLI 才尝试 version。两本机引擎实际输出可执行路径跟 v1.30.1/v1.31.2 和 Go 版本。可复用按可执行身份的扫描缓存、偏好、当前组目标与生命周期。 |
| fetchAllOnlineVersion、brewinfo、portinfo；src/helper-go/module/mailpit.go | Unix 为 static-mailpit-版本/mailpit 和 .tar.gz；Windows 为 mailpit-版本/mailpit.exe 和 .zip。版本表包含静态与 Brew、禁用 Port，官网是 axllent/mailpit/releases。macOS 原版安装后有定向处理 quarantine。实际下载安装、版本源和全局 Helper 不属本地收件首段。 |
| initConfig、static/tmpl/{macOS,Linux,Windows}/mailpit.conf、Config.vue | 首次从平台模板生成 mailpit.conf 和 .default，替换 ##LOG_FILE##，已有配置保留。原版模板明确 0.0.0.0:8025 Web、:1025 SMTP、:1110 POP3 与 500 封保留数。首段普通预设将 Web、SMTP 限回环；未配置 POP3 认证文件时两实库都不监听 POP3。内容按 MP_ 环境赋值解析，允许等号出现在值里，后条覆盖前条。不应经 shell 解释。 |
| Config.vue 的 Common/Conf | 44 项，General 10、Web UI & API 9、SMTP server 12、SMTP relay 3、POP3 server 4、Tagging 4、Webhook 2。含文件选择、枚举、布尔、原文和默认模板。普通双监听设置、日志、保存冲突/重载/恢复优先；TLS、权限文件、POP3、转发、SpamAssassin、Webhook、远程资源、Podman 等各自需要单独实测，首段不得默认开启。 |
| _startServer、src/fork/util/ServiceStart.ts、fdcd071f/4ce79270 | 直接 spawn 已选二进制、不传配置文件 argv，配置条目以 execEnv 注入。原版工作目录默认为二进制目录、另写标准输出和标准错误的版本启动日志，管理器保存 mailpit.pid。原生私有 cwd、HOME/TMP、配置与受管子进程；可复用 OwnedService、版本组目标和 web_panel::owned_connection。Web 就绪和 SMTP 实际 greeting/EHLO 都需对上同一子进程。启动前预检两个监听；运行期切换遇失败不得撤掉仍健康的现有服务或挂到别人的邮箱。 |
| Logs.vue 与 fork fetchLogPath、getLogFiles | 用户日志页读取 MP_LOG_FILE 的实际目标后交共享 Log；缺配置/无目标会得到空路径。原版匹配 includes 后按等号取末段，对注释、重复项或带等号路径有歧义；采用与启动一致的活动键解析。getLogFiles 列公共默认 mailpit.log。生产首段应只授权本产品私有日志，显示缺失/空/增量及确认清空。 |
| MP_DATABASE、继承自 Mailpit 的 Web UI 和邮件 API | 模板未配置 MP_DATABASE，默认临时收件箱：重开后确实为空。显式选择的 SQLite 文件可跨这两个可执行版本保持完整邮件与 ID。应保留用户的临时/持久选择，限制私有路径或另做明确外部文件授权。停止、刷新、选择安装版本和卸载程序不可隐式清空已选择的数据库。 |
| 历史 18704ec3、2897056a、5cd69a6d、dd1b66f6、fdcd071f、4ce79270；src/render/components/Podman/compose-build/Form/Mailpit.ts | 原版从专用模块迁移到当前目录，减少不必要的 Helper 请求、先禁版本联网检查、从脚本启动改成直接 spawn。Podman 打包是另一消费者。固定原版 test 目录没有 Mailpit 专用实库断言，下面的双引擎验证补足收件与持久性基准。 |

## 真实引擎与固定模板

```sh
python3 tests/parity/verify-original-mailpit.py --original ../FlyEnv \
  "$HOME/Library/PhpWebStudy/app/static-mailpit-1.30.1/mailpit" \
  "$HOME/Library/PhpWebStudy/app/static-mailpit-1.31.2/mailpit"
```

退出码 0。脚本直接读取固定 Git 模板，将所有监听目标移到临时回环高端口、禁用版本联网检查/反向 DNS/远程内容，子进程环境从空字典构造。SMTP 仅使用两个 .invalid 夹具地址，本机原生 HTTP 客户端独立读取 Web 首页、readyz、消息列表与正文。实际 Web 62758、SMTP 62759，PID 19465（1.30.1）、19483（1.31.2）。各版本遇任一端口被占都退出 1，自有监听回收；正常 SIGTERM 均退出 0。显式 SQLite 跨版本保留两封邮件及各自原 ID；另在默认临时收件箱投递一封、重开后计数为 0，再打开此前 SQLite 仍为原两封。过程未打开用户浏览器，未调用系统邮件程序。

该证据验证的是固定原版模板、进程参数约定和真实 Mailpit 引擎。原生页面/受管 PID、代理旁路、实际浏览器 handoff、原生保存后重启和多平台需要各自在生产实现上复验。
