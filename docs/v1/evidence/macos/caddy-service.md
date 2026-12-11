# Caddy 正式窗口与实机前台服务

2026-12-11，macOS arm64，正常 `App.tsx`。使用现有的真实 Caddy v2.8.4 与 v2.11.2、临时数据根、回环高端口。窗口中分别选中两个引擎，保存并通过引擎配置检查后启动。实际监听返回 HTTP 200 和资源缺失的 404，原生日志搜索定位到该次请求。使用两个端口 55042 和 55043。

- 两个引擎各自在运行时保存配置。检查监听 PID 发生变化，且回环 HTTP 返回编辑器中写入的新正文。停止后原端口无法连接。
- 重开正常窗口仍选择 v2.11.2。启动后从 v2.8.4 行直接启动，新的 PID 继续在同一端口使用保存的共享文件。停止该行，退出并丢弃临时数据。
- AppContext 实测候选配置的端口被外部 TCP 监听使用时，旧 PID 和 HTTP 内容继续可用。解除冲突后验证真实切换、历史访问日志与关闭回收。
- 测试清除了用户 `HOME`。实机 `caddy version` 会在这种环境下把 Go 的诊断写到 stderr，同时在 stdout 输出合法版本。扫描使用应用私有 `HOME` 并只从 stdout 解析版本，两套安装均成功列出。

```sh
python3 tests/ui/verify-caddy.py --caddy /opt/homebrew/bin/caddy "$HOME/Library/PhpWebStudy/env/caddy/caddy" --screenshots-dir OUTPUT
FLYENV_TEST_CADDY_BINS="/opt/homebrew/bin/caddy:$HOME/Library/PhpWebStudy/env/caddy/caddy" cargo test --locked -p flyenv-application --test caddy_service -- --include-ignored
cargo clippy --locked -p flyenv-caddy --all-targets -- -D warnings
```

[2.8.4 服务](caddy/caddy-v2.8.4-service.png) · [2.8.4 日志](caddy/caddy-v2.8.4-log.png) · [2.11.2 服务](caddy/caddy-v2.11.2-service.png) · [2.11.2 日志](caddy/caddy-v2.11.2-log.png) · [原版流程](../../reviews/caddy-service-pre.md)
