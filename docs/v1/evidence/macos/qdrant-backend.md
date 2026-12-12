# Qdrant 已安装服务 · macOS

对照原版 c39c72d 和[独立前审](../../reviews/qdrant-pre.md)的 Q2、Q4–Q7。原生基线 91e516b，Rust 服务实现 cbd5ece。这里只验已安装服务。安装来源、仪表盘资源下载与重试、应用入口、浏览器交互和公共消费者由集成测试另验。

## 对照和边界

- Q2 复核 `src/fork/module/Qdrant/index.ts`，程序和公式名均为 qdrant。在程序父目录探测 `--version`，合查 stdout 和 stderr 中的小写 qdrant、空格及 2 至 5 段数字。复用目录批次、文件身份探测缓存和偏好。跨进程重读缓存，同版异路径均保留，成功各执行一次，失败重试两次，程序替换后重探。
- Q5 根据原版 initConfig 和 `src/render/components/Qdrant/Config.vue`，配置和默认文件随安装。配置目标为程序绝对路径，空目标取当前选择。配置缺失返回 missing，缺默认返回 None，读取不创建文件。仅启动按 config/config.default.yaml、config/config.yaml 顺序分别补缺，模板逐字取自 `static/tmpl/All/qdrant-config.yaml`。保存绑定选择、程序指纹和文档摘要。两个不同安装即便文本完全相同也不能交叉覆盖。拒绝编辑 /etc、/private/etc、/opt/local 及链接目标。
- Q6 对照 4ce79270 和历史 043533fa 的 `scripts/service-spawn-smoke.ts`。保留程序父目录 cwd、无参数和原版配置加载方式。OwnedService 核对受管进程、实际 HTTP 与 gRPC 监听和 HTTP /readyz 的 200 响应后写入 qdrant/qdrant.pid。停止用 SIGINT，最多等 10 秒。候选预检和恢复均重核目标，不改写用户已保存的配置。若旧配置在切换前已经改变，阻止切换以免失去原有可恢复目标。未实现把旧内容写回磁盘。沿用保存世代与具名启动校验。
- 程序同级的 storage、snapshots 各自保留。按程序路径在模块私有目录记录 storage、collections、aliases、snapshots 的目录身份以及 raft_state.json 的 this_peer_id。启动前阻止不明非空库、链接、已有身份丢失或替换，检查过程中不搬迁或修复数据。保护范围为上述身份和文件边界，未做集合内容或向量内部完整性校验。现有外部数据库没有登记时不接管。非默认自定义存储、额外配置层、外部快照目的地未验证，保留原文件并拒绝不能确认归属的启动。原版模板中的通配监听与遥测设置保持，所有真实测试另以新配置显式设为回环、关闭遥测。未验证 TLS、集群或 IPv6。
- Q4、Q7 对照 3c11196e、3fb3ea4a 与历史 043533fa 的 `scripts/qdrant-test.ts`。每次启动前检查 static/index.html，通过 QDRANT__SERVICE__STATIC_CONTENT_DIR 传入同级目录。已有不可信静态目录不向外提供内容，改传私有空目标。资源缺失写入本次 error 日志，服务仍为 Running。dashboardUrl 只对当前运行且核验通过的程序返回实际 HTTP 端口的回环 /dashboard 地址，兼容原版默认 6333。两路日志按完整版本，验证原日志与本次 stderr 隔离、轮转、拒绝旧身份清空和按当前身份清空。

## 实测

在临时目录只复制已安装的 macOS arm64 程序和原版 static，不复制原有配置、storage 或 snapshots。两版首次直接探测以原版 YAML 为基础，指定私有端口、host 为 127.0.0.1、telemetry_disabled 为 true。1.17.1 的 PID 95015 监听 56819 和 56820，1.18.3 的 PID 95030 监听 56828 和 56829。lsof 均只看到两个回环 TCP 监听。两版 /readyz 均返回 all shards are ready，/dashboard/ 返回 HTML，建集合、PUT 两维向量、POST 查询均成功，SIGINT 后退出码 0。

服务测试 QDRANT_TEST_ROOT 指向仅含私有副本的临时目录，布局为 1.17.1/qdrant、1.17.1/static 和 1.18.3/qdrant。另设独立 HOME、FLYENV_DATA_ROOT 和 Cargo 目标目录，执行 `cargo test --locked -p flyenv-qdrant -- --include-ignored --nocapture`。

- HTTP 57365、gRPC 57366。1.17.1 从 PID 99789 启动，三秒后仍为原进程，/dashboard/ 与私有 static/index.html 字节一致。写入 private 集合的 17 号向量，查询命中。候选端口占用保留 PID。故障夹具启动退出后，原程序恢复为 PID 99907，查回 17 号。
- 1.18.3 切换为 PID 99938，故意在 static 中只放未知文件。该文件保留，资源不可用写入 error，服务仍可用。相同集合名写入 18 号，保存世代重启到 99970 后查回。拒绝上一目标的过期保存和停止。
- 将已停止的 1.17.1 的 storage、raft_state.json、collections 或 snapshots 分别移走，对目录重建空同名项，均无法切换且 1.18.3 PID 不变。复原后切回 PID 99994 查回 17 号。停止后 PID 文件清除，无法请求仪表盘地址。重新打开模块后具名启动 1.18.3 到 PID 136，查回 18 号。关机后两个端口均不可连接。无新增启动脚本。

4 项集成测试全部通过，9.19 秒。模块 fmt、Clippy 全目标禁止警告、ohmyrust audit 100/100 和迁移检查含七项自测通过。独立树运行 `python3 scripts/check-architecture.py` 报 Qdrant 和 R-Nacos 尚未接入该基线的 TSX 注册，需在主线复验。
