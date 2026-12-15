# MkCert macOS 验证

macOS 15.0.1 arm64，基于 FlyEnv c39c72d。[固定 Vue 实拍](original/mkcert/VISUAL.md)、[隔离运行原版 4 条断言](original/mkcert/README.md)、[独立前审](../../reviews/mkcert-pre.md)、[后审与修订](../../reviews/mkcert-post.md)。

## 真实二进制和终端

使用 FiloSottile/mkcert v1.4.4 的 darwin-arm64 文件，SHA256 为 c8af0df44bce04359794dad8ea28d750437411d632748049d08644ffb66a60c6。摘要是下载完整性基线。未修改系统信任。

- 不设置 FLYENV_MKCERT_BINARY，运行 `cargo test --offline --locked -p flyenv-mkcert --lib releases::tests::official_install_and_uninstall -- --ignored --nocapture`。目录返回一项，首次下载 5,174,450 字节，安装与卸载通过，14.03 秒。Cargo 离线仅针对依赖，测试自身访问原版目录和官方发行资产。
- `MKCERT_TEST_BIN="$BIN" FLYENV_MKCERT_BINARY="$BIN" cargo test --offline --locked -p flyenv-mkcert --lib -- --include-ignored --nocapture` 通过 10 项。真实官方缓存包网络传输 0 字节。私有 CAROOT 运行三条命令，包含无效域名，实际签发前后两项成功。旧文件类型、根证书保留、同内容换 inode、双路径提交回滚和终端取消均有定向断言。安装 CA 的任务生命周期用临时脚本记录调用，未对真实 mkcert 发出安装信任请求。
- `cargo test --offline --locked -p flyenv-application --lib composition::mkcert` 验证保留外部 AutoSSL、别名、路径和 id 变化。flyenv-hosts 的 editing_a_legacy_record_preserves_unrelated_site_and_nested_fields、named_sites_can_share_a_root_and_keep_identity_through_a_rename_and_removal 各通过一项。

## 正常窗口

`MKCERT_TEST_BIN="$BIN" python3 -B tests/ui/verify-mkcert.py --screenshots-dir OUTPUT`。使用临时 HOME、CAROOT 和两个官方副本。首次界面请求 OneEnv 失败，窗口显示错误与重试。复测使用真实目录中已核实的 1.4.4 写入隔离缓存。测试选择器将绝对路径识别为正则的问题已修复。

- 英文浅色 1200×800 和中文深色 900×800。站点含未启用 HTTPS、别名和独立路径。第一站成功，第二站因目标为符号链接失败，目标原文未改。确认前 host.json 逐字节未变。确认后验证成功项 HTTPS、保存路径、端口及单站重试不改另一站。重开检查持久化。OpenSSL 检查证书、域名去重、密钥匹配及私钥权限。
- 中文 800×800 在列表读取后删除一项，批量仍生成另一项且不恢复已删除站点。签发完成后用同内容的新文件替换私钥，确认显示 HTTPS 错误，站点保持未开启。
- 截图由 NSH 后台窗口在进程内生成，未进行物理屏幕像素认证。真实 Finder、系统信任、Homebrew 安装与 MCP 仍待验。Intel 未在实机运行。

## 工程检查

桥接 `python3 scripts/check-wire.py --write --self-test` 匹配 63 个 DTO 或枚举、297 个方法。架构 --runtime、--self-test、TypeScript 和 flyenv-mkcert Clippy -D warnings 通过。ohmyrust doctor、deps 退出 0。audit 仍退出 2，新包修正静态正则 unwrap 与布尔参数后余一条 task.rs 克隆次数警告，涉及留存重试结果。工作区 strict gate 有既有静态、格式和依赖问题，发现内含无过滤 cargo test 后在编译阶段中断该子进程。完整质量门未通过，留给集成验收。

## 对照图与断线

[英文证书页](mkcert/en-certs.png)、[中文证书页](mkcert/zh-CN-certs.png)、[下拉完整路径](mkcert/zh-CN-options.png)、[真实终端](mkcert/en-confirm.png)、[部分失败](mkcert/zh-CN-results.png)、[单项重试](mkcert/en-retry.png)、[最小宽度](mkcert/zh-CN-minimum.png)、[确认前置换](mkcert/zh-CN-changed-key.png)、[空态](mkcert/zh-CN-empty.png)。存档图最长边缩到 1200 像素，原始双语窗口各按 2× 拍摄。

`nsh test tests/ui/MkCertTask.test.tsx --target macos` 通过 2 项。初次测试宿主无法加载原生桥，改为由模块入口提供原生终端通道，单测使用隔离通道。准备期间取消只丢弃票据，连续两次回包丢失后可凭原票据取消，未再次启动。更改后再次执行完整双语窗口脚本通过。
