# 普通 Homebrew 操作与运行服务

macOS arm64。原版 c39c72d 的[前审](../../reviews/homebrew-mutation-pre.md)包含历史测试与 14 组实际准入调用。本次检查普通公式变更，命令执行者仍是管理器。

`FLYENV_BREW_TEST_ETCD=<3.6.14/etcd> cargo test --locked -p flyenv-application --test homebrew_admission -- --ignored --nocapture`。复制真实发行版至临时 Cellar 和同级 Cellar-copy，独立配置、数据与两条回环监听。只让具备 isolated-test 标记的私有程序记录包请求，未修改系统软件。

原先 PID 82735 运行时错误放行 Nginx 包操作，已关闭该测试会话和服务。修正后 PID 83356 复跑通过。清空构建缓存再跑，PID 90651 下 terminal.catalogOpen 和 terminal.open（具名与无模块两种请求）都被拒，install 和 uninstall 次数均为 0，原 PID 保持。手动停止后控制夹具等待，重复请求返回原 PTY，start、startVersion、restart 和 restartSaved 全被阻止。Cellar-copy 可启动并停止。释放夹具后终端退出 0，原路径可再启动，应用关闭回收。

已运行 `cargo test --locked -p flyenv-core package_manager`、application 的 server_package_rows、mongodb_packages、package_catalog 和对应 Clippy，常规检查通过。忽略的系统用例不计。架构 runtime、自测、wire、迁移检查通过。真实系统包变更、异常回收、并发时序、前端实拍与后审仍须逐项核实。

## 后审返修

[第一次后审](../../reviews/homebrew-mutation-post.md)发现四处遗漏。

- 真实 Node 项目运行时，旧代码错误接受测试 PTY 1874。将四个语言模块的项目进程按原版未知 bin 处理。编辑、删除时可能触发的恢复，以及 Nginx、Apache 和两个 Caddy 家族站点应用均在登记快照之外完整结算。直接启动仍在提交锁下核对目标，停止不受阻。注册表并发用例覆盖停启间隙，未模拟每个真实站点引擎的慢重启。
- 真实 PTY 红测复现同组残留、已观察到的分离子进程残留和过早解除占用。仅对 macOS 受管 Homebrew 变更加生命周期跟踪。观察到的后代要同时核对父子关系或私有进程组和出生时间，退出未知不得放行。未在首次采样前观察到且已脱离父进程和进程组的后代无法追溯。普通 shell 保持原路径。Ctrl+C 和结束保留实际退出码，独立 canceled 信号贯穿桥、显示和隐藏会话。
- 两项管理器身份查询按原版并发执行，各限时 120 秒，关闭取消传入查询线程。提交 PTY 前最后一次检查应用状态。关机测试在读取登记时触发取消，未提交变更。
- `cargo test --locked -p flyenv-terminal` 13 项、`cargo test --locked -p flyenv-core package_manager`、application 的 ownership_snapshot_waits、etcd_sources、server_package_rows、mongodb_packages、package_catalog 常规项、架构 runtime 与自测、四 crate Clippy 通过。wire --write --self-test 匹配 43 个 DTO 和枚举、102 个模块方法。homebrew_admission 的 PID 4198 复跑通过，覆盖取消后返回 0、继续占用、项目与包双向拦截和停止重试。夹具写入局限于测试前缀。

第二轮复核发现关机时若 terminal 生命周期锁正由另一关闭操作占用，锁前的取消检查仍可能过早。增加受管 PTY 持锁后、创建会话前的检查。draining_while_waiting_for_lifecycle_cannot_open_a_package_session 在持锁期间发出关闭，释放后拒绝建立会话，活动表为空。旧客户端收到 serviceInUse 结构化错误，沿用同一中英文提示。terminal、core 包管理器、wire 自测、server_package_rows 和真实服务 PID 21023 复跑通过。NSH 的 Homebrew、TerminalProviders、PackageCatalog 和 StaticController 共 8 项通过，nsh check 退出 0。

普通窗口用私有程序验证 Etcd、Nginx、Redis 和 PostgreSQL 的完整行操作，包括显式取消、确认中的实际参数、终端隐藏后的刷新和选择保留。[命令与实测](etcd-sources.md)
