# 配置写入与受管服务重启

macOS arm64，临时数据目录，真实 Nginx、Redis、AppKit 配置页。首次验证与之后的生命周期并发修订分开记录。

- `python3 tests/ui/verify-config-restart.py` 先在普通 Nginx 入口写入回环监听及响应内容并启动，再编辑并保存。在离开配置页后，独立客户端收到新的 HTTP 200 响应；初次观测 PID 31938/31957 分别返回 before-save/after-save。Redis 第二消费者在隔离 harness 运行，独立 RESP 客户端读取 timeout=31/42，对应 PID 32113/32157。两个数据根均核对了最后写入的文本，随后显式停止。此处 PID 仅为该次进程样本。
- `cargo test --locked -p flyenv-application --test config_restart -- --ignored` 在真实首个 Nginx master 上验证无效配置已落盘、原 PID 和有效 HTTP 保留，正确配置产生新 PID 和响应。重用旧代次及缺少代次均被拒绝。在等待上游的一条实际连接上制造 graceful stop，手动停止抢先，取消的重启不会拉起新服务。另用独立占用的端口触发启动失败，验证写盘结果、错误状态及外部监听都保留。
- `cargo test --locked -p flyenv-redis --test instance -- --ignored` 从现有受监管服务重启后以真实 PING、CONFIG GET 和进程身份确认状态，旧意图失败，释放模块后端口关闭。
- `node --experimental-transform-types --test tests/architecture/config-restarts.mjs` 3/3，验证 800ms 边界、重启中再次写入、稳定后停止追赶、运行所有者失效和有限重试。文件写入、服务检查和自动重启分别有完成/失败状态。
- 与安装表的并行开发起初共用了一个 Cargo target，导致不同 checkout 的 ServiceStatus 混入构建并报错。复测改用每个 checkout 专属 target。系统文件面板和 Finder 仍按其自身工作包验收。

原版参数和历史修复见 [配置前审](../../reviews/conf-tools-pre.md)。原版普通配置未改不写入、成功后再重启和 800 ms 延迟适用于本包。Rust 对实际子进程、代次和手动意图作原子匹配，保留受监管模式和应用关闭取消机制。
