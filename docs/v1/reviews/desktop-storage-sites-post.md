# desktop.G05 站点登记与 Nginx 配置独立后审

2026-12-30，独立 reviewer `node_review`。结论 **APPROVED**。范围为 [desktop.G05](../migration/desktop-storage.json) 的 macOS 旧目录直读与站点文件保护，证据等级为 `FIXTURE_VERIFIED`。

## 审查依据

我按[独立前审](desktop-storage-pre.md)和用户提出的直接替换要求，从 FlyEnv 固定提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 核对实际入口。Rust 起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加当时工作区。逐项检查站点相关差异，并对照起点、目录调整前、浏览器存储调整前三份快照和当前工作区，核实清单实现及入口、文件操作、测试等共 32 个文件与[分阶段摘要](../evidence/macos/desktop-storage/changes.tsv)一致。

## 入口与数据保护

- 原版 `Host/HostFile.ts:34–79` 接受明文数组、空白和原编码，`Host/store.ts:55–59` 排序可写回明文。反查 `AppContext::open`、`desktop_storage::site_startup_required`、`hosts/src/registry.rs` 和应用组合层，站点、Web 服务、Tomcat、DNS 与 MCP 复用同一来源。未绑定时已有 Native 登记优先，旧表一旦绑定，来源消失、换目录、链接、重复 ID 或非空损坏均不能退回新空表。读取保留原件，显式保存核对文件身份与原始字节修订，旧表以私有权限写回兼容明文。排序保留非 Web 记录和未知字段。
- 原版 `HostStartupSync.ts` 先读站点再同步，`HostsSettingsController.ts:24–56` 和 `Host/index.ts:552–589` 区分系统发布与私有映射。核对 `split_dns.rs` 和 `store/catalog.rs`，旧 `setup.hosts.write=false` 优先于原生旧开关，解读登记后重新取被动同步选项，保留 IPv6 选择与私有预览。Helper 仍须匹配版本、站点协议及授权根，旧目录不授予系统写入或清理权限。
- 原版 `Host/index.ts:251–299`、`Nginx/Host.ts:108–143,165–290` 和 `Vhost.vue:70–122` 以实际生效文件为编辑对象。核对 `nginx/src/prepare.rs`、`store/vhost.rs`、`vhost/desktop.rs`、`desktop/owner.rs` 和 `batch.rs`。有效通配已加载的唯一文件按 ID 或旧域名去重。改写或移除另核对登记、唯一 server、名称和监听。异主、混杂、跨登记同名、待复核、重定向和独立编辑的文件受保护。只有可确认的 rewrite 随站点变更，主配置和同一通配中的共享引用保留。删除先移出通配，登记提交后清理，失败按身份和修订恢复并保留混合换行。恢复冲突会报告来源与原位置。

## 失败复核与边界

我核对了[合成验证记录](../evidence/macos/desktop-storage/checks.md)、`desktop_data/sites.rs`、固定原版读写器输出、失败及复测日志。地址监听、手动证书 park 子站、主配置共享 rewrite、手写配置四例均先失败，修复后 46 个目录和站点场景全部通过，其中 37 个为站点场景。IPv4 和 IPv6 地址监听保存后可重开。原版 park 子站虽保留 SSL 开关，缺证书对时使用 HTTP 模板。手写配置可保留在通配内，不能确认归属时拒绝删除。另核对了回滚、旧编码、超限、跨进程重开和并发修改反例。库测试日志中 Hosts 120 项通过、3 项条件忽略，Nginx 16 项通过。

原版读时转换明文、损坏另写备份及 #700 批量删除旧文件的操作不在此次直读中执行。对无法安全增量修改的旧配置，包括切换 SSL 需要重建的情况，保留原件并报告冲突。此次审查复核已有合成结果，未另行启动应用或服务，未操作真实用户站点、系统 Hosts、DNS、证书或 Homebrew。未验证真实用户升级、系统授权与运行中 Nginx 热重载。Linux 和 Windows 仅核实交叉编译记录。界面及其他行为包另行验收。
