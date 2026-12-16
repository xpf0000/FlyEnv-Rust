# NTP Server 0.1.7 与 PH18 独立实现后审

审查人 ntp_native_post，2026-12-16，macOS arm64。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，工作树干净。本仓对照 ca6135eb8d43b7873686fc085a5a7d1ad854b59a 后的 diff 和新增文件，采用[前审 NTP01–18](ntp-plugin-pre.md)、[主清单](../modules/ntp-plugin.md)和[宿主 PH18](plugin-host-pre.md)。初审结论 RECHECK_PENDING。

## 阻断和待修正

1. **PH18、NTP01，撤销后旧窗口和轮询仍在。** 原版 src/render/core/Plugin.ts 163–181 只在下一个有效集合中复用版本及代码都相同的项，禁用从集合消失。迁移版 src/plugins/Registry.tsx 遇禁用调用 remove 而忽略结果，src/core/AppModules.ts 的 remove 在 inUse 或 dirty 为真时拒绝清理。NtpServer/Module.tsx 将运行中、保存、下载都列入 inUse。即使 Rust 已停服，旧 UI 快照也会被保留，后续 status 报错不会清掉 running。NtpServer/Versions.ts 的失效下载监听也会继续等待。市场写入前需妥善处理未保存草稿，确认撤销后释放旧入口、定时器及控制器。同版本重装会重置 Rust 服务注册表，保留页面时也须取消旧轮询、刷新状态，避免永远等不到旧任务终态。
2. **PH18，意外失去安装身份时的停服路径。** crates/application/src/plugins/services.rs 的 service_request 对每个请求重读目录。若已启动后清单丢失、损坏或失去资格，新请求会被拒绝，连受管进程的 stop 也不可达。应用退出时仍有 shutdown_services。应验证身份失效时安全回收原有实例，禁止新增启动、文件和扩展访问，避免撤掉 UI 后仍占端口。不能让一次可恢复的目录读取错误随意停止无关模块。
3. **NTP14，失败重试范围有差异。** 原版 src/render/components/Conf/setup.ts 136–181 的 restart 失败后最多共尝试两次。当前公共 ConfigRestarts.ts 仅在 busy 时重试。应核对启动失败后的期望，保留人工停止与过期代次优先级，记录有依据的差异。手动调用 restartSaved 的成功案例不能证明页面保存后 800 ms 调度、追赶后续写入和失败重试。
4. **NTP06、07、15，验收边界。** 目前已核实内存及磁盘目录和 ZIP 命中路径。ReleaseInfo 没有原版的 downloaded 字段，不能将重新校验 ZIP 的成功写作已恢复全部目录字段。原版 ModuleStaticItem 的安装动作由 installed 决定。启动器由现有 /bin/sh 监管，返回的是监管进程的退出状态。信号终止、中文去重、stderr 增量和超过 8192 字节的 stdout 截断尚缺针对性回归。

## 初审过程中已修改

- PH18 原版 PluginManager.ts 720 只在停用时停服。初版 changes.rs 的 toggle(true) 也进入 Services::replacing，导致重复启用停止运行中的服务。修订版直接编辑启用状态，ntp_flow.rs 增加重复启用前后 PID 相同的断言。
- PH18 原版 PluginManager.ts 930–957 先检查新清单、入口、版本，再停旧服务。初版在 commit_package 解析新清单之前就停服。修订版 validate_package 在停止前及提交时各检查一次。应补旧版运行时送入坏入口包，核对 PID、端口和旧安装状态没有改变。原版历史 b7129508 及被删除前的 043533fa scripts/plugin-manager-test.ts 256–305、535–551 另有停服失败后保留状态、成功升级与卸载各停一次的断言。
- NTP15 初版在旧服务停止前记录日志长度，旧服务退出追加内容会混入下一次启动失败提示。修订版在 stop 返回后重新读取两份文件的 EOF。占用端口时已经回归旧 stdout 不回显，建议再补旧服务退出追加诊断的场景。

## 核验记录

- **本次独立执行。** 从主仓根运行 `cargo test -p flyenv-ntp-server --offline --locked --lib -- --skip official_catalog_install_cache_reinstall`，12 通过，1 过滤。覆盖目录排序、路径与收据、无配置只读、冲突保存和链接、精确 URL 及摘要、并发合并、取消重试、归档根、异版进度和受管卸载。未自行启动应用、NSH 或服务。
- **独立内存探针。** Node 配合相邻原版 TypeScript 转译实际 AppModules.ts、Registry.tsx，以简化 signal 和 createNtpModule 状态模拟。先发布一条有效 ntp-server，再发布空列表。空闲时 dispose 调用一次、入口删除。运行、下载、保存、dirty 四种均 dispose 零次且仍可见。连续两次有效快照只构造一次，缺乏区分重新安装和普通刷新所需的信息。此项测的是控制器逻辑。
- **已读主流程执行记录。** ntp-live.log 首次卸载在 LICENSE 保护处失败。修订后的 releases.rs 在收据记录 LICENSE、README.md、server.example.json 和 flyenv.example.json 实际存在项的文件指纹，managed_zip.rs 在删除前及隔离后再检查。ntp-live-recheck.log 通过，实际 GitHub 目录两项、0.0.3 arm64 包 2501342 字节，SHA256 为 17a8e14797b84a0592b65145619cb7b74a7af0829d157d21560e63ada0b44f78。重开后的缓存重装和再次卸载通过。
- **已读主流程宿主记录。** ntp-market.log 中 approved_ntp_package_and_host_lifecycle 通过，含占用端口诊断。核对 crates/application/src/licensing/market_flow/ntp_flow.rs 的隔离许可、真实插件归档、下载和回环 UDP 断言。三种模式分别验证当前时间、偏移后持续走时和冻结，重启后拒绝旧代次。禁用、同版重装、退出重开及卸载后重新绑定端口，插件卸载后保留配置和软件。ntp-wire.log 匹配 64 个 DTO 或枚举、496 个方法，扩展样本是构造的 Progress，需区分真实调用。
- UI 尺寸、语言、主题和图像差异由独立视觉审查核对。此处只审查前后端衔接及相关生命周期。未涉及其他平台、构建第三方程序或修改系统授时。

## 后续复核

- **PH18 清单损坏时回收已复核。** 新版 Catalog::read 和 service_request 在读取有效报告发现失去资格后释放读取锁，reconcile_services 取得写锁并重新读取磁盘，避免旧报告误停新安装。最新 ntp-market.log 的真实工作流 22.33 秒通过。对照 ntp_flow.rs 的新增步骤，运行中临时把插件的 plugin.json 改为 {}，拉取 plugins.catalog 后 status 被拒，旧端口可重新绑定。还原后再次启动及卸载通过。若 plugins.json 无法解析导致 inspect_report 整体返回错误，身份重验路径仍会短路，需单独验证已持有进程的安全停止。
- **NTP08 发现阻断问题，初始化写入前缺少受管目录身份复核。** 本次另以 rustc 链接 359f82849b8ad86b 的实际 NtpModule 和同一构建的 ConfigProvider。测试只在临时目录执行 NtpModule::new 和 read，没有启动服务。构造后保留原目录并改名，在旧位置创建指向临时空目录的链接。read 返回错误，但链接目标内已出现 config.json。原位重建另一个普通空目录时，read 返回成功，替换目录也生成 config.json。两种测试数据和临时可执行文件均已清理。document.rs 在 NamedTempFile::new_in 和 persist_noclobber 之后才检查文件身份。应在初始化、日志新建、版本目录创建和偏好保存前核对原目录身份及持有的 instance.lock，补链接与同名普通目录替换断言。

## 两处阻断的第一次复测

- **PH18 前端撤销修正通过。** 独立运行 `node tests/architecture/plugin-replacement.cjs`，实际 AppModules、Registry 和市场 controller 通过脏草稿阻止操作、变更失败保留原实例、同版本重装仅清理一次、旧对象不能撤销新对象、停用、重启用、已提交但返回 false 以及不同 ID 隔离等断言。先前的独立探针再次执行，运行、下载、保存、dirty 四种 stale 快照在已撤销后均 dispose 一次并从列表消失。普通重复读取相同快照仍复用实例。
- **NTP08 配置误写已修正，NTP03 直接扫描发现同类遗漏。** 同一离线命令现通过 13 项。链接实际 3ff757217b202029 的 NtpModule 另做隔离复测，依次将已加载模块的数据根换为链接、同名普通目录或将 instance.lock 改名后原位建立新锁。之前的配置初始化探针均返回失败且没有生成 config.json。只读 getSettings、保存、偏好、受管文件清单、日志及清空、安装、确认卸载与 scan_report_in_batch 同样拒绝访问。直接 scan 和默认 scan_in_batch 仍会创建 packages，遇到链接返回失败，遇到普通目录和替换后的锁时返回成功。需补 discovery.rs 的直接入口检查。

## 两处阻断的最终复测

**本次复核结论为 PASS，范围限于 PH18 旧实例撤销和 NTP03、08 直接入口的目录替换问题。** 上文的初审状态保留作修复记录。其余差异与待验证场景独立跟踪。

- 再次执行上述离线 Rust 命令，13 项通过，1 项联网用例过滤。swapped_root_or_lease_cannot_receive_new_files 新增两种目录替换后 scan 拒绝且目标仍空的断言。另执行 `cargo build -p flyenv-ntp-server --offline --locked`，独立 rustc 探针链接 538fe07dbfec7bb7。对软链接、同名普通目录、仅替换锁三种场景，前述直接调用全部返回错误，包含 scan、默认 scan_in_batch 和 scan_report_in_batch。三次均未生成 config.json 或 packages。临时数据和探针已移除。
- 再次执行 `node tests/architecture/plugin-replacement.cjs` 通过，包括已撤销设置页忽略迟到读取、抑制旧保存成功和失败提示。未修改产品代码，未重复启动应用或服务。
- 核对 provider 默认方法和直接入口。偏好保存、版本安装和目录发布在获取相应锁后复查受管根，卸载回调在处理运行实例前复查。启动在旧服务停止后重新确认二进制及配置，再创建临时目录。状态、取消和停服不依赖再次建立受管文件。未发现其他直接调用时绕过身份检查并创建文件的入口。
- 并发边界只做源码核对。GitHub 等待结束后重验 cache 的规范路径及设备和 inode，标签落盘后才在任务锁内重验模块根与锁。若等待期间只替换 instance.lock 且原 cache 未变，未证明会阻止标签写入。以上探针覆盖调用前已经发生的替换，不证明检查与写入之间的任意并发替换都被拦截。
