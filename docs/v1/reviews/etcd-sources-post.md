# Etcd 版本来源独立后审

**APPROVED**。审查人 `/root/etcd_sources_post`，行为 `etcd.sources`，复核提交 `32db1fe164927d9bc275342c12fa64eefeab71aa`。本次通过范围为 macOS Etcd 的 Static 预编译包、受管卸载和普通 Homebrew 行接入。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。按[前审 E1–E7](etcd-sources-pre.md)与[实测记录](../evidence/macos/etcd-sources.md)复核。原版代理设置、缺失管理器引导、升级、旧版本清理与 MCP 消费者另验。初审的五项发现保留在下方。

## 返修复核 32db1fe

1. **E4 确认与实际目标。** `Snapshot` 的摘要涵盖 packages 根、版本目录的设备和 inode，以及收据和程序文件的指纹。StaticController 在异步确认前同时捕获版本和 `removalIdentity`，Etcd 弹窗重读目录并核实，只有一致才显示强删。普通桥要求确认、精确短语和身份。Rust 在同一个服务操作锁内复核快照，确认运行实例的实际 bin 和启动身份，停服前再验一次，完成后检查子进程并在移动前重新核实。移动后的目标不匹配则保留文件并返回位置。替换根目录、有效目录置换再刷新、无身份和旧身份请求都有拒绝断言。真实 3.7.4 测试对同内容收据进行替换，刷新前后旧确认都失败，PID 15630 和 bin 保留。随后显式停止、卸载并核实成员数据库仍在。
2. **E4 缺失程序。** `snapshot` 要求程序存在、受管、可执行且与收据一致。失去 bin 后刷新清除 installed、managed 和移除身份，直接删除也失败，目录与成员数据保留。由 StaticTable 分支可见此时只显示 Install。临时读权限失败可保留原状态，但不签发移除身份。未增加缺 bin 专有入口。残留目录存在时共享 Transfer 会拒绝覆盖，未验证原地修复。
3. **E4 失败与清理。** 移动前失败返回错误，不会调用 `forgetRemoved`。原路径已移走后，以移动为卸载提交点，单列垃圾目录清理。受限子目录测试验证返回残留路径警告、扫描修订增加一次、原路径消失、目录刷新撤掉安装标记且原凭据不可重放。前端对已提交结果显示警告并继续处理备注和刷新。这是新版分阶段清理的适配。测试在 Rust 层复现了权限失败，尚未实拍对应窗口警告。
4. **E4 选择恢复。** 安装表以待处理的删除记录关联新扫描，保存前在偏好队列再次检查已有选择。Node 调度探针涵盖旧扫描晚到、后来用户选择、无剩余版本、扫描失败和回退写失败后的重试。普通窗口五次启动，先删除当前 3.7.4 并切至 3.6.14，重开后再次安装 3.7.4 并删除这个非当前版本。两次删除后都检查选择、目标备注与保留备注，最终重开仍为 3.6.14。
5. **E2 缓存。** 空数组不再设置已加载，NSH 探针检查重入后再读成功，并断言确认期间修改行对象不会替换已捕获的版本与身份。磁盘目录改用 `versions-mac-arm64.json` 和 `versions-mac-amd64.json`，仍仅持久化非空列表一小时。体系结构分支经源码核实，本机实测为 arm64。

**复核依据。** 独立审阅本地日志和实际测试源码，未另行运行 Cargo、GUI、下载、安装或删除操作。`dist/.v1-work/etcd-id-final.log` 记录 13 个单元测试和 1 个普通集成用例通过，两项真实用例默认忽略。`etcd-id-live.log` 记录单独执行的缓存 ZIP 及运行中替换收据用例通过。完整联网下载沿用此前实测。`etcd-scheduling.log`、`StaticController.test.tsx.log` 和 `etcd-post-clippy.log` 分别核对调度、页面控制器和 Clippy 结果。`/tmp/flyenv-source-appkit.dqK9mxxA/run.log` 核对双版本窗口流程。`/tmp/flyenv-server-rows.UT36CuFc/run.log` 记录 Etcd 仅 Homebrew、其他三个模块各两种来源通过。结合脚本核对普通窗口取消、macOS 短命令剪贴板、确认参数、隐藏终端和各一次安装与卸载。该测试使用私有管理器，系统包写入未验。共享会话准入与回收见[公共复审](homebrew-mutation-post.md)。

## 初审 CHANGES_REQUESTED

以下为 `4a86e9e..424ba2ccf075717bad9df0702fc53d76357d5926` 的原始发现和当时的证据边界，行号对应返修前版本。

1. **E4 高，确认时的目录身份没有贯穿停服和删除。** 原版 `63e1377a` 的 `delDialog.vue` 在打开时取得目录快照。`VersionDeleteOperation.ts` 先复核再按 bin 停服，`ManagedVersionDirectory.ts` 在删除前再次核对根目录和版本目录的路径、设备号、inode 与实际 bin。原版 `scripts/version-delete-test.ts` 断言目录置换后拒绝，以及归属失败不得进入停止。新版 `src/modules/Etcd/Module.tsx:50–68` 在确认后按版本重新查行，停服校验只认服务运行计划中的 bin。`VersionRemoval` 携带版本、布尔值和短语，`packages.rs:175–206` 以最近一次 catalog 覆写的快照为准。仅收据被更换时，仍可能先停服再报归属错误。目录被另一有效安装替换并由独立请求刷新 catalog 后，旧确认可指向后来安装。根目录的 `directory_id` 只检查可解析，未同原值比较。应绑定打开时的不可变身份，停服前和实际删除前都校验，覆盖更换收据、换目录后再次查目录、换根及未变更的正常路径。拒绝时断言原 PID 和新旧文件都保留。
2. **E4 高，缺失 bin 的目录可以从后端强删。** `packages.rs:63–76,117–123,429–446` 明确允许 `bin = None`，再次刷新后 `managed=true`。单测 `missing_binary_rechecked_before_deletion_and_member_data_survives` 期望刷新后成功删除。普通桥接的精确短语无法替代原版的实际 bin 归属检查。同时，界面因 `discovery.rs` 无已验证行而在点击卸载时报告安装改变。原版 `ETCD/index.ts:109–117` 与缓存命中时的 `syncStaticInstalledFlags.ts` 按 bin 是否存在决定安装标记。`VersionManager/static/index.vue:183–191` 只有一枚操作按钮，`ModuleStaticItem.ts:39,71` 只对已安装项调起删除弹窗。因此缺 bin 刷新后应只显示 Install，禁止强删，不加手动定位入口。手动定位仅属于已打开或旧行尚能进入的删除弹窗第一层，归属检查失败时隐藏强删。复验缺失、断链、伪造收据和目录中其他内容保留。
3. **E4 高，提交与清理失败混在一起。** `packages.rs:195–212` 将整个目录移到临时目录后推进扫描 revision，若内部受限目录令 `trash.close()?` 失败，则原路径已经消失，内存 catalog 仍保留旧项，前端收不到执行独立刷新所需的结果。原版对权限失败不得误报、不得清备注，提交后的独立刷新失败不得重放删除。需区分失败发生在移动前还是移动后，明示未清理内容和恢复路径，保证状态与实际路径一致。用临时受限子目录验证页面、磁盘、备注和重开结果。
4. **E4 中，删除当前版本后的回退未覆盖。** 原版 `VersionDeleteController.ts` 在刷新后执行 `Module.ts:126–153` 的 `resetCurrentVersion(true)`，原选择失效且有可用版本时选取首个有效项并保存。新版 `VersionPreferences.forgetRemoved` 清空该选择，`ModuleInstalledItem.ts` 对存在 `confirmedSelection` 的服务只使用匹配行。现有窗口只验证无其他已装版本时的清空。需复验两个真实版本下删除当前与非当前，保留其他备注，重开后核对选择。若采用显式选择策略，应记录此差异的裁决。
5. **E2 中，空目录重入和缓存记录。** 原版 `VersionManager/static/setup.ts` 列表为空时重入再取。`StaticController.refresh` 对空数组也记为已加载，重入不再取数。补空结果后离开再返回的成功恢复测试。`releases.rs:72–109` 持久化 `cache/versions.json` 的字符串数组，仅按非空、有效版本与一小时期限判定，未存架构。实测文档称目录按体系结构缓存，实际按完整 URL 区分架构的是内存摘要。磁盘列表不应在另一架构下直接被视为已核准的发行清单。

## 已核实的路径和证据范围

- **E1、E2** 原版 Etcd 五页，Static、Homebrew、发布链接和刷新在正常模块接入。来源随模块实例保留。已读 `verify-etcd-sources.py` 的跨页与重开断言。实拍 [手动处理](../evidence/macos/etcd/etcd-versions-manual.png) 与 [精确确认](../evidence/macos/etcd/etcd-versions-confirmed.png) 恢复双层处理和危险色，第二层与[原版目标](../evidence/macos/original/etcd/original-etcd-versions-confirmed.png)均可读。视觉复审另见[对照](etcd-sources-visual.md)。刷新时本地收据独立核实，单行权限异常不应清除其他行。实际下载中离开并返回、过期缓存及代理失败仍需验证。
- **E3** 只走 macOS 预编译 ZIP。核对原版 `ETCD/index.ts`、`Base/index.ts:715–752` 与新版 `releases.rs` 的 POST、来源、版本和超时。新版绑定上游标签、对应资产、校验清单和可用的发布摘要，坏缓存触发重取，暂存验证服务器版本后才发布。实测记录区分真实网络、预置归档与应用重开，包含初次超时和中断。重新启动后先访问发布方验证摘要的离线差异已写明。原版使用 `getAxiosProxy()`，新版共享 HTTP client 未显式接入 FlyEnv 代理设置，待共享链路核实。没有发现本地构建或新增来源。
- **E4** 已读常规路由、服务运行时拒绝直接卸载、私有成员数据库保留、错误输入、回退取消以及重开后按目标清备注的测试。当前窗口证据支持正常路径，不能据此关闭上述身份和失败边界。
- **E5、E6** `EtcdModule::package_catalog` 只登记单一 etcd 公式，无额外搜索或 tap，无 MacPorts。读取 `full_name`、稳定版本与安装数组，短命令与确认执行参数分开。已读 `server_package_rows.rs` 隔离命令次数断言。实际系统变更没有在本次审查中执行。原版单公式错误可返空，新版展示诊断。缺失管理器引导、升级、清理与会话回收按[公共后审](homebrew-mutation-post.md)等共享工作另验。
- **E7** 固定原版 `mcpToolMetadata.ts` 包含 Etcd，`MCPTools.ts` 的安装调用 `installSoft`。本次 diff 未见 MCP 查询、安装、同路径状态同步与错误回执的验收，保持开放。
