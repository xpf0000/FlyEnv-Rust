# Unix hosts 写入首段的 macOS arm64 证据

对照原版 `c39c72d`，生产实现 `3eccf7e`，整合检查包含主线 `cc90ec3`。操作系统普通用户运行。真实系统文件仅作只读预览；测试没有安装/连接原版 Helper、提权、写系统 hosts 或刷新 DNS。独立进程实际改写的是临时的 `hosts-fixture`。[原版前审与测试](../../reviews/unix-helper-hosts-writer-pre.md)

| 验证 | 观察 |
| --- | --- |
| `cargo test --locked -p flyenv-hosts` | 15 个测试通过。Unix peer 只接受有测试标记的 0700 目录；真实 socket、独立 PID、临时文件原子 rename。初次准备后无写入，取消/失效/改站点/换 inode 均拒绝；并发消费只运行一次。模拟外部编辑发生在 peer 的写入锁里，CAS 拒绝并保留外部内容。 |
| 超时、退出与 DNS | 把操作暂停到期限之后，独立 peer 拒绝实际发布。替换 peer 进程后旧票仍绑定旧连接、不会送给新 PID。已写入后丢回执只收到一次请求。macOS 夹具报告 DNS 失败后保存仍成功。写入已在进行时退出，按序完成写入、只清本次托管块一次。 |
| `python3 scripts/check-wire.py --write --self-test` | 35 个 DTO/枚举和 51 个模块方法一致，包含 trayStyle 回归。生产 AppContext 返回真实的 writer status，未知票被拒绝；成功样本从同一模块的正式 operation，经独立非提权进程收取。它拒绝额外路径或任意 action。 |
| `nsh check` 与正常产品窗口 | 实际 Site → Open Hosts 可以查看固定文件、域名及预览。未授权时显示原因，三个写入动作不可调用。修正损坏登记后刷新、空清单、关闭/重开、退出均成功。启动前后对比 inode、mtime、SHA-256 一致。截图只包含临时登记的无效域名。[正常窗口](unix-hosts-writer-unavailable.png) |
| 两次独立的正常 AppKit 夹具窗口 | 使用 `nsh run --background` / `nsh test --attach` 执行 `tests/ui/SystemHosts.test.tsx` 的两套操作。只读读取失败、重试、迟到读回均按预期；授权界面中的同步、清空、编辑、取消保留草稿、重新确认后保存均通过。夹具 UI 使用受控状态，磁盘与多进程边界由 Rust 测试独立验证。 |
| Rust 质量检查 | `cargo clippy --locked -p flyenv-hosts --tests -- -D warnings` 通过。 |

从仓库根运行前四项，真实正常窗口用 `python3 tests/ui/verify-system-hosts.py --screenshot /tmp/flyenv-hosts-unavailable.png`。可在普通 NSH 测试目标上运行 `nsh test tests/ui/SystemHosts.test.tsx --target macos`。系统级签名授权、实际 DNS、Linux 和 Windows 的边界见[功能记录](../../modules/unix-hosts-writer.md)。
