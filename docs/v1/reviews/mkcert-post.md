# MkCert 独立后审

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，工作树基于 597039a。mkcert_post 首审要求修改。复核范围为 Rust 事务、凭据、版本、HostModule、桥和 TSX，单独记录原生视觉结果。

| 首审发现 | 修订与验证手段 |
| --- | --- |
| 相同默认路径掩盖 AutoSSL 切换 | 站点摘要包含原始路径、AutoSSL、启用状态和名称。确认重新加载，写入沿用最新 revision。站点测试覆盖切换与路径变化。 |
| 关闭 HTTPS 的旧记录可能指向无关文件 | 按站点排除 CAROOT 和应用保留目录。目标要求单链、无符号链接、已有文件类型正确。多证书链和加密私钥拒绝覆盖。 |
| 确认时凭据可能已替换 | 发布完成后保存文件身份，确认前重新检查父目录、设备、inode、时间与长度。按行保留签发结果及 HTTPS 错误。 |
| 站点过期中断整批 | 页面传 id 和摘要，后端独立检查每一项。删除、改名或改路径的行返回失败，其余仍执行。 |
| 准备中取消仍发出命令 | 分开准备与启动，取消时丢弃票据，任务执行需要相同票据及明确确认。测试使用临时脚本记录调用，未运行真实信任安装。 |
| 正在使用的受管程序可卸载 | 租约和卸载共享操作锁，核验后持有至 PTY 关闭。测试同时持有两份租约，验证另一个版本可独立移除。 |
| 丢失首次启动回包 | 同一票据发起只恢复的请求，不重新执行。收尾和确认可重试。 |

结果仍需独立复查。真实系统信任、Finder 和 MCP 未验。

## mkcert_post 独立复查

在 597039a 工作树重新检查 Rust、TSX 和测试实现，核对本机 mkcert/task.log 的 10 项通过、confirm.log 的 1 项通过及 clippy2.log 的成功退出。以下是现有证据复核，未再次运行编译、NSH 或系统信任安装。原版参见 [独立前审](mkcert-pre.md)。

1. AutoSSL 切换已修正。composition/mkcert.rs 的 target 将原始双路径、use_ssl、auto_ssl、名称、域名与 id 纳入 revision。enable 使用最新站点重新计算，保存仍由 HostModule 核验整个文件版本。stale_confirmation_preserves_new_auto_ssl_and_paths 测试切换、别名、显式填写相同回退路径及站点消失，验证没有重配或改写。
2. 非证书覆盖已修正。task.rs 先排除 CAROOT 与本应用中该站点 CA 目录之外的路径。batch.rs 再拒绝保留名、链接、非普通文件，按证书和私钥类型分别在临时副本上用 OpenSSL 检查，拒绝 CA 证书。reserved_names_and_non_credentials_are_never_replaced、signing_never_follows_output_links_or_parent_replacements 和真实隔离签发测试覆盖普通数据、路径置换、双路径交换和 CA 证书。
3. 确认前替换已修正。Outcome 不向界面传递文件身份。confirm 在调用 enable 前逐项 check_published，失败只写该项 HTTPS 错误。isolated_batch_keeps_successful_sites_without_touching_system_trust 以相同内容换 inode，并另测原地覆盖，确认检测变化且另一项仍可单独读取。
4. 单项过期已修正。Task.ts 提交每行 id 和 revision，Tasks::prepare 对过期项收集失败后继续。finish 把这些失败追加到待确认的签发结果之后，confirm 只遍历已准备的站点。测试覆盖单个已删除 id。过期与正常项混合的执行顺序通过读代码核对。
5. 准备时取消已修正。TSX 等待 prepare 后复查取消标记，再决定 discard 或 openTerminal。no_launch_after_discard_and_reconnect_is_idempotent 用脚本标记验证废票据、恢复请求、无确认请求均未启动命令，已启动后取消会回收 PTY。
6. 卸载互斥已修正。provider.rs 的 lease 与受管删除共用 operation 锁，按 bin 计数，finish 在关闭终端后释放。removal_waits_for_the_last_lease_of_that_installation_only 验证同一版本两份租约及另一版本的独立删除。
7. 首次启动回包丢失已增加同票据恢复。上述终端测试核对同一 id、一次脚本执行、重试收尾与重复确认。TSX 对首次错误发起一次 resumeOnly。若该次恢复也发生通信异常，当前 catch 仍会把未知状态视作启动失败，可能丢失正在运行的任务。需区分明确不存在与暂时断连，并保留后者的恢复入口。

另需补足原版 bad name 回归。当前隔离签发用例的第二项写入普通文本 old cert 和 old key，修订后的旧文件保护会在准备阶段拒绝该项。现有断言证明部分失败及原件保留，尚不能证明真实命令报错后仍继续后续签发。以上两项已反馈主代理。AppKit 视觉结果另审。

## mkcert_post 最终复核

上轮两项遗留问题均已关闭。本次核对更新后的源码及 macOS 测试输出。

- 连续断连。Task.ts 保留已派发请求的票据。首个启动回包和首次恢复回包均丢失时，控制器进入 disconnected。用户取消会先以同一票据恢复，取得原终端 id 后再取消并确认。明确返回 terminal.session_missing 时按启动失败收尾，该分支已从 Rust 的 missing、桥的 BackendError 到 TSX 逐段核对。ui2.log 显示 tests/ui/MkCertTask.test.tsx 两项通过。模拟桥断言只有首次请求允许启动，后两次均为只恢复，最终只对恢复到的 id 收尾。另一个用例确认准备中取消仅发出 prepare 和 discard。
- 真实命令部分失败。batch.rs 的 isolated_batch_keeps_successful_sites_without_touching_system_trust 移除了第二项预置的无效文件，先断言脚本恰有三行，再用隔离 HOME 和 CAROOT 运行。first.test、bad name、*.third.test 得到成功、失败、成功。失败项没有输出，前后两项都通过证书与私钥配对检查。更新后的 task.log 所列 10 项通过，包含该用例。

本次后审范围内七项发现均已处理。未修改系统信任，真实信任安装、Finder、MCP 和独立视觉验收不在本次结论内。

## mkcert_visual 视觉首审与复查

依据固定原版 Certs.vue、共享 app-base-el-card 样式和[原版实拍](../evidence/macos/original/mkcert/VISUAL.md)，核对 verify-mkcert.py 的 17 张 AppKit 图。1200 点英浅、900 点中深的站点卡、混合结果、确认页和 800 点中深的生成按钮均未见裁切。首审两种语言下固定 426 点的下拉框都截断了可执行文件路径末尾。Certs.tsx 改按最长路径和窗口宽度计算后，复拍 en-options 与 zh-CN-options 均完整显示 runtime/mkcert 和 second copy/mkcert。长 CAROOT 依原版单行省略，三个尺寸均保留路径、安装 CA 和全部生成，测试核对了完整路径的辅助功能标签。

暗色卡片底色原版 #282b3d、新版 #242635，新版部分文字稍粗，留公共主题复核。Service 受管与失败行、Static 已安装和确认页终端内容的两组数据不同，仅核对布局。Homebrew、无版本、签发中取消及英文空态仍缺新版同态图。复查使用主代理提供的实拍和日志，未另启 NSH。
