# macOS 并行服务与终端回归

原版 `src/main/core/NodePTY.ts::exitAllPty` 与 `src/main/Application.ts` 退出流程分别回收 PTY 和服务。固定原版退出阶段等待并行清理结束，各项失败保留自己的结果。Native 侧经正常 `AppContext` JSON 请求复用当前产品服务和 PTY owner。

macOS 15.0.1 arm64，Rust 1.100.1，普通用户，仅使用私有应用根及回环临时端口。使用 Homebrew Nginx 1.27.5 与 Redis 8.6.0，两者同时存活时分别通过真实 HTTP 和 RESP 探针。两个模块用同名 key 打开 PTY，取得不同的会话 ID 和实际 PID，两路 shell 输出各自可读。关闭第一路回收其 PID，恢复第二路仍取得原 ID/PID，写入与读取成功，两个服务持续回应。调用应用真实 `shutdown`，确认剩余 PTY、两项服务 PID 与监听端口均回收。已有的外部 Redis 进程仍在。

```sh
SHELL=/bin/sh FLYENV_TEST_NGINX=/path/to/nginx FLYENV_TEST_REDIS_8=/path/to/redis-server \
  cargo test -p flyenv-application --locked --test workflow \
  services_and_terminal_sessions_stay_independent_and_close_on_shutdown \
  -- --include-ignored --test-threads=1
cargo clippy -p flyenv-application --test workflow --locked -- -D warnings
```

首次运行通过，同一测试二进制随后用独立临时根连续复跑 10 轮，全部通过。Clippy 退出 0。

2026-12-12 使用同版本的实际服务复跑，短流程和 Clippy 均退出 0。另按相同命令设置 `FLYENV_TEST_SOAK_SECONDS=300`，添加 `--nocapture`，共在 300.073 秒内对同一批两个服务与两个 PTY 完成 60 次探测。每轮核对 HTTP 200、RESP PONG、四个 PID 和两个会话各自新写入的输出。五分钟后关闭单路 PTY，另一会话以原 PID/ID 恢复，两个服务保持可用。随后应用退出回收余下三个 PID 与两个监听端口。该定向用例连同退出回收用时 300.83 秒，退出 0。测试前后已有的外部 Redis 保持同一 PID。临时编译及数据目录已清理。

五分钟实测覆盖后端的混合进程以及回收。全产品长时间运行、持续资源使用趋势、正常窗口操作及其他平台的持续运行继续验收。
