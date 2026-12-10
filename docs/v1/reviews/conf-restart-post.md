# 配置保存后重启独立后审

行为编号 `conf.owned-save-restart`。

审查者 visual。基点 3afc578，复核实现 0b9ccc1 及 346221e，范围为 conf-tools-pre 的“运行实例与保存”增量。原版 Conf/setup.ts 的 800ms 延时、停止/启动前提与再次保存后的更新行为已同实现对照。阅读了 DocumentController、模块服务 controller、Rust route、OwnedService、两个模块的真实生命周期、关停 admission，以及相关桥契约与测试。

1. 普通保存请求前固定已选二进制及受监管运行代次。请求写盘成功且文件 revision 真正改变后才登记重启，配置 owner 单独更新已保存文档。默认、导入及另存只触发各自的文档操作。连续写会重置 800ms 等待，执行期间又成功写入时将后继配置提交给上次成功产生的新代次。已换选、手动生命周期操作、失败或 release 的旧结果有独立判断。忙碌重试上限为一次。
2. Rust 保存重启持有模块操作锁，并核对自身活着的子句柄、Running 状态、路径和代次，预检后、停止动作前、真正启动前重新校验。实际子进程启动时分配新代次；显式 stop/restart 撤销旧意图。通过 IPC 传来的 PID 无法获得处置权。正常退出先关闭应用 admission 并取消工作，再等待受理的请求和模块回收。
3. 首轮独立审查发现两项需整改。其一，停止途中轮询可能返回 stopping，导致模块 inUse 过早为 false，此时注销会丢弃前端回调而后端仍在执行。修订以正在等待的原生重启数量作为 Nginx/Redis 相同的 monitor 与 inUse 的一部分；InstalledProbe 使用确已进入 bridge 等待的屏障制造 stopping，断言真实 AppModules.remove 拒绝。其二，关闭时 interrupted 的通用 I/O 分类会把主动撤销当失败。修订将 restartSaved 的取消收敛为 closing，在模块内部绕过错误态更新；真实运行错误继续报告其自身错误码。
4. 已独立重跑虚拟时钟的 ConfigRestarts 三个测试及真实受管 Nginx、Redis Rust 回归。Nginx 以 HTTP 响应和 master PID 区分新代次、旧代拒绝、持有连接时手动停止覆盖延迟重启，错误配置保留原进程，目标端口被占用时写入文件仍保留。Redis 使用自己的实例及外部占用端口。实现者的 AppKit 正常入口 `python3 tests/ui/verify-config-restart.py` 也已核对，Nginx 切页后的前后 HTTP 内容对应不同 PID，独立 Redis harness 的 RESP CONFIG GET timeout 从 31 变为 42，且进程确实更换。


5. 末轮 diff 中，隐式重启还要求当前选择出现在模块已扫描的安装项中；普通 status 等旧请求仍可忽略无关的 generation 字段，只有 restartSaved 强制解析数值代次。检查了文件 owner 的同内容快速路径：先校验受管 target、内容 revision、可写权限，再按原文件行尾归一化。UTF-16BE BOM + CRLF 输入以同文本 LF 保存时保留原 revision 与文件身份，不应触发新一代服务。
6. 将独立重现退出竞态的用例并入 `crates/application/tests/config_restart.rs`，复用慢上游造成 graceful drain 的夹具。持有连接直至另一个线程的 shutdown 关闭 admission，释放连接后断言先前受理的 restartSaved 返回 closing、shutdown 正常结束、旧受管端口已关闭，外部占用的监听不受影响。这样可以区分真正取消与“恰好未观察到新 PID”。

## 独立复验

使用本工作树及专用编译目录 `/tmp/flyenv-v1-owned-target`、独立数据根与临时回环端口。以下命令在 macOS arm64 运行。

| 命令 | 结果 |
| --- | --- |
| `node --experimental-transform-types --test tests/architecture/config-restarts.mjs` | 三项通过；连续保存、执行期间再保存、撤销、换选、释放、单次 busy 重试与终态失败。Node 22.14 需要参数属性转换。 |
| `nsh test tests/architecture/Installed.test.tsx --target macos` | 1/1 通过；包括真实 registry.remove 在模拟的 bridge 等待期间被拒，更新代次后终止服务再注销成功。 |
| `cargo test --locked -p flyenv-application --test config_restart -- --ignored --nocapture` | 合入的最终 Nginx 回归 1/1 通过。覆盖锁内失败、端口占用、手动停止和 shutdown 期间撤销。 |
| `cargo test --locked -p flyenv-core independent_roots_preserve_utf16be_bom_and_reload_conflicts` | UTF-16BE/CRLF 的同内容保存不替换文件，文件身份和 revision 断言通过。 |
| `python3 tests/ui/verify-config-restart.py` | Nginx App.tsx 与 RedisHarness 各 1/1 通过。独立 HTTP 探测看到 master PID 从 59127 变为 59147 并返回更新文本。Redis 的受管 PID 从 59190 变为 59198，RESP CONFIG GET timeout 从 31 变为 42。文件内容、切走编辑器后完成和真实停止动作均通过。 |

**后审通过。** 原版 800ms 保存后重启在上述受管范围内有实际端到端证据。平台为 macOS arm64；Redis 正式 UI 注册、Windows/Linux 进程实现和所有多实例版本动作属于后续对应包。完整应用退出结束后不显示通知，测试采用受理结果、受管端口及文件确认关闭时的结果。
