# Cloudflared 与 Cloudflare Tunnel · macOS

原版 ../FlyEnv c39c72d，src/render/components 与 src/fork/module 对应两个目录，render/core/CloudflareTunnel，scripts/cloudflare-tunnel-stop-test.ts，交叉核对[盲审 CFP01–15](../reviews/cloudflared-pre.md)。账号和隧道操作只用隔离替身验证，禁止测试连接真实账户、发布端口或变更远端 DNS。

- CFD1 cloudflared 属 networkTunnel，20，图标 29 内距 2。按 Index.vue 依次 ServiceManager/base.vue（挂载主动扫描，不自动切页）、VersionManager。无服务开关、托盘、启动组或配置日志。工具表路径、备注、环境别名与公共目录管理。
- CFD2 发现自定义、默认、系统路径，去重，--version 的 version 加 2–5 段，版本缓存保留。版本只有 Homebrew cloudflared 与 Static。one-env 请求名 cloudflare-tunnel。mac arm 首次 21 个，官方 2026.12.0 cloudflared-darwin-arm64.tgz 19979778 字节，SHA256 898c3fbb9660b56c1badc03e9cb978e9c503c206dc9ce611126da681de726d60，单文件。保留受管回执、权限和取消清理。运行实例引用中的版本禁止移除。
- CFT1 cloudflare-tunnel 顺序 21，服务展开表、独立实例、托盘与侧栏组操作。按 List.vue 和四种弹窗逐项移植，未激活最多一条隧道一条规则。首条 HTTP，新增或编辑规则可选协议。删除仅本地。运行中增改规则触发重启。
- CFT2 客户端从 CFD2 已装清单按路径确认，Rust 持有 API 与隧道令牌，界面只收必要信息。持久化由模块拥有。新增时查区域并按原名规则查找或创建远端隧道，启动时逐项检查 CNAME 后同步 ingress，保留完成的独立步骤，错误不继续启动。原调用见 fork/module/CloudflareTunnel/CloudflareTunnel.ts。
- CFT3 每个实例按 ID 互斥并拥有进程、PID、日志与操作终态。操作按原版独立等待，异常清理仅针对自有资源。SIGINT 最多 40 秒，超过 30 秒仍保留 PID，退出才清除，超时保留重试。无账号仅用隔离假进程做 31 秒和超时断言。真实账户交互仍需专门验收。
