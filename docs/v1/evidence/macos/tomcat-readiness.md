# Tomcat 就绪判定与停机

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3。接续[实机故障、切换和恢复](tomcat.md)。

原版 ServiceStart.ts 按脚本进程存活判定。按[用户决定](../../approvals/module.tomcat-ready.json)，保留 25 秒内校验进程组收据、JVM PID 和每个 HTTP、HTTPS、已启用的 shutdown 监听端口。取消首个 HTTP 端口的 HEAD /，避免启动时调用站点。就绪不保证应用层响应。

## 定向重测

实际 JDK 21，JAVA_HOME 由 /usr/libexec/java_home 取得，FLYENV_TEST_TOMCAT 按路径列表指定已核验 9.0.120 和 10.1.63。临时 Cargo 工作区，独立 profile。启动就绪改变触发本项，原版目录保持不变。

`cargo test --locked -p flyenv-tomcat --test foreground -- --ignored both_foreground_jvms selected_external_base --nocapture --test-threads=1`。外部目录和回环 TLS 通过。首次以 5 秒轮询检查访问日志，Tomcat 默认缓冲未刷出 GET，断言失败。将日志断言移至 JVM 停止后，仅重跑 both_foreground_jvms 通过 1/1。两版本均返回准确 JSP 版本，切换、重开和端口回收成功。两份访问日志有真实 GET /index.jsp，均无 HEAD /。首轮 JVM PID 47749、47921，端口 62178、62179。

独立后审发现停机超时后目标仍由 Rust 保管，侧栏和组控却可能按已关闭处理。原版 ModuleInstalledItem.ts 的停止失败分支恢复运行状态。复用已有关停监测，显式重试核实归属后向原 PID 发送 TERM。公共层 `cargo test --locked -p flyenv-core --lib explicit_retry_rechecks_owner` 通过 1/1。此例验证信号机制，与真实窗口慢停分开记录。
