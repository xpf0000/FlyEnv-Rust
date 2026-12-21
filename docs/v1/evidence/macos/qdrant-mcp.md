# Qdrant Q8 · MCP

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，[前审 Q8](../../reviews/qdrant-pre.md)。复用 [MCP 的只读路径单测](mcp.md)，本次增量为[真实监听器测试](../../../../crates/application/tests/qdrant_mcp.rs)。macOS 15.0.1 arm64，Rust 1.100.1。起点 a95ca47a，加工作树 Qdrant lib/settings/storage 的 Git 对象 0698be0f、fd271b71、0c6fb17a 和测试 190ec30f。冻结测试程序 SHA-256 为 be3b2461a62b4d668753f34f34df50598136a99aa927d4be83f562ab6af46cd0。

使用[已校验的官方包](qdrant-static.md)，目录内 server.tar.gz 为 1.18.3 arm64 包，qdrant 为其可执行文件，web.zip 为 v0.2.13。测试创建临时 HOME、AppContext 和令牌，通过回环 HTTP 请求 /mcp，读取 SSE 回应。变更工具只批准一次。两项 6.91 秒通过，退出 0。cargo 的 offline 仅限制依赖获取。

```sh
export PATH="$(dirname "$(rustup which --toolchain stable rustc)"):$PATH"
export FLYENV_QDRANT_FIXTURES=/tmp/flyenv-qd-check
cargo test --locked --offline -p flyenv-application --test qdrant_mcp -- --ignored --nocapture --test-threads=1
cargo clippy --locked --offline -p flyenv-application --test qdrant_mcp --no-deps -- -D warnings
```

- **Q8.install PASSED**。先显式启用 install_service。在线列表未装，99.99.99 拒绝，指定 1.18.3 成功，返回刷新后的实际 bin，在线已装及 service_status 一致。真实目录和发布摘要，预置归档与 Web 资源。
- **Q8.lifecycle PASSED**。另用外部程序副本，list_services 仅一行且路径匹配。启动 PID 96326、重启 96346，回环 65201 两次 /readyz 200，65202 两次 TCP 可连，runningVersions 为 1.18.3。停止后两端口均不可连，running 为 false。
- **Q8.files PASSED**。启动前 list_config_files 和 list_log_files 返回两配置与两日志，精确匹配名称、路径、exists=false，未创建配置目录。写入回环配置并禁用遥测，重启后四项均 true。两阶段 get_service_exec_info、get_managed_file_map 均与上述清单一致。原版数据库连接工具不含 Qdrant。

首轮仅隔离应用根，仍探测到 HOME 下的旧程序，安装首行路径断言失败，另一路保存选择前漏扫而被拒绝。未对旧服务执行控制或写配置。两用例改为清环境的隔离子进程并补扫描后复测。默认 rustc / Clippy 1.86 无法构建，改用 1.100.1。测试构建中 rust-objcopy 缺少 libLLVM，剥离调试信息告警，未影响运行。Clippy 通过。此处未覆盖桌面审批交互、真实互联网整包传输或签名发行包。
