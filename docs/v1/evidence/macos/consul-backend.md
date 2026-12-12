# Consul macOS 后端

基线 FlyEnv-Rust 333ff79，固定原版 c39c72d。[独立前审 C1–C8](../../reviews/consul-pre.md)。从服务选择到日常启动、配置、日志和关闭复用安装发现、版本缓存、受管文件、文档修订与 OwnedService，保留 292a6cb0 按启动目标传目录、34b874db 点击时重读端口和 1e1782a4 等待最多 60 秒中断退出。对照 Etcd 的专属 YAML 和双监听实现，Consul 使用按主版的 JSON、共享日志、运行时 PID、服务器 RPC、Serf、HTTP 与 DNS。macOS 普通用户直接运行已安装的程序，测试用临时目录副本。

ConsulModule 独占模块根。扫描使用共享批次和文件指纹成功缓存。服务操作持有 operation，正式启动前固定可执行文件身份、主版配置快照、目标目录和日志。成功须核对监督组成员、Consul PID、监听和实际 leader。切换先做候选预检，必要时原计划恢复。关机和停止只作用于本实例，超时保留登记，重复控制不启动第二个成员。选目录只更新后续启动偏好，按 bin 保存。用户数据不搬移。已存在但无法验证的数据库拒绝使用。

首个测试在无 Consul 模块时因未识别 ConsulModule 失败。后续结果以实际命令记录。

## 已安装服务用例

仅使用本机已安装的 macOS arm64 预编译 Consul 2.0.3。将 FLYENV_CONSUL_BIN 指向原文件，只读复制到本次临时目录。正式用例启动的配置仅允许 127.0.0.1、私有非特权端口并关闭更新检查。代理服务、系统软件和原版数据目录不参与变更。

```sh
export FLYENV_CONSUL_BIN="/absolute/path/to/consul"
export CARGO_HOME="$HOME/.cargo" RUSTUP_HOME="$HOME/.rustup"
export HOME="$(mktemp -d)"
export FLYENV_DATA_ROOT="$HOME/legacy"
cargo test --locked -p flyenv-consul -- --include-ignored --nocapture
cargo clippy --locked -p flyenv-consul --all-targets -- -D warnings
ohmyrust audit --cwd crates/modules/consul
```

- C2、C5。隔离脚本报告 1.22.7、2.0.3、2.1.1，断言数值排序、跨主版拒绝旧修订、同主版沿用配置、模板丢失不补和外部文档冲突。该组只测探测和文件操作，实际启动用已安装发行版。
- C3、C4、C6。第一次实跑 PID 6950、7370，端口 59371–59375。第二轮 PID 8244、8802，端口 59697–59701，取得本服务器 leader、页面、真实 DNS A 记录与 KV。占用新 HTTP 端口后重启保留 PID。隔离的错误候选返回 27 和本次 stderr，启动失败后用原计划恢复 PID 9331 并读回 KV。运行中选择空目录不产生文件，重启后 PID 9952 使用新节点。切回再按代次重启，PID 10552 读回原记录。数字字符串、非整数、越界、无效 JSON 的 URL 行为另行检查。
- C7。实际 server 中断后确认 PID 文件消失、五个 TCP 端点关闭、DNS 和两条 Serf UDP 再次可绑定。单独的 Python 延迟子进程接收 SIGINT 后 16 秒才退出，使用 70 毫秒超时验证保留运行身份，随后用正式 Stop 等待同一进程退出，16.24 秒通过。未等待完整 60 秒超时。公共监督器主动停止后返回 Stopped，未单独向 UI 返回原始退出码。
- C8。原版 Logs.vue 读单一 consul.log。实际日志为此文件。最初对时间戳后缀的推测导致模拟轮转后读到旧文件尾，回归断言收到空串。改为始终读取活动文件，追踪游标切换，旧游标清空被拒绝。两轮真实 PID 的日志可读，确认清空后实际长度为零。

## 迁移差异与未验项

默认 JSON 与原版一致。启动使用受管临时快照，可保留失败前的已运行参数。当前仅支持本地单成员、回环地址、指定监听和常用日志等字段，关闭更新检查及未显式启用的额外监听。原版优先物理地址、集群、脚本检查和高级配置仍需另验。旧数据库导入及复用原版 localForage 自定义目录尚未实现。服务运行期间若安装被替换，版本行旧操作不得停止其他实例，独立模块停止仍按受管进程组处理。

外部路径须由原生选择器交给 set_storage，未导出任意路径写入的 ext 方法。私有登记按主版、目录设备和 inode 核对，首启标记和已运行成员的 node-id 对应。新数据库只在空目录启用。未验证的非空目录、跨主版借用、符号链接和已替换目录被拒绝。目录检查与程序打开之间的外部并发替换尚未测试。真实文件选择器、侧栏、启动组、托盘、桥接、第二个真实发行版及后置审查由集成工作继续。

## 最终模块复跑

加入已登记目录被替换和移走 Raft 目录的拒绝断言后，5 项测试通过，含隔离 2.0.3 服务、时间预算和真实重开。PID 11919、12395、12827、13438、13956，TCP 60546–60550，UDP 60548–60550。延迟用例 16.19 秒，服务集成组 45.49 秒。模块 Clippy 无告警，ohmyrust audit 为 100/100。doctor 无 blocking，部分可选工具 degraded。deps 检出工作区 16 组重复依赖，锁文件仅增加 Consul 工作区条目。工作区 ohmyrust gate 未通过，静态检查涉及原有 service.rs 和测试文件，fmt 与 clippy 通过，工作区测试超过 120 秒，deny 失败。独立后端工作树的 check-architecture.py 发现 Rust 新能力未配对 TSX，主线接入后应复验。此记录未将生产界面、完整模块或工作区判为通过。
