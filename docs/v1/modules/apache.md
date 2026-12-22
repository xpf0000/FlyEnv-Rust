# Apache macOS V1 · NOW

PARTIAL，module.apache，macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 df29e2b25d0481148e32dc099b4e7dd8e2011489。生产提交 319b3221 → aaed41f8 → 6dbbdd86 → 1bdcc116。验收使用 App.tsx 开发宿主和隔离根，按[实测记录](../evidence/macos/apache-delta/README.md)各段提交取证，尚无整体冻结通过产物。

Web Server → Apache 使用原版 md5(bin) 对应的主配置和默认副本、回环高端口 127.0.0.1:18089 和共用访问、错误日志。保存前检查修订与语法。服务监管按代次确认 PID 和 HTTP，切换失败保留或恢复原服务，退出回收。包任务由公共终端管理，离页保留会话，结束刷新。Host 按站点 ID 生成虚拟主机与反代。旧配置须明确选择并确认，仅合并根级五项，保留当前 Listen 和 LogLevel。

[行为记录](../migration/apache.json)共 7 项，CLOSED 整项沿用 0，DELTA 4，NEW 3。沿用[原服务](../evidence/macos/apache-service.md)和[站点](../evidence/macos/apache-host-sites.md)中未变的局部证据。apache.foreground-service 和 apache.logs 已 VERIFIED，其余 5 项 IN_PROGRESS。42 条断言中 PASSED 30、FAILED 1、NOT_RUN 11。[前审](../reviews/apache-delta-pre.md) · [后审](../reviews/apache-delta-post.md) · [公共探针](../evidence/macos/module.apache-probes.json)

2026-12-23 按用户要求替换 acc0ffc4 的自制模板。首次启动才按 httpd -V 的 SERVER_CONFIG_FILE 读取安装配置全文，按原版 #resetConf 局部替换，普通旧主不补默认。两套安装四份文件均与原版逐字节一致。SHA-256 历史改稿单独保留。恢复时重新读取 .default.conf 入草稿，显式保存才写盘。受管服务仍隔离外部指令。见[实测](../evidence/macos/apache-delta/README.md)。

## 未闭合工作

以下工作均由主 Agent 负责。先运行 python3 scripts/check-migration.py --plan module.apache 查当前适用条件。已有通过项按影响复用。

- apache.config 的 panels.import 失败。面板返回后对话框可能已自动确认，AX 也曾未定位临时文件。files.collision、finder 未验。补重名与 Finder 实窗。
- apache.entry 的 empty.disabled、dark.ime 未验。基于 tests/ui/verify-apache-delta.py 的 frames 增加空扫描和中文深色输入场景。
- apache.packages 的 packages.partial、packages.trust、upgrade.preview、terminal.session、versions.change 未验齐。以 cargo test --locked -p flyenv-application --test apache_packages 为入口补失败分支。系统命令已装卸本次 MacPorts apache2，应用内变更仅验夹具。未获新的变更授权前不再操作系统包。
- apache.proxy 的 https.upstream 只有渲染证据。为 apache_service 的 apache_site_proxy 增加真实上游证书正反例，再以 FLYENV_TEST_APACHE_BINS=/opt/homebrew/bin/httpd:/usr/sbin/httpd cargo test --locked -p flyenv-application --test apache_service apache_site_proxy -- --ignored --nocapture 取证。
- apache.consumers 的 AI.port 未验。扩展 tests/ui/verify-apache-consumers.py 覆盖 AH00072 建议与取消，只使用受控监听者，不终止其他进程。

严格目标门禁缺完整验收索引，库存保留 IN_PROGRESS。nsh check 仍报 Neo4j/Module.tsx:76，ohmyrust audit 报 387 项，含 Apache。未迁移其他目标。

## 唯一集成下一步

先给 panels 增加可观测的同步握手，确保取消响应器就绪后才允许选择器返回，分别断言取消与确认的草稿、源文件和保存文件字节。修改后仅运行 python3 tests/ui/verify-apache-delta.py panels "$(mktemp -d)"，不原样重试旧脚本。
