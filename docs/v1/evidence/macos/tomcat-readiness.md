# Tomcat 就绪判定与停机

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3。接续[实机故障、切换和恢复](tomcat.md)。

原版 ServiceStart.ts 按脚本进程存活判定。按[用户决定](../../approvals/module.tomcat-ready.json)，保留 25 秒内校验进程组收据、JVM PID 和每个 HTTP、HTTPS、已启用的 shutdown 监听端口。取消首个 HTTP 端口的 HEAD /，避免启动时调用站点。就绪不保证应用层响应。

## 定向重测

实际 JDK 21，JAVA_HOME 由 /usr/libexec/java_home 取得，FLYENV_TEST_TOMCAT 按路径列表指定已核验 9.0.120 和 10.1.63。临时 Cargo 工作区，独立 profile。启动就绪改变触发本项，原版目录保持不变。

`cargo test --locked -p flyenv-tomcat --test foreground -- --ignored both_foreground_jvms selected_external_base --nocapture --test-threads=1`。外部目录和回环 TLS 通过。首次以 5 秒轮询检查访问日志，Tomcat 默认缓冲未刷出 GET，断言失败。将日志断言移至 JVM 停止后，仅重跑 both_foreground_jvms 通过 1/1。两版本均返回准确 JSP 版本，切换、重开和端口回收成功。两份访问日志有真实 GET /index.jsp，均无 HEAD /。首轮 JVM PID 47749、47921，端口 62178、62179。

独立后审发现停机超时后目标仍由 Rust 保管，侧栏和组控却可能按已关闭处理。原版 ModuleInstalledItem.ts 的停止失败分支恢复运行状态。复用已有关停监测，显式重试核实归属后向原 PID 发送 TERM。公共层 `cargo test --locked -p flyenv-core --lib explicit_retry_rechecks_owner` 通过 1/1。此例验证信号机制，与真实窗口慢停分开记录。

## 窗口回归

ddadf01a 后服务表适配，宿主 89e8f0cd0cba31e70afff19a281c72153d1712919fd06ca131209f2ddabc1645。下列均为 `JAVA_HOME=$(/usr/libexec/java_home) python3 -B tests/ui/verify-tomcat-consumers.py --distributions "$T9" "$T10" --screenshots-dir OUTPUT` 追加不同选项，临时应用根。后续安装扫描及删除确认的变动未改动启动和退出显示。

- `--failure` 因[退出显示决定](../../approvals/module.tomcat-exit.json)复测。原版 fork/util/ServiceStart.ts 在启动后移除早退监听，render/util/mcpServiceStatus.ts 在同步时清除运行标志及 PID。仅从表下过滤监督器退出诊断，保留调用方信息和早退错误。63155 被占时仍显示一条端口错误，关闭无重弹。释放后 PID 68039 提供 JSP，核实归属再发送 TERM。[退出后](tomcat/tomcat-exit-status.png) 启动操作恢复，表内无退出码，两类通知计数均为 0。再启动 PID 68182 正常，显式停止释放端口。
- `--transition` 验证 [启动](tomcat/tomcat-starting.png) 和 [停止](tomcat/tomcat-stopping.png) 目标转圈、另一行和侧栏禁用。前两次自动化分别因禁用时 press 抛错以及停止时操作 ID 改变而失败。按当前实际按钮重复点击，接受明确 disabled 错误，核对启动日志计数仅一。核验临时发行、数据目录和监听者后以 SIGSTOP 暂停 PID 71483，[16 秒超时](tomcat/tomcat-stop-timeout.png) 后开关保持开启并可重试。侧栏显式重试后 SIGCONT 放行，端口 63337 回收，重新启动 PID 71709 返回同一 JSP，正常停机。finally 保证解除暂停。
- 原版 ModuleInstalledItem.ts 在停止失败时恢复运行标记。Rust 仍保留 Stopping，监测不停，组控不把过渡态当成已完成。侧栏保持可见的开启状态，手动再次停止会重新核实进程归属。不对超时进程追加强杀。
