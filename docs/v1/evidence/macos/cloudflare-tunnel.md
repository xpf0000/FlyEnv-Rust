# Cloudflare Tunnel · macOS arm64

[原版 Vue](original/cloudflared/README.md)及[原生 18 张图](cloudflare-tunnel/)，对照[后审](../../reviews/cloudflared-post.md)。未提交凭据、连接真实账户、启动真实隧道或更改远端 DNS。

- python3 -B tests/ui/verify-cloudflare-tunnel.py --screenshots-dir OUTPUT 退出 0。独立临时目录，1200×800 英浅与 900×800 中暗各两次启动。查空表、新建取消、合成凭据掩码、未授权锁、收合、编辑路径、日志抽屉、规则编辑保存。断言真实私有文件 revision 变化、ID 保持、旧 PID 和 busy 已清除。
- cargo test --offline --locked -p flyenv-cloudflare-tunnel --lib -- --include-ignored 共 11 通过，含假响应、同账户截止时间、拒绝写入、凭据不进入列表、许可、重复域名、过期修订、日志路径、两个独立假进程与退出。原版 1e1782a4 的 31 秒 SIGINT 延迟实测，另用短时钟验证超时不放弃 PID 和引用，重试收回。官方二进制仅核对 tunnel run --help 支持 TUNNEL_TOKEN。
- cargo test --offline --locked -p flyenv-core --lib package_manager::homebrew:: 7 通过，flyenv-application --lib admission:: 1 通过。nsh test tests/ui/Lifecycle.test.tsx --target macos 3 通过。独立验证 30 秒超时后的重接逻辑及 31 秒子进程，未实测两者组合的一次完整应用退出。
- 模块 Clippy --tests --no-deps -- -D warnings、tsc --noEmit、check-wire.py --write --self-test、check-architecture.py --runtime 与 --self-test 通过。协议中拒绝路径的布尔样本只作类型检查。
