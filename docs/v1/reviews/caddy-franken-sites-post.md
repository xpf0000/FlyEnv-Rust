# Caddy 与 FrankenPHP 站点 HTTP 后审

核查产品冻结提交 `38ac3ec`、日志回收 `1b2fe78` 和固定原版 `c39c72d`。独立复用冻结的 macOS arm64 测试程序，真实跑过 Caddy 2.8.4 / 2.11.2、FrankenPHP 1.12.2 / 1.10.1、PHP-FPM 8.3.32 / 8.4.23。每轮使用私有目录、临时高端口、两个文档同根的站点与独立回环上游。原版先前还以相同两组引擎测试过 HTTP 与内部证书 TLS。[固定原版行为与实机证据](caddy-franken-sites-pre.md)

## 冻结版结论

- 两个主域可共享同一 Caddy 端口。经别名实际访问得到静态文档，未启用 PHP 的同站请求 PHP 文件返回 404。另一个域名的同一 PHP 文件返回 `fpm-fcgi:fpm`，嵌入服务在独立端口返回 `frankenphp:embedded`。两个 HTTP 引擎均将带查询串的请求送达指定的回环上游，两个独立的站点日志记录所用别名。测试客户端使用指定的回环解析，无系统 DNS 写入。[真实集成用例](../../../crates/application/tests/host_sites.rs)
- 外部占用 Caddy 申请的新端口时，站点清单已保存新值，应用返回 Caddy 的 bind 错误。原 Caddy PID 和旧站点响应保持，FrankenPHP PID 与服务均保持。旧窗口仅以引擎的 `running` 启用已登记地址，无论该地址是否在运行计划上。刷新时普通列表重新读取已保存的新端口。因此旧实现会把外部占用的地址当成可打开的本站。这个问题也可独立于单次保存错误重现。
- 原生窗口的已有两张图分别显示新增表单和双服务运行时的列表。编辑截图中 Nginx、Caddy、FrankenPHP 实际为 59596、59597、59598。列表中 Caddy、FrankenPHP 两条对应链接可用；Nginx 仍处于停止状态，页面的待应用说明只证明有服务待启动。
- 保留旧数据的范围需按字段说明。原版 `FrankenPHP/Host.ts` 和新渲染器都在 FrankenPHP 端口字段缺失时使用 Caddy 的端口，显式零值会在新版禁用该端口。旧记录仅含数值 `phpVersion` 时，原版 Caddy 会导入对应的 PHP 配置；新版读取明确的 `phpBin`，这类旧记录目前需要在编辑页重新绑定经扫描的 FPM。编辑旧记录且修改 Caddy 端口时，未触摸的 FrankenPHP 保存后跟随新值；当前表单仍显示打开时的旧回退值。这两项兼容差异需单独跟进。
- `1b2fe78` 的日志回收只在相应运行计划释放指定 ID 后进行。真实测试将 Caddy 的本站日志改为指向另一文件的链接。删除站点后 Caddy 报告待重试，FrankenPHP 已删除该 ID 的日志，另一个同根站继续通过 FPM 响应。移除链接并重新应用后，源文件保留且清单终态已收敛。轮转归档另计；固定原版的 `delVhost` 同样只枚举指定主日志/配置和旧名称文件。

## 活跃绑定修正

此次后审者实现了发现的链接修正，以下记录为实施验证。HTTP 运行计划保留稳定站点 ID、主域和端口；Rust 按引擎和协议与当前登记求交。窗口读取可用绑定展示按钮，点击时再次以相同五项查询 Rust。只有当前确实登记和加载的主域地址可返回；调用方不能传入 URL，HTTP 请求与浏览器 DNS 仍使用各自的原本机制。

- 两组引擎进入普通应用路由并重复外部占用操作。从原快照查旧地址、从新快照查占用的新地址都返回空，未受影响的 FrankenPHP 仍取得同一站点的实际 URL。改成另一主域返回空，未支持的协议被拒绝。同一目录重开只有保存的新端口，两引擎均无活跃绑定；独立监听没有收到连接。释放引擎后四个私有 Web 端口均可再次绑定。
- Wire 实际匹配 39 个数据类型和 67 个模块操作，协议负例通过。生产架构、架构负例及 TypeScript 检查通过。产品的 TLS/证书、浏览器实际外部交接、非 macOS 平台及低端口仍需单独验收。
- 正常 AppKit 首次重新链接因临时磁盘不足中断，释放可重建缓存后两个正常窗口均通过。第一次测试使用宿主脚本的 SIGINT 并立即检查端口，碰到异步退出时序；最终验证改为侧栏退出并确认。旧 Caddy 61900 与 FrankenPHP 61901 同时服务时，编辑 Caddy 为外部占用的 61904，窗口准确显示 bind 错误并禁用 61904，FrankenPHP 61901 按钮仍可用，实际 PHP 返回 `frankenphp`。刷新保持；正式退出后四端口收回，同一目录重开显示占用地址且保持禁用。独立监听的接收队列为空。Rust Clippy 对这三个修改的库开启 `-D warnings` 通过。[部分成功的正常窗口](../evidence/macos/caddy-frankenphp-site-partial.png) · [正常窗口复跑脚本](../../../tests/ui/verify-caddy-sites.py)

## 旧站点的 PHP 与回退端口

`5b6a236` 补上上述两项旧数据差异。原版 `Host/Edit.vue` 按 minor 去重，`src/shared/siteRuntime.ts` 用数值 `phpVersion` 查首个相等条目；同一 minor 无法区别两条安装路径。正式实现让旧站点保留原值，只有已登记 PHP provider 在当前目录范围内拥有唯一可信 minor 时才使用其明确的 Unix socket。没有扫描、匹配缺失或同 minor 多路径分别返回诊断，改变绑定或改为静态需要在普通编辑器明确选择。

- 两个独立临时根分别用 PHP-FPM 8.3.32 / 8.4.23 和 Caddy 2.11.2 / 2.8.4 验证。旧整数 83、84 从已受管目录里的原版格式 host.json 读回，纯列表读取后安装清单仍为 unscanned，FPM 没有启动，并逐字核对源文件未变。显式扫描和启动后，请求返回相应补丁版本及 `fpm-fcgi`；999 明确返回无匹配。增加另一个同 minor 的真实二进制后重新 Apply 显示多匹配错误，活 PID、原响应与原始数据保持。旧客户端不传新字段的普通修改保留 `phpVersionFull`、标记和缺失的 FrankenPHP 端口。人为指定 bin 后恢复服务，明确选静态后 PHP URL 返回 404。[业务回归](../../../crates/application/tests/host_legacy_php.rs)
- 正常 macOS 窗口打开上述旧记录，显示 PHP 8.3.32 和已验证的实际路径。修改 Caddy 端口时，未触摸的 FrankenPHP 确实从 63726 变成 63727；手改 FrankenPHP 后保持独立，取消保留原 bytes。再次仅改 Caddy 后保存，文件中的 FrankenPHP 字段依然缺失，旧 PHP 值保持；重新编辑并选择静态后才清掉旧值。首次截图的测试保留 socket 导致背景呈现无关的 Nginx 冲突，最终重拍前先释放全部临时选端口 socket，完整流程通过。[同状态编辑器](../evidence/macos/legacy-site-runtime.png) · [普通窗口用例](../../../tests/ui/verify-legacy-site.py)

本次从已受管的隔离目录读取原版格式，继续保留对系统目录、真实旧数据目录的所有权检查。没有执行旧用户目录的批量导入，Linux/Windows 的正常窗口未测。
