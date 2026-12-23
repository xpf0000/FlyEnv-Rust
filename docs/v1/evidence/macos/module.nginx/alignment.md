# Nginx 旧数据目录、默认配置及日志复核

2026-12-23，macOS arm64。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 增量起点 8ef3104956de04a10c6f2df6b0246e9233173885，复核源码 32d035ebe0370face1414856ffc57484fce55f24。[独立前审](../../../reviews/nginx-config-log-delta.md)记录起点改动与待验项。本页取代旧记录中关于 Nginx 仅用独立前缀、首次初始化后不再检查主文件及不引用全局站点的描述。

## 数据边界

用户明确要求“需要使用旧版的数据文件夹, 否则旧版用户的数据,已经下载的模块版本都不能用了.”，并确认“数据文件夹路径需要看下旧版怎么处理的.这个是全局的.”

- 原版 ServerManager.initServerDir 调用 RunPath.ts 和 ServerPath.ts。平台层按非空 FLYENV_DATA_ROOT、已存在的 ~/Library/PhpWebStudy、~/Library/FlyEnv 选择一个根，进程内固定。公共版本发现与正常 Nginx 窗口共享此选择。旧版二进制、缓存、工作目录分别位于 app、server/cache、server/nginx。未对其他服务进行数据接管。
- 注册入口、配置、日志、服务、MCP 元数据沿用同一前缀。静态页采用后端 packageRoot，旧版普通文件与有凭据的安装分开判断。只读旧版本不会被自动补发卸载凭据。旧 PoC 的 packages 继续可扫描，正式静态页只管理当前目录的安装。命令别名、偏好、锁和后台传输生命周期沿用 Rust 持有者。临时目录回收限定在独占的私有 packages。
- 显式 FLYENV_POC_HOME 和嵌入式测试上下文隔离工作文件。真实用户数据未用于启动、写入、清空、删除等验证。没有申请提权。原版与新版不协调跨进程写入，避免同时操作同一服务或编辑同一文件。
- NginxConf.ts 的初始化时机是缺少 nginx.conf。渲染压缩包原始模板时替换前缀与 vhost 路径，路径含空格时引用，保留不创建 root worker 的约束。既有辅助文件和手改副本不覆盖。主文件存在但默认副本缺失时恢复禁用。配置页面重挂时更新干净文件，脏草稿沿用原编辑会话。
- Logs.vue 固定使用 common/logs。沿用 Rust 有界增量读取与文件身份保护，首次最多读取末尾 64 KiB，窗口保留最近 192 Ki 个 JS 字符单元。与旧版全量读取及失败后的特权重读有差异。空文件显示空白，缺失显示 No Logs。启动失败保留原错误，不备份 root 日志。

## 复现与实窗

修复前，在临时 HOME 放置含错误日志的 PhpWebStudy、并存 FlyEnv 以及空日志的 PoC。App.tsx 的错误页实际显示 No Logs。修复后，配置及日志取自旧目录。测试曾在启动动作后提前查询尚未挂载的停止按钮，已改为等待对应行进入可停止状态。

[配置重进](legacy-config.png) · [访问日志](legacy-access.png) · [错误日志](legacy-error.png)。与原版窗口的外框、编辑器和操作栏对照沿用[前次同状态验证](final.md)。本次截图为临时旧目录驱动的正式 Rust 窗口，未使用用户真实日志。

## 本轮实测

macOS 15.0.1 arm64，Nginx 1.27.5。使用 rustup stable 和本地 NSH。下列均退出 0。

- `python3 -B tests/ui/verify-nginx-legacy.py OUTPUT --catalog`。在临时 HOME 的两个候选根放不同安装，另放卸载隔离副本。点击原版目录内的真实可执行文件启动。访问日志起初为空，访问临时站点后磁盘与窗口均有 404，错误页同时保留原日志和对应请求。停止后 PID 消失。在线静态表显示 Unmanaged，未写入安装凭据。
- `python3 -B tests/ui/verify-nginx-assets.py`、`verify-nginx-default.py`、`verify-nginx-log-errors.py`。固定 zip 中 common/conf/nginx.conf 与 nginx.conf.in 的 SHA-256 同为 c136a749edb71e018b8eb7629a81f7c508bbac5f8453228932335eea646b41c1。核对 14 个辅助文件、恢复、外链、缺失禁用、只读清空失败、重试与卸载后停止监听。
- `cargo test --locked -p flyenv-nginx -p flyenv-platform`（含 `cargo test --locked -p flyenv-nginx --test factory`）。覆盖全局路径优先级、覆盖根、手改文件、原版 user 首行精确匹配、删除主文件后重开、共享 app 和 server/cache、缓存和目录被替换。私有运行与原版用户目录均未作为清扫对象。
- `cargo test --locked -p flyenv-application --test workflow -- --include-ignored --skip live_install --skip services_and_terminal --test-threads=1`。首次 9 过 1 失败，旧测试仍预期重开后缺文件。现区分运行中删除时报告 missing 和重新初始化恢复后与默认副本一致，复测 10 项通过。本组未重跑在线下载与跨 Redis 终端组合。另以本机 nginx 设置 FLYENV_TEST_NGINX 执行 `cargo test --locked -p flyenv-application --test host_sites generated_site_certificate -- --ignored`，证书与站点复测通过。
- `cargo test --locked -p flyenv-application --lib composition::mcp::context` 通过 7 项。运行 `python3 scripts/check-wire.py --write --self-test` 匹配 82 项 DTO 或枚举、607 个方法。运行 `python3 scripts/check-architecture.py` 及单独的 --runtime、--self-test。运行 `nsh check`、`cargo clippy --locked -p flyenv-nginx -p flyenv-platform --all-targets -- -D warnings`、改动 Rust 文件的 rustfmt --check 和 `ohmyrust audit --cwd "$PWD" --json`。审计 955 文件，0 错误、0 豁免、212 警告。

## 增量双向断言

PARITY module.nginx nginx.goal.read-log nginx.goal.read-log.forward 32d035ebe0370face1414856ffc57484fce55f24 旧版错误日志首行可见，真实请求 flyenv-missing-779 的 404 及文件打开失败分属访问和错误日志。
PARITY module.nginx nginx.goal.read-log nginx.goal.read-log.reverse 32d035ebe0370face1414856ffc57484fce55f24 旧 PoC 文件仍保留原文，未选择的 FlyEnv 根未生成 server，访问日志初始空文件可刷新。
PARITY module.nginx nginx.goal.clear-log nginx.goal.clear-log.forward 32d035ebe0370face1414856ffc57484fce55f24 显式覆盖根里的旧错误日志读到 legacy error，按游标身份清空后原文件长度为零。
PARITY module.nginx nginx.goal.clear-log nginx.goal.clear-log.reverse 32d035ebe0370face1414856ffc57484fce55f24 未创建的访问日志回报不存在，清空错误日志未触及未选根。
PARITY module.nginx nginx.goal.template nginx.goal.template.forward 32d035ebe0370face1414856ffc57484fce55f24 固定原版 zip 的 14 个辅助文件逐字节一致，主副本仅移除 root worker 指令并替换两个路径。
PARITY module.nginx nginx.goal.template nginx.goal.template.reverse 32d035ebe0370face1414856ffc57484fce55f24 替换默认副本为链接后恢复失败，编辑器仍保留原值，主文件未改变。
PARITY module.nginx nginx.goal.install nginx.goal.install.forward 32d035ebe0370face1414856ffc57484fce55f24 受管文件发布到共享 app 后可查询，缓存位置与原版一致。
PARITY module.nginx nginx.goal.install nginx.goal.install.reverse 32d035ebe0370face1414856ffc57484fce55f24 替换 app 为外链或另一真实目录均未通过目录身份检查，缺失可执行文件的归档不发布。
PARITY module.nginx nginx.goal.cache-hit nginx.goal.cache-hit.forward 32d035ebe0370face1414856ffc57484fce55f24 使用 server/cache 中有效 tar.xz 离线发布到 app/nginx-1.28.0，保留同版本缓存。
PARITY module.nginx nginx.goal.cache-hit nginx.goal.cache-hit.reverse 32d035ebe0370face1414856ffc57484fce55f24 server 换为外链时返回 ownership，外部目录未生成 cache。
PARITY module.nginx nginx.goal.scan nginx.goal.scan.forward 32d035ebe0370face1414856ffc57484fce55f24 两个默认根并存时，服务页发现 PhpWebStudy/app 下的旧版二进制并成功启动。
PARITY module.nginx nginx.goal.scan nginx.goal.scan.reverse 32d035ebe0370face1414856ffc57484fce55f24 另一个根与共享 app 下卸载隔离目录的可执行文件未出现在服务行，原文件仍在。
PARITY module.nginx nginx.goal.spawn nginx.goal.spawn.forward 32d035ebe0370face1414856ffc57484fce55f24 实际启动检查普通用户、五类临时目录、无隐式监听，服务停止后可重复启动。
PARITY module.nginx nginx.goal.spawn nginx.goal.spawn.reverse 32d035ebe0370face1414856ffc57484fce55f24 有在用 PID 时返回 inUse，配置字节、PID 原文未变，未创建 access.log。
PARITY module.nginx nginx.goal.default-file nginx.goal.default-file.forward 32d035ebe0370face1414856ffc57484fce55f24 显式覆盖根包含中文及空格，主文件和默认副本相同，重新打开已初始化目录可补回缺失主文件。
PARITY module.nginx nginx.goal.default-file nginx.goal.default-file.reverse 32d035ebe0370face1414856ffc57484fce55f24 主文件存在时保留编辑内容，主文件缺失时不覆盖单独修改的默认副本。
PARITY module.nginx nginx.goal.restore nginx.goal.restore.forward 32d035ebe0370face1414856ffc57484fce55f24 配置主文件 143，读取旧版默认副本后草稿为 147，切换日志页并返回仍保留 147。
PARITY module.nginx nginx.goal.restore nginx.goal.restore.reverse 32d035ebe0370face1414856ffc57484fce55f24 确认重载回到 143，切走后外部改为 151，重进干净文档读到 151。
PARITY module.nginx nginx.goal.sites nginx.goal.sites.forward 32d035ebe0370face1414856ffc57484fce55f24 旧版 server/vhost/nginx 下回环站点被真实进程加载，产生请求对应的双日志。
PARITY module.nginx nginx.goal.sites nginx.goal.sites.reverse 32d035ebe0370face1414856ffc57484fce55f24 旧版主配置保留本地监听站点引用，未向另一候选数据根写入站点文件。
