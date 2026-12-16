# Pure-FTPd · macOS arm64

2026-12-16。对照 [原版 Vue](original/ftp/README.md)、[迁移范围](../../modules/ftp.md)、[前审](../../reviews/ftp-pre.md) 和 [后审](../../reviews/ftp-post.md)。

| 入口 | 英文 1200 浅色 | 中文 900 深色 |
| --- | --- | --- |
| 版本与账户 | [服务](pure-ftpd/en-accounts.png) | [服务](pure-ftpd/zh-accounts.png) |
| 表单 | [添加](pure-ftpd/en-add.png) [重复](pure-ftpd/en-duplicate.png) [编辑](pure-ftpd/en-edit.png) | [添加](pure-ftpd/zh-add.png) [重复](pure-ftpd/zh-duplicate.png) [编辑](pure-ftpd/zh-edit.png) |
| 软件包 | [Homebrew](pure-ftpd/en-brew.png) [MacPorts](pure-ftpd/en-port.png) | [Homebrew](pure-ftpd/zh-brew.png) [MacPorts](pure-ftpd/zh-port.png) |
| 模板 | [配置](pure-ftpd/en-config.png) | [配置](pure-ftpd/zh-config.png) |

- `python3 -B tests/ui/verify-pure-ftpd.py --screenshots-dir OUTPUT`。临时 HOME 和假账户，真实 Homebrew 安装 1.0.52。核实表单校验、取消不改账户、默认模板与当前配置一致、选择器、两个包管理器的真实目录行、无静态包。MacPorts 提示本地索引旧，未更新。未启停或修改软件包。
- `FLYENV_PURE_FTPD_BIN=/opt/homebrew/Cellar/pure-ftpd/1.0.52/sbin/pure-ftpd cargo test --offline --locked -p flyenv-pure-ftpd --lib -- --include-ignored` 18 项通过。有实际 pure-pw 临时文件增改删、回滚、安装目录、文件大小及类型、缓存失效、状态与退出重试、私有 Unix 模拟端的签名顺序与错误处理。未接触真实账户、系统 Helper 或系统服务。Clippy、tsc、架构检查和桥接自检通过，匹配 63 类型和 351 方法。
- 本次验证不涵盖真实授权、签名应用启动 Helper、launchd 操作、外部 FTP 客户端。线上刷新失败时本地写入已提交，后续需在授权隔离环境复核。
