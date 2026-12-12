# etcd 单成员服务的 macOS 实测

在 macOS arm64 上从正式 `AppContext` 路由调用 `etcd.scan`、偏好、共享文档、启停、查询及清空日志。两版服务器均复制进本次临时安装目录，应用根、旧版软件树、HOME、客户端及 peer 端口均隔离。两个版本使用各自发布的 `etcdctl`，不连接系统 etcd。[批准范围及原版结果](../../reviews/etcd-pre.md)

| 安装版 | 首次 / 应用重开 PID | 客户端 / peer | KV 结果 |
| --- | --- | --- | --- |
| 3.6.14 | 14037 / 14142 | 51821 / 51822 | 写入 `/marker=3.6.14`，重开原成员读回。 |
| 3.7.1 | 14098 / 14209 | 51821 / 51822 | 首次查询上一个版本的键为空，写入 `3.7.1`，重开读回。 |

`lsof` 的两个 LISTEN 记录均属于实际服务 PID，`endpoint status` 返回非零 leader 和正确版本。TERM 后两监听均无法连接。现有安装目录没有生成默认成员库；私有 `profiles/<version>/data/member/snap/db` 和独立 WAL 均存在。两次不同的 AppContext 复跑还验证了以下失败分支。

- 同版两份真实服务器是两个可选 bin，软链接归并。只有客户端 banner 的程序进入 issues，拒绝具名启动。两个强刷同一目录的成功版本探测脚本只执行一次。
- 已有 owner 的两个回环监听逐项加入外来占用，`restartSaved` 返回 listen，旧 PID、leader 及 KV 保留。磁盘坏 YAML、stderr 指向另一个文件和安装相对路径的旧 data-dir 都保留原实例及外部文件。错误指出原版相对路径的完整位置。未知非空新 profile 的已有文件保持原样。
- 一个只在 `--version` 成功、实际启动返回 42 的受控候选提供故障注入。错误包含候选此次 stderr、原成员恢复结果，不含历史 stderr；恢复后原 KV 可读。首次空 profile 中的本次所有权标记已撤销。真实索引文件已写入的目录由既有 release-claim 回归覆盖保留条件。
- 停止后原日志被替换，再携带原文件 ID 清空返回冲突，新文件字节不变。主 YAML 存在而模板已删除时重开不重建默认文件。

从仓库根运行，两个变量应指向真实发行包中的服务器，候选旁需有同版 `etcdctl`。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
FLYENV_TEST_ETCD_BINS="$ETCD36:$ETCD37" \
  cargo test --locked -p flyenv-application --test etcd_service -- --ignored --nocapture
cargo test --locked -p flyenv-etcd --lib
cargo test --locked -p flyenv-core --lib release_claim::
cargo test --locked -p flyenv-core --lib files::
cargo test --locked -p flyenv-application --test typesense_service
```

`ReleaseClaim` 从 Typesense 提到 core 时保留 `.flyenv-release` 的原文件格式和目录、inode、链接数校验；两个服务调用同一个失败回收方法。六种标记场景、公共文件单测、Typesense 现有默认/遮蔽配置、轮转清空和失败留标记路由通过。`append_log_handle` 让 etcd 的两个标准流直接继承由公共文件工具验证的句柄，保留文件替换与硬链接检查。

## 软件被替换时的回滚

`7cc7eda` 上，真实 3.6.14 先写入 KV。另一个候选在旧服务停止后等待放行。此时在旧路径换入隔离的 3.7.1，并用公开的 `application.installed` 刷新。候选按约定以 42 退出；故障日志显示 `CANDIDATE-EXIT. Restored prior etcd member (PID 20564).`。旧计划把原成员目录交给了已替换的程序，这个回包错误。

`560a038` 在缓存命中或成功探测处返回当次已核对的 Fingerprint。快照随计划保留版本、规范 bin 和文件身份，在领取成员目录前、最终交给监管启动前复核。以 3.7.1 换包和以同版 3.6.14 的另一个 inode 换包，在同样的并发刷新后均返回计划身份已变，候选的当次诊断同时保留。两个用例中客户端端口均未重开，停机时保存的原成员 db 与回包时逐字一致；原版文件恢复并重新发现后，同一实际客户端读回 KV。

原有调用者仍取探测值；新接口只返回此次缓存计算已经持有的文件身份，没有新增版本命令、快照格式或目录扫描。原 API 的命中/失效、拒绝存入失败、并发去重及进程间重开用例均通过。额外运行 300 个候选逆序复用、双模块环境共享及重新登记原 PATH 的现有测试。两版真实 Typesense 回归另验 29.1 与 30.2 在 52198/52199 上的 PID、端口冲突与搜索数据重开。

## 已运行成员的重启预检

独立检查在组件已能读 KV 时，将临时 profile 的 bbolt 数据库改为 0400。旧实现在停止 PID 26277 后，新启动和回滚均被拒绝；恢复文件权限后 PID 26344 重开并读回 KV。另一项真实复现将运行中的 3.6.14 同一路径换为 3.7.1，重新发现后，两种 start 均把旧 PID 26908 报为新版本的成功启动；携带旧代次保存重启，另一次验证从 PID 27698 转到 27756，进入 3.7.1 的空成员库。

修订 `552b810` 在推进代次前验证原运行计划、成员标记、两个日志和可重开的存储。数据库与已有 WAL 文件实际以读写打开，数据/WAL/快照等目录要求可写且可遍历。正式路由重跑覆盖两个版本，PID 30007/30112 均注册客户端 55765、peer 55766；重开分别在 PID 30249/30318 读回各自的原值。只读 db、WAL 或目录，以及同路径已换包时，PID 30787 和代次 28 保留。独立复测原来的三个红例分别保留原 PID 28902、28997、29084 和原 KV；不具名的模块停止入口仍能回收旧 PID。

工作区级 `ohmyrust gate --strict` 未通过。workspace Clippy/test 各超出其 120 秒时限，static audit、cargo-deny 和 cargo-machete 返回失败。定向 etcd 与受影响的公共组件 Clippy、真引擎回归、架构与 wire 分别验证。

## 运行中成员被移走

独立复现后，先将同一断言加入正常路由测试。旧代码在保留版本标记并移走 data、wal 后返回 running，PID 51248，代次 29，测试退出 101。修复 `a62596f` 在首个健康回执绑定成员的数据库、data 与 wal 目录身份，已有标记要有完整数据库及 WAL 段。准备、退休前和回滚均重验。正常写入和 WAL 轮转可更改文件长度及段名。

双版实测退出 0。3.6.14 进程 52828 → 52971，3.7.1 进程 52923 → 53055，端口 63023/63024。候选运行失败前替换原数据库，回滚拒绝、客户端端口未重新监听、文件字节保留。原库恢复后正常启用。运行时移走 data 和 wal、换空 WAL 目录、在新目录中复制同名段、复制同名 db，各次重启、保存后重启与切换均被拒绝。PID 53586、双监听、代次和 KV 保留。恢复后主动重启到 53642，代次 33，原值可读。只读、安装路径换包、停止保护继续通过。

## 窗口与固定原版

正常窗口在现有安装列表中选择两版，实际编辑共享 YAML，用快捷键保存，逐字核对。两轮窗口分别按正序和逆序运行，使用真实 etcdctl 验证 leader、两版独立写入和重开。再次打开旧行后换包，原行停止被拒绝，旧成员仍能返回原键。刷新后用页脚的独立停止回收。首次补拍时 Rust 源码变化触发 NSH 热重建，连接失败；稳定源码重跑两个窗口及固定原版离屏窗口均退出 0。

第一次配置截图在启动前取得。重拍时服务、配置和两份日志均为正在运行的 3.6.14，端口 62845/62846。固定原版使用这次私有安装行、相同有效配置和日志内容。证据见[四组原生和原版画面及换包窗口](etcd/)。

```sh
python3 tests/ui/verify-etcd.py --bins "$ETCD36" "$ETCD37" --screenshots-dir "$out/native"
python3 tests/parity/verify-original-renderer.py --views etcd \
  --etcd-fixtures "$out/native/fixtures" --screenshots-dir "$out/original"
```
