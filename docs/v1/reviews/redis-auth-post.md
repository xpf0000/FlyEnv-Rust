# Redis requirepass 独立后审

Reviewer visual。**macOS arm64 的受管 Redis 7/8 认证子段通过。** 基线 01125dd 的非空 requirepass 会显式失败；本段增加受管进程认证。Windows/Linux 各自的内核 peer 凭据与完整启动链仍需实机复验。

初审发现探活会在验证对端身份前通过回环 TCP 发送 AUTH，且可回读的原始描述符可能被监督器/子进程继承。最终代码改为在权限 0700 的临时目录建立私有 Unix socket，检查 socket 类型、权限，再核对监督器直接启动的子进程 PID、受管 pidfile 和已连接 socket 的内核对端 PID。此后才在同一个 socket 上发 AUTH、PING、INFO，并核对 INFO 返回的 process_id。UnixStream 的匿名单次流承载启动配置，受支持的口令长度有界。父进程的 0600 临时文件没有目录项，子进程读取标准输入后流已消耗，不可 seek。监督器将这个端点重定向给服务，再重定向自己的 stdout，watcher 使用单独的控制管道。启动参数只带读取输入的标志，口令不写入参数、环境或监督器命令。产品受管配置本身仍按 Redis 用户所保存的值保留 requirepass。

独立在隔离工作树以真实 MacPorts Redis 7.2.1 和 Homebrew Redis 8.6.0 重跑。未认证 TCP PING 收到 NOAUTH，合成的带空格和转义口令经 RESP AUTH 后才收到 PONG。通过匹配 generation 的保存/重启，两个服务各取得新 PID。受管日志、监督器/服务的实际 argv 和失败文案均检查无测试口令标记。短写、flush 失败、匿名文件无目录项、内核 peer PID 不匹配时不发送凭据的回归覆盖了负向路径。锁内校验及旧验证实例边界同前次后审。

在 /tmp/flyenv-v1-major 运行 cargo test -p flyenv-platform --lib process:: 为 4/4，cargo test -p flyenv-redis --lib 为 4/4，cargo test -p flyenv-redis --test major -- --include-ignored --test-threads=1 为 6/6，包含真实 RDB/AOF、认证和迟到重启。无个人 Redis 数据或真实口令参与。隔离的已保存 requirepass 在 UI 中的草稿与应用内文本暴露另按配置编辑器范围评估。
