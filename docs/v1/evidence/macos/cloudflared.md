# Cloudflared 客户端 · macOS arm64

原版 c39c72d [对照](original/cloudflared/README.md)，[9 张原生状态](cloudflared/)。测试 home、缓存均隔离。

- FLYENV_CLOUDFLARED_FIXTURE=目录 cargo test --offline --locked -p flyenv-cloudflared --lib -- --include-ignored 共 6 通过，官方归档与元数据、目录结构、版本探测、多重引用释放、外部路径替换与卸载保护。模块 Clippy -D warnings 通过。
- python3 -B tests/ui/verify-cloudflared.py --archive cloudflared.tgz --screenshots-dir OUTPUT 退出 0。1200×800 英文浅色初始工具页，Static 触发安装，读回受管回执 SHA256 并执行 --version。900×800 中文深色重开复查，同一版本确认强制删除，检查目录消失。两个窗口都检查无 Port、无服务控制列。官方 arm64 版本及摘要见[清单](../../modules/cloudflared.md)。早先请求 GitHub 命中 403 配额限制，缓存仍需在线摘要，额度恢复后原路径重试通过。
- tsc --noEmit、check-architecture.py --runtime 与 --self-test 通过。未实装 Homebrew、Intel 未验，未启动真实隧道。
