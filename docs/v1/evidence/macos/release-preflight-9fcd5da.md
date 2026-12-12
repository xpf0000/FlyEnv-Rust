# macOS arm64 日志清空回归包 9fcd5da

2026-12-12 从 Git 树 `7d1dff57b047069cc1977934bfcb9015625a997e` 的干净归档构建。提交 `9fcd5da3576c06b60ab926d7615494c51c6f0b82` 的树与构建输入一致。环境为 macOS 15.0.1 arm64、NSH 0.8.1 和 Rust 1.100.1。`nsh check` 及打包通过，三个锁文件与输入逐字相同。构建继续记录三个 `@font-face` 跳过警告。

| 项目 | 实测 |
| --- | --- |
| ZIP | `dist/v1-preflight-macos-9fcd5da/FlyEnv-Native-PoC-macOS-arm64.zip`，21,740,839 字节，SHA-256 `20706e4b80db4cf927dadc354facc8d79075aa3c9c4bd3b86b4e4abfdb94bc38`，621 个许可证文件，校验和及 CRC 通过。 |
| 应用 | 解包的 arm64 可执行文件为 44,328,464 字节，SHA-256 `56191db22ee83f9b9a28c087eeb1abf8106b2b8f037eba4bc4235dd652ad3e54`。本地 ad hoc 签名通过 `codesign --verify --deep --strict`。 |
| Nginx | PID 71867 在回环 62485 返回实际 HTTP 200 和 404。访问日志、错误日志分别验证取消、清空、只读失败恢复及清空后继续写入。打开确认后，测试用 `SIGUSR1` 让该 PID 重新打开已轮转的访问日志。旧确认提交后，新旧日志与另一标签的错误日志均保持原字节。重新查看并确认后仅清空当前访问日志，原 PID 继续响应。应用两次正常退出，保留所选版本和配置。原生方向键切换两个日志标签，实际配置导入及显式保存通过。 |
| Redis | 7.2.1 和 8.6.0 分别在回环 62560 和 62561 写入私有 RDB，重开后取回。7.2.1 验证取消、确认、清空后 `SAVE` 追加、轮转后原确认显示具体错误。新旧日志原字节、同一 Redis 进程和私有数据得到保留。实际状态栏 Modern 面板在主窗隐藏时停止、重启 Redis，并按组准确控制 8.6.0。两版在退出后释放。 |

```sh
nsh check
nsh package --target macos --arch arm64 -o "$package_dir"
python3 scripts/archive-macos.py --dist "$package_dir"
unzip -tq "$package_dir/FlyEnv-Native-PoC-macOS-arm64.zip"
codesign --verify --deep --strict "$app"
python3 tests/ui/verify-packaged-nginx.py --app "$app" --nginx /opt/homebrew/bin/nginx \
  --check-log-rotation --check-config-import --check-tab-keyboard \
  --check-folder-cancel --check-scan-folders --check-config-panels --check-config-export \
  --check-app-log-reveal --check-window-drag --check-package-sources
python3 tests/ui/verify-packaged-redis.py --app "$app" \
  --redis-server "$private_redis_7" /opt/homebrew/bin/redis-server \
  --redis-cli /opt/homebrew/bin/redis-cli --check-log-rotation --check-tray modern
```

旧包 `eae1a62` 上两条轮转断言均失败，因为原确认截断了替换文件。同一断言在 `9fcd5da` 解包后通过。两次使用本机 Homebrew 已有的 Nginx 和 Redis 8，Redis 7 取自本机已有的 MacPorts 归档并解到本轮临时目录。两个实测脚本退出码均为 0，测试目录随进程清理。[失败与修正](../../modules/log-reader.md#清空确认期间的日志轮转)

同一 ZIP 第二次解包，在回环 62857 复跑 Nginx 日志操作及公共入口。原生目录面板两次取消、添加和替换后重开，Finder 选中应用日志、配置及两个 Nginx 日志，原生导入和导出的取消、保留及覆盖均通过。实际 Homebrew 和 MacPorts 目录分别显示 nginx 1.31.11、1.28.0，取消操作后所选版本和已装包记录一致。MacPorts 报告本机索引距上次更新超过两周。综合脚本退出码 0。

干净归档的 release `cargo test --release --locked -p flyenv-application --test wire` 通过。工作区 `cargo test --locked --workspace` 退出 0，含默认的日志轮转、文件身份、UTF-8 和大日志回归。`scripts/check-wire.py --self-test` 通过 39 个类型、102 个模块方法和协议漂移负例，`scripts/check-architecture.py --runtime`、架构自检与迁移清单自检均通过。已清理本轮生成的约 4.1 GiB Cargo 缓存，保留 ZIP 和复跑证据。

锁定工作区 `ohmyrust audit` 在两个干净 Git 输入上均报告 89 个错误和 23 个警告，300 个文件中的发现逐项一致。独立后审已复核签名、哈希和轮转原生回归记录。最终 V1 全范围验收仍待完成。[定向独立后审](../../reviews/log-file-actions-9fcd5da-post.md) · [较广的包内预检](release-preflight-eae1a62.md)
