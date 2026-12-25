# Tomcat 前台 JVM 独立后审

2026-12-24，tomcat-independent-post（/root/post）。macOS arm64，仅 tomcat.installed-foreground-jvm。复核[前审](tomcat-pre.md)、原版 c39c72df、起点 75bc79e8 至 ddadf01a 和当前工作区、[既有证据](../evidence/macos/tomcat.md)、[就绪及停机补验](../evidence/macos/tomcat-readiness.md)、本机 /tmp/tomcat-goal.ArlO5c 的分段回执与截图，未重跑业务。

## 启动与恢复

- 原版 Tomcat/index.ts、ServiceStart.ts 启动 catalina.sh run，3 秒内退出报错，存活取 PID。Rust 起点已有隔离运行快照、受管进程组和端口保护。按[就绪决定](../approvals/module.tomcat-ready.json)，service.rs 保留 25 秒内检查启动收据、组内 PID 及 HTTP、HTTPS、已启用的 shutdown 回环监听，删除额外 HEAD。未把监听通过等同应用响应。工作目录和 CATALINA_BASE 仍为运行副本，双流写入所选 base 的 catalina.out。明确选定目录和回环 HTTPS 另见[原授权](../approvals/module.tomcat-installed-foreground-jvm.json)。
- 0962e780 的 fg2 双 JVM 9488、9886 分别提供 JSP，错误 Server 类导致启动失败后恢复旧服务，候选端口占用则不换旧 PID。noheadT 的外部目录和 TLS 通过，双版本首次等访问日志刷新失败。nohead2 改为停服后核查，1/1，PID 47749、47921，端口 62178、62179。两份日志有实际 GET，均无 HEAD，切换、失败恢复、重开及端口回收通过。此处未以初轮失败证明请求缺失。

## 退出与过渡

- 原版移除启动阶段退出监听，mcpServiceStatus.ts 对消失实例清除运行标志与 PID。按[退出决定](../approvals/module.tomcat-exit.json)，只在服务表状态副本过滤监督器的 Tomcat exited 诊断。后台仍可查询，显式启动失败仍报告。对照旧 failedService 的 143 提示，exitAfter 实窗端口 63155 被占时仍见单条错误，关闭后未重弹。重试 PID 68039 返回 Group 10，TERM 后表下无退出码，两类通知计数为零。重启 PID 68182 成功，停止后释放。
- 初审发现停止超时可能误显关闭。ownedServiceControls 现在维持停止中的监测与侧栏开启状态，组控过渡拒绝按代码核实。transition3 的启动和停止截图显示目标转圈，另一行与侧栏禁用，重复操作未导致第二次启动。真实私有 JVM 71483 暂停后停止超时，截图显示等待错误，侧栏保持开启并允许重试。重试后恢复进程调度，63337 释放，重开 PID 71709 返回 JSP 后正常停机。暂停期间信号可能合并，重发 TERM 的机制由 retryTerm 的独立忽略首个信号用例 1/1 验证。前两轮禁用操作与按钮 ID 断言失败不计通过。
- uiResults 记录 exitAfter、transition3 均退出 0，宿主摘要前缀 89e8f0cd0cba。后续工作区新增运行安装身份核对限定在卸载，版本发现增加登录路径候选，不改以上服务判断。版本发现及卸载各自独立验收。

APPROVED。结论只适用于已核查的 macOS 前台服务行为，不覆盖其他平台及整目标。

PARITY module.tomcat tomcat.installed-foreground-jvm tomcat-independent-post APPROVED fa1abacf33c2e43ed9cd92f7c1b584782709c98818cda47614a1fd2bdc4f72e1

## 目标场景复核

tomcat-independent-post 核对 4fc2309d 后增量及目标索引，结论限本项 macOS 行为。

service.direct TC07 对照前台启动参数和 9、10 的独立监听、JSP、停止与重开。状态对应真实服务，显式停止释放端口。

service.transition TC08 暂停 JVM 后停止超时仍保留所有权，过渡期间拒绝重入，恢复后显式重试成功。未增加运行底栏。

messages.lifetime TC11 端口冲突释放后重试成功，外部退出只更新状态。保存成功通知曾覆盖 web.xml，首次点击未切页，关闭后可切换，保留此观察。
