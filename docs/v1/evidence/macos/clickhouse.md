# macOS ClickHouse 服务、版本、配置与 CH-UI

以下为首轮记录。未验项后续处置、固定版本目录与实际下载的区别见[增量验收](clickhouse/delta/README.md)。

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，macOS arm64。对照 [原版 Vue 实拍](original/clickhouse/README.md)、[迁移条目](../../modules/clickhouse.md)及[独立后审](../../reviews/clickhouse-post.md)。

```sh
python3 -B tests/ui/verify-clickhouse.py --clickhouse "$CLICKHOUSE_LTS" "$CLICKHOUSE_STABLE" \
  --release-archive "$CLICKHOUSE_ARM64_ASSET" --panel-archive "$CH_UI_ARM64_ASSET" --screenshots-dir "$OUTPUT"
FLYENV_TEST_CLICKHOUSE_LTS="$CLICKHOUSE_LTS" FLYENV_TEST_CLICKHOUSE_STABLE="$CLICKHOUSE_STABLE" \
  FLYENV_TEST_CH_UI_CACHE="$CH_UI_ARM64_ASSET" cargo test --locked -p flyenv-clickhouse --test live \
  two_clickhouses_share_private_documents_and_reopen -- --ignored --nocapture
cargo test --locked -p flyenv-clickhouse --test live \
  verified_release_is_published_and_removed_without_data -- --ignored --nocapture
```

- 官方 26.3.77.6-lts arm64 裸文件为 170,941,781 字节，SHA-256 `3e7aad1eb247b637646bc0ee7f1ea5e250942bd498319fd0f01f235255394738`。从原版目录选择，直接下载、校验、发现和删除用时 35.99 秒。另一轮从完整缓存发布并从仍运行的该发行版卸载，23.03 秒，归档传输 0 字节。伪造删除凭据被拒，进程继续运行。真实凭据按顺序停服、删除程序，保留配置、用户数据和发布缓存。
- 官方裸文件在首次运行 `--version` 时自解包。验证从私有副本进行，缓存保持下载时的字节，收据绑定验证完成的可执行文件身份。26.11.19.9-stable 的 arm64 文件 195,397,402 字节，SHA-256 `7c36ce4fa98d1496582ca36b202b48b077099f1d5852b1db2623afaa79ebea9d`。本次从现有预编译文件发现该版本，与 LTS 的私有运行、实际 HTTP/TCP 和 SQL 均通过。[LTS 官方发布](https://github.com/ClickHouse/ClickHouse/releases/tag/v26.3.77.6-lts) · [Stable 官方发布](https://github.com/ClickHouse/ClickHouse/releases/tag/v26.11.19.9-stable)
- 两个普通 AppKit 窗口从外部版本目录走实际选中、保存 `config.xml` 和 `users.xml`、启动、两路协议验证、写入 SQL 数据、切换到新版本、停止及关闭重开。26.3.77.6 写入 27，26.11.19.9 从相同私有数据根读回 27。占用候选端口及路径越界均保留原实例，关闭后两个端口释放。[运行](clickhouse/en-clickhouse-running.png) · [用户 XML](clickhouse/zh-clickhouse-users.png)
- 四标签、七列服务、[无安装进入 Static](clickhouse/en-clickhouse-empty-default.png)、[服务空表](clickhouse/en-clickhouse-empty-service.png)以及[实际安装勾选](clickhouse/en-clickhouse-static-installed.png)通过。XML 页按两个文件键更新原生编辑器。日志依序实测 `server`、`error`、`start-out`、`start-error`、`ch-ui-start-out`、`ch-ui-start-error`。[配置](clickhouse/en-clickhouse-config-initial.png) · [日志](clickhouse/zh-clickhouse-log.png)
- CH-UI v2.35.0 macOS arm64 文件的 SHA-256 为 `5e89fd020c744afd39f7ef6b6ad5ac060e6210f72412ac73d4bd88f504f33c6e`。默认 3488 被占时普通窗口显示错误，端口释放后在同一页重试成功。浏览器工具实见由应用打开的 `http://127.0.0.1:3488/`、标题 `CH-UI`。配套服务以 Desktop 模式绑定回环，登入 API 拒绝错误密码，正确的数据库用户建立有效会话。切换数据库后释放 3488。提交的伴随日志图使用缺失文件状态，一次性设置码留在测试运行的私有日志。[失败并重试](clickhouse/en-clickhouse-panel-retry.png) · [CH-UI Desktop 官方入口](https://github.com/caioricciuti/ch-ui/releases/tag/v2.35.0)

共享模板验证了任务取消、受管目录和身份校验。ClickHouse 专项的坏缓存/取消、中途启动失败恢复和旧数据副本待验。若预检通过后新进程仍在启动时出错，当前流程会报告失败并保留数据与配置。已有真实机器的 Homebrew/MacPorts 软件、系统权限、Intel Mac 和 W8 MCP 入口应继续联验。跨发行版的数据降级和恢复以目标发行版支持的备份方案为准。
