# 站点与本仓库 Go Helper v51 实测

2026-12-26，macOS arm64。验证对应 [module.hosts](../../../modules/module.hosts.md) 和[独立后审](../../../reviews/module.hosts-post.md)。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。本次对系统改动取得单独授权。

## 实际系统与业务入口

在本仓库 helper-go 执行 `CGO_ENABLED=1 go build -mod=readonly -trimpath -o <临时目录>/flyenv-helper .`。临时 ad hoc 签名，标识 flyenv-helper。以 `cargo test --locked --offline -p flyenv-application --test site_network --no-run` 编译隔离测试。最终系统回归使用的两个文件 SHA-256 如下。

- Go Helper `0852f414680e2fb70315adbf8d531eda90d14d29a6e6ed941ae91579eb967b6c`
- AppContext 测试 `e39154a7cd9fcfbf49210302d30a2389b903a4b974504a620a4d67556b58fbf1`

临时脚本经系统管理员授权，校验暂存二进制摘要和签名，备份原服务、策略、密钥和 hosts。停止 com.flyenv.helper，以当前 UID 和空的 /private/tmp 子目录注册本地程序，沿用原 launchd 任务、套接字和自动托管块。测试根含 .disposable-site-network 标记。对该根设置 FLYENV_TEST_SITE_NETWORK 后运行测试二进制 `--ignored --nocapture live_site_network`。测试结束由退出钩子恢复服务和文件。临时脚本未纳入产品。未读取或留存用户密钥内容。

1. 首轮通过主域和别名系统解析、托管块更新、手工确认和删除。后审发现行内示例可能被误删及部分失败丢失清理责任，修改 Go 标记匹配、Rust 清理状态和默认设置，扩展第二轮。
2. 第二轮加入绑定与非绑定数据根、实际全文替换及还原、IPv4 模式、外部 .test 冲突和保留活动站点退出。退出报 hostsChanged，原因是手工 sync 的旧清理快照先于最新自动发布执行。恢复比对通过。
3. 改为先排空在途手工提交，再由 Helper 清理自动块，最后核对手工块。同一组扩展断言全部通过，1 项测试 1.24 秒。系统回读摘要如下，原四个文件分别是 hosts、resolver/test、policy.json、Helper。另查 launchctl 为 running，没有遗留临时规则。没有验证全部 ACL 和正式签名安装界面。

```text
system resolver: primary + alias OK
default hosts, DNS only and unrelated root isolation OK
automatic rename and original hosts block OK
manual confirmation + consumed ticket OK
remove and stop OK
foreign .test preserved and independent hosts publication OK
IPv4 only and active cleanup after partial success OK
test live_site_network ... ok
admin 0 restored matches True
```

真实解析通过系统地址查询，主域和别名均返回回环地址。改动的是别名。IPv6 关闭后预览和磁盘均无对应 ::1。外部 .test 冲突时保留原规则且独立写入 hosts。实际执行全文替换、回写及同内容 sync，票据不可复用。回归后对偏好落盘失败增加进程内生效值和专项测试，安装脚本增加包签名和协议校验。这两项增量未用管理员弹窗复跑。

## 测试与实窗

- helper-go 的 `go test ./...`、`go test -race . -run TestSite`、`go vet ./...` 通过。race 链接有 LC_DYSYMTAB 警告。覆盖 UDP/TCP、端口占用、外来和被修改的 resolver、重复同步刷新次数、注释标记、BOM、CRLF、手工比较和独立改动保留。
- `cargo test --locked --offline -p flyenv-hosts` 的 36 项通过，新增偏好失败测试首次因 macOS /var 路径非规范被拒绝，测试根改为 canonicalize 后定向复测通过。另用 links::tests -- --include-ignored 运行三项，Vision 解码 240/300 像素 PNG 得到完整 URL。writer:: 定向 11 项通过，平台 Helper 2 项、Pure-FTPd Helper 5 项通过。未启动真实 FTP。
- `python3 scripts/check-wire.py --write --self-test` 验证 82 个 DTO/枚举及 618 个模块方法。三个相关 crate 的 clippy --all-targets --no-deps -- -D warnings 通过。ohmyrust audit --cwd crates/modules/hosts 为 0 错误、5 警告。
- `scripts/test-archive-macos.py` 在私有 ad hoc 测试包和真实本地插件 worker 上通过，归档从 helper-go 编译并验证签名、协议 51、解包和失败保留旧包。未使用 Developer ID 或发布。
- TypeScript 检查通过。逐个运行 `nsh test tests/ui/Site{Dns,Editor,Rows}.test.tsx --target macos`，共 4 项 AppKit 隔离交互通过。真实脚本在 tests/ui，私有根未绑定 Helper。[DNS](dns.png)、[站点](dns-list.png)、[编辑](dns-editor.png)、[二维码](dns-qr.png) 来自 verify-site-dns.py。verify-system-hosts.py 只读测试首次与授权系统写入重叠，隔离复测文件身份、内容、时间保持。verify-tomcat-sites.py 通过 Tomcat 9.0.120 的 JSP、排序、删除和[链接二维码](tomcat-site-qr.png)。
- verify-host-sites.py 使用 Homebrew nginx、httpd、openssl。热重编中断后冻结进程复测；最终布局更新后 HTTP 62869/62870、TLS 62871、Apache 62872/62873 全部通过，同根、稳定 ID、取消删除、确认删除、退出回收有效。verify-original-renderer.py --views apache-hosts 使用同批数据。对照[原版列表](original-apache-host-sites.png)、[原生列表](apache-host-sites.png)、[原版编辑](original-apache-host-edit.png)、[原版端口](original-apache-host-ports.png)、[原生编辑](apache-host-edit.png)。工具栏、端口和字段分组仍有差异。

## 增量检查

修正偏好测试的临时根后，`cargo test --locked --offline -p flyenv-hosts -- --include-ignored` 完整执行 38 项通过。开发构建以本机实际编译二进制摘要执行 `cargo test -p flyenv-platform elevation`，覆盖正确文件、空摘要和内容变化。开发安装的 UI 授权入口未另行启动。归档测试使用自建最小 app 夹具。

第三轮后审发现大写摘要在暂存比对阶段可能被拒绝。Rust 现向校验脚本传入规范小写，使用大写编译期摘要与正确文件复测通过。空站点释放监听与残留监听的反例已加入 SiteDnsProbe，`nsh test tests/ui/SiteDns.test.tsx --target macos` 两项通过。

`python3 scripts/check-architecture.py`、单独运行的 --runtime、--self-test 均通过。迁移门禁增加仓库内 Go 实现路径，排除 _test.go、testdata 及其他目录。原 51 项门禁单测与新增路径反例均通过。全局 check-migration.py 在已有工作区报告 ConfigActionsReview 探针变更，暂存文件独立副本报告 module.caddy/core.entry 缺少 init 效果。两者均未改写其他模块的证据。--target module.hosts --self-test 报目标验收索引缺失，在进入自测前退出。--plan module.hosts 的九项计划和行为均已登记，八项存量行为尚缺双向来源记录。

## 首站消费者复验

在实现提交 0f5c09f961ec6c1c53b4dc3e77f95718f921fc0a 上，`python3 tests/ui/verify-caddy-first-site.py --caddy "$HOME/Library/PhpWebStudy/env/caddy/caddy"` 从站点页新增 chosen.test，真实 Caddy 2.11.2 在 63268 端口返回 HTTP 200，退出释放端口。增加 --conflict 后，首次业务断言通过但热重编使冻结条件失败。停止并行变更后单独重跑，保存冲突仍保留站点，释放冲突端口后编辑不会自动启动。两步均通过，无热重编。

`cargo test --locked --offline -p flyenv-application --test caddy_sites_tls -- --ignored` 通过，8.80 秒。FLYENV_TEST_CADDY_BINS 指向本机 2.11.2 和 2.9.1，FLYENV_TEST_FRANKENPHP_BINS 为 1.12.2 和 1.10.1，FLYENV_TEST_OPENSSL 为 Homebrew OpenSSL。仅核对站点消费者和证书回归。

另用有 Git 历史的干净 worktree 验证本地提交。初次检查因站点和组合入口变化要求复核 caddy.consumers。独立审查已结合首站复验更新该项，检查继续到 module.clickhouse/CH1，因共享的 src/app/Composition.ts 摘要变更要求新后审。仅变更站点入口的许可证回调，未调整 ClickHouse 业务，未在本次站点任务中签署其他模块的验收。实际工作区另有上述公共探针变动。
