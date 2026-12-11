# Unix hosts writer 独立后审

审查人 visual。macOS arm64，对照原版 `c39c72d` 与集成 `fd68e33`。这次只在测试进程间传递请求，所有实际替换与清理都发生在新建私有目录的 `hosts-fixture`。未使用原版特权 Helper 的端点或凭据，也未写系统 hosts、刷新系统 DNS 或启动新的 AppKit 窗口。

- **身份与票据**。生产端点、目标路径及协议版本固定，检查 socket/目录的身份权限、系统提供的对端 UID、数据根与授权回执。普通确认票只送到准备时的同一连接。Rust 单次消费票据，检查 90 秒期限、文件 dev/inode/SHA，sync 还重读站点。受控对端在发布锁内复查 deadline、票号、输入与输出摘要。不可确定的提交返回 `hostsUnknown`，没有自动重发手动确认。
- **原版与视觉**。固定源码的 `verify-original-unix-hosts.cjs` 在内存对端复跑 macOS 与 Linux 调用分支，包括取消、队列、DNS 错误、保存失败和并发草稿；Go 1.26.11 在私有文件的 13 个顶层测试通过。复看已保存的 2400×1600 普通窗口截屏：右侧抽屉显示未授权原因、路径、三个标签、可选的站点行和刷新，未显示写按钮。[原版前审](unix-helper-hosts-writer-pre.md) · [正常窗口](../evidence/macos/unix-hosts-writer-unavailable.png)
- **关停的阻塞项**。进入关闭后，新请求停止受理，已派发操作在同一 owner 中完成。`fd68e33` 在读取文件前取走且丢弃清理记录，因此暂时读不到文件后再次关闭会报告成功。关停分支对需要修改的快照收到 `unchanged` 也会报告成功。已发布但回执丢失时，重试没有检查实际结果或处理剩余的 macOS 刷新。这三种普通用户故障分别由独立夹具复现。

正式签名适配端及系统安装授权、真实 resolver、旧版自动同步开关、Linux 内核对端与 Windows 未由本次实测覆盖。[受限宿主和部署范围](../modules/unix-hosts-writer.md)

## 关停修订复验

故障夹具提交 `0b2be2f`，在原实现运行 `cargo test --locked -p flyenv-hosts shutdown_`，已有 drain 通过，新增三项均失败。修订后在同一私有对端复验这些终态：

| 关闭时观察到的状态 | 再次关闭的结果 |
| --- | --- |
| 读源文件暂时失败；恢复后有其他人更改了托管块 | 首次错误保留，外部更改返回 `hostsChanged`。恢复本次登记的托管块后才发布清理，额外的第三方行保留。 |
| 需要清理却收到 `unchanged` | 首次返回 `hostsUnknown`；重读仍属本次应用，重新握手并清理。 |
| 发布成功后回执丢失 | 从新快照确认托管块已消失，只执行尚未完成的 macOS DNS 阶段。模拟 DNS 两次失败后恢复，全程对端仅收到一次 clear。 |
| 发布前连接断开 | 原截止时间内保留原错误。期限过后以新快照、同一文件身份、同一监听节点及内核对端 PID 验证，发送一项新的清理。换成另一个真正的测试进程后，旧清理不会传给它。同字节替换文件的 inode 也会触发冲突。 |

`cargo test --locked -p flyenv-hosts -- --test-threads=1` 21/21，`python3 scripts/check-wire.py --self-test` 35 个 DTO/枚举及 51 个模块方法，架构静态与反例通过。另两次并行运行中，旧站点测试在 drop 后立即重新打开登记根收到 `inUse`；该次正在派生多个临时进程。这个共享目录锁问题与这里的 writer 关停需要区分，串行复测成功。

## 站点目录锁的独立修补

`Sites` 私有持有 `ManagedDirectory`。并行测试在最后一个站点实例释放后立即打开同一根，两次观察到 `inUse`。以 `File::try_clone` 保持同一 open file description，在另一线程立即重开可稳定复现。Unix 下最终 `Sites` 释放前确认 `Arc<File>` 只剩自身，再显式解除锁；存在另一份真正的 `Arc` 时仍保持独占。对照测试首轮 1 成功、1 失败。仅修补 `Sites` 后，正常并行运行 23/23，使用同一测试程序又独立重复 12 轮，每轮 23/23。`cargo clippy --locked -p flyenv-hosts --all-targets -- -D warnings` 通过。其他模块仍使用各自的现有生命周期。
