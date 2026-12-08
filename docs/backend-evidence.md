# Nginx 后端验证记录

2026-12-08 在 macOS arm64、Rust 1.100.1 下执行。每个集成测试均创建独占临时前缀，HTTP 端口由系统选择。既有 FlyEnv 和 Homebrew 包只参与扫描或作为可执行文件运行，PID、配置、临时文件和日志均位于测试目录。

## Gate 2 · 服务

`crates/nginx/src/scan.rs` 扫描可执行文件，以 `nginx -v` 核验版本。实测找到历史 FlyEnv 目录中的 1.28.0、1.27.4 和 Homebrew Cellar 的 1.27.5。`service.rs` 用选中的规范路径执行 `nginx -t`，再以前台 master 启动进程；Unix 使用固定参数脚本监督自己的子进程，宿主管道关闭后发送 QUIT。状态查询通过等待子进程核验存活，启动完成还要求前缀内出现 master PID。

`service_uses_its_own_process_http_logs_and_conflict_errors` 在环回端口访问真实 Nginx 并得到 200，确认访问日志含 GET /flyenv-evidence。重启时 master PID 改变；从测试进程向该 master 发 TERM 后，状态变为 error。占用 TCP 端口后，启动返回 code=portInUse，含实际的 bind() 和 Address already in use 诊断；释放端口后重新启动成功。停止后 TCP 连接被拒绝。配置包含未知指令导致预检失败。无需管理员权限。

PoC 独立处理生命周期，未迁移原版全局 Helper、低端口提权和接管旧服务规则。对一个单独启动的测试宿主发送 SIGKILL 后，真实 Nginx 监听端口关闭，同时无关监听保持可访问。Windows 的服务停止和 PID 规则仍需真机验证。

## Gate 3 · 下载与安装

`crates/nginx/src/download.rs` 调用 FlyEnv 相同的版本接口，以实际流量产生计数、百分比及采样速度。`archive.rs` 只接受目录和常规文件，拒绝越界及重复路径，限制总包体、解压大小与条目数。暂存目录与目标目录在同一文件系统，安装前核验二进制版本，以 rename 发布；卸载要求确认、归属标记以及进程已经停止。GitHub 有 SHA-256 时逐字节核对；Windows 官方 ZIP 要求使用可信的 nginx.org keyring 和 gpgv 验证 ASC。新的未知单独签名格式将返回错误。

`live_install_cancel_retry_serve_uninstall` 从当前 API 取到 1.28.0 和 1.27.4。使用 v1.3.0 release 的 nginx-1.28.0-macos-arm64.tar.xz，实测 1,825,696 字节。首次传输收到了 1,371 字节后取消，确认暂存目录为空，再次下载完整包并启动，检查真实 HTTP、access.log 和 error.log。运行中尝试卸载返回 running；停止并确认后移除了该临时安装。该发布的 GitHub asset digest 为空，未发现校验或签名附件，本机传输摘要为 `aa32d069d22999442c9afe68e6a9ec7f3594abde5c52adc273f0e58f6639aad7`。本地计算值用于记录收到的文件。

本地 HTTP 测试实际发送 chunked、404、长度不足和摘要不匹配的响应，确认未知长度的 total 与 percent 为 null，失败时不进入发布步骤。采用 zip 9.9.0；常规 DEFLATE ZIP 文件与目录的读写回归通过。归档测试覆盖绝对路径、父目录、Windows 路径、符号链接和重复文件。不主动填满用户磁盘；写入、sync、解包出错时均通过错误返回和暂存清理路径结束。真实 Homebrew 安装/卸载及 PTY 证据见终端报告。

## Gate 4 · 配置与日志

`crates/nginx/src/files.rs` 独立处理读取、保存和增量日志。保存前比对源字节 SHA-256 修订号，写同目录临时文件，保留权限，同步成功后原子替换。UTF-8、UTF-8 BOM、UTF-16LE/BE 和 CRLF/LF 可保留。无法识别的编码返回错误。进程外写入与最终 rename 之间仍存在文件系统未提供比较交换操作的短窗口；编辑器应在冲突时保留用户草稿。

集成测试实测 UTF-16LE 中文与 CRLF、权限 0640、只读文件拒绝保存、内部符号链接保留、外部链接拒绝、版本冲突、缺失文件、以及保存后 Nginx 预检与实际加载。日志使用文件身份、64 位偏移与边界摘要判断轮转/截断，每次上限 64 KiB。实测不到文件、UTF-8 拆字节追加、轮转、截断后迅速增长、清空，多个硬链接指向的日志拒绝截断，以及一个稀疏 100 MiB 文件仅加载尾部。一次 debug 读取含 JSON 序列化为 151 微秒，属于热缓存单次函数调用，不代表磁盘吞吐或 UI 帧率。

原生 Editor、中文输入法、快捷键、搜索及实时滚动的验收应使用桌面界面；后端测试覆盖文件读写和增量消息。

单独的 Release 测试向文件实际写入 128 MiB 文本日志并执行 sync，在同一 M1 Mac mini（Macmini9,1，8 GiB，macOS 15.0.1）进行 1 次预热与 31 次连续读取。每次读取 64 KiB 尾部，构建 JSON Value，最小/中位/P95/最大为 60/61/68/79 微秒。复现命令为 `cargo test -p flyenv-nginx --release --test workflow measures_bounded_read_of_large_log -- --nocapture`。

## 复现

从工作区根运行以下命令。真实网络测试会从只读公开源下载，随后删除本次临时安装。系统源需要已经存在 nginx 供扫描。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo fmt -p flyenv-nginx --check
cargo check -p flyenv-nginx
cargo clippy -p flyenv-nginx --all-targets -- -D warnings
cargo test -p flyenv-nginx -- --include-ignored --nocapture
ohmyrust audit --cwd crates/nginx --json
```

7 个单元测试和 7 个集成测试，包括 3 个需明确选入的本机/网络工作流。独立 crate 的 ohmyrust audit 报告 score 100、warnings 0、errors 0。工作区工具链 gate、前端联调、其他平台和安装包另见项目总报告。

## 本机终端摘录

以下为首次完整后端回归的输出节选，临时目录名省略。两个测试组在同一次开启 ignored 测试的运行中执行。

```text
test archive::tests::reads_regular_deflated_zip ... ok
test result: ok. 4 passed; 0 failed; 0 ignored
test abrupt_host_exit_releases_own_listener ... ok
test service_uses_its_own_process_http_logs_and_conflict_errors ... ok
cancel after 2742 actual bytes
transfer: state=installed bytes=1825696 total=1825696 percent=100
serving: pid=76691 state=running
test live_install_cancel_retry_serve_uninstall ... ok
test result: ok. 7 passed; 0 failed; 0 ignored
```

传输及服务两行提取了原 JSON 的相关字段。本次启动、停止和外部终止均作用于同一临时测试前缀；下载任务最终回收暂存目录。另一次 Release 性能测试的输出为 `128 MiB actual file, 64 KiB JSON tail, 31 warm samples µs: min=60 median=61 p95=68 max=79`。


## GitHub 匿名元数据限流复测

2026-12-08 14:17 UTC，REST 返回 HTTP 403，响应头为 `x-ratelimit-limit: 60`、`x-ratelimit-used: 60`、`x-ratelimit-remaining: 0`、`x-ratelimit-reset: 1796740520`。在配额恢复之前执行 `live_install_cancel_retry_serve_uninstall`，结果记录 `metadataSource=github-release-page`，先在 2,742 字节后取消，再以 1,825,696 字节完成下载，SHA-256 为 `aa32d069d22999442c9afe68e6a9ec7f3594abde5c52adc273f0e58f6639aad7`，安装后的 nginx PID 91255 实际提供 HTTP 并写入访问日志。

`crates/nginx/src/github.rs` 仅对 429、或带限流响应头的 403 切换到同一 GitHub 仓库和 tag 的 expanded_assets。两个渠道都检查独立校验与签名文件；页面路径、条目完整性、目标资产及所展示的 SHA-256 经核验后才允许发布。历史无摘要的 v1.2.0、v1.3.0 共八个资产使用一次性从官方资产测得、纳入版本控制的 SHA-256。它们是历史文件指纹，不是发布者签名。无已知指纹的新无摘要包等待 REST 配额恢复。Windows 的 nginx.org ASC 流程保持单独验证。对应页面为 [v1.2.0 附件清单](https://github.com/jingjingxyk/build-static-nginx/releases/expanded_assets/v1.2.0) 和 [v1.3.0 附件清单](https://github.com/jingjingxyk/build-static-nginx/releases/expanded_assets/v1.3.0)。

## 下载时 CPU

Release 单独运行 `cargo test -p flyenv-nginx --release --test workflow live_install_cancel_retry_serve_uninstall -- --ignored --nocapture --test-threads=1`。同机样本数 1，响应的 metadataSource 为 github-release-page。开始点为取消后再次调用 download 前，结束点为首次轮询到 installed。单调墙钟 2.783397 秒，进程 RUSAGE_SELF 的用户 CPU 增量 99.922 ms、内核 70.351 ms，合计 170.273 ms，占单个逻辑核平均 6.117%。这一段含元数据查询、网络和磁盘 I/O、SHA、解包、等待版本探测、发布与 45 ms 轮询；排除前置查询、首次取消、桌面渲染、后续服务启动及派生进程自身的 CPU。传输了 1,825,696 字节。
