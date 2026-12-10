# Nginx 与 Redis 的系统包只读目录

在 macOS arm64 的临时应用数据根，使用已注册的 Nginx 和 Redis 查询 `packageManagers`、`packageCatalog`。每次查询前后比较模块服务状态。命令为 `FLYENV_ARCH_REDIS=1 cargo test --locked -p flyenv-application --test package_catalog -- --include-ignored --nocapture`，三个测试通过，包括损坏 Homebrew 时仍可选择可用的 MacPorts 和按需查看 Homebrew 错误。无效 source 和未注册模块的请求被拒绝。

| 模块 | 管理器 | 查询到的目录版本 | 本机安装和激活状态 |
| --- | --- | --- | --- |
| Nginx | Homebrew | nginx 1.31.10 | 1.27.5，已链接 |
| Nginx | MacPorts | nginx 1.28.0 | 未安装 |
| Redis | Homebrew | redis 8.12.1、redis@6.2 6.2.18、redis@8.2 8.2.12 | 主配方 8.6.0 已链接，另两个配方未安装；redis@8.12 是基础包别名 |
| Redis | MacPorts | redis 7.4.2 | 7.2.1_0 已安装、未激活 |

以上数值为本次本机包目录快照。MacPorts 同时提示索引超过两周未更新，应用保留管理器的警告。查询以结构化的模块声明、来源和受限命令参数执行。Homebrew 禁用自动更新与分析，MacPorts 只使用 search 和 installed。Windows 和 Linux 的系统包实际运行未验。界面缓存、恢复、复制和错误由 UI 工作包另验。
