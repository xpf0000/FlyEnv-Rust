# Gate 2 · Nginx 服务管理

**当前验收范围**　macOS 后端的真实扫描、配置检查、启停、重启、PID、HTTP 和外部退出检测通过。桌面交互要覆盖服务页实际点击、状态更新和失败信息展示。Windows、Linux 真机结果见平台报告。

**实现位置**　`src/NginxService.tsx` 和 `src/store.ts` 消费 `ext/flyenv-native/src/lib.rs` 的异步接口；`crates/nginx/src/scan.rs` 发现版本，`service.rs` 管理进程。扫描支持 FlyEnv 现有/历史数据根、显式根、自定义目录、PATH、Homebrew/Nanobrew Cellar 和 MacPorts。版本号来自所发现文件的实际 `-v` 输出；inPath 以应用所在环境解析到的首个可执行文件为准，别名来自已有 FlyEnv wrapper 的只读解析。

**已运行的测试**　`crates/nginx/tests/workflow.rs::service_uses_its_own_process_http_logs_and_conflict_errors` 在本机发现 FlyEnv 1.28.0/1.27.4 和 Homebrew 1.27.5，使用临时前缀与环回端口。成功执行配置检查，启动、访问、重启，验证不同 PID；外部终止该 master 后观察到 error。占据端口可见 nginx 的实际 bind() 诊断；语法错误阻止启动；停止后无法再连入端口。测试中另起一个独立宿主后发送 SIGKILL，Nginx 主监听关闭，另一个无关监听仍能连接。取消、重试和下载版本的独立服务链路见 Gate 3。

**权限与差异**　PoC 使用普通用户、私有配置和日志，同一前缀由文件锁独占。正常停止通过该会话持有的控制管道通知 Unix 看护进程。现有 FlyEnv 共用配置、旧服务的启停恢复、PHP 虚拟主机、特权 Helper、MacPorts 安装操作及系统 PATH 修改均未迁移。读取可执行文件不要求现有 FlyEnv 停机。

复现命令和后端证据见 [backend-evidence.md](backend-evidence.md)。

桌面补测已在真实 AppKit 窗口选中此次下载的版本，启动后通过独立回环请求读取响应，停止后开关恢复。详见[综合工作流](evidence/native-workflow.txt)。
