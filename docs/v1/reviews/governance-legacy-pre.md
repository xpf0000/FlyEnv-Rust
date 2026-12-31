# 服务治理增补前审 · 原版 etcd 成员与 Temporal UI

2026-12-31，governance_review，macOS，实施前 APPROVED，限下列处置。先独立调查固定原版和历史，发给主执行者后才核对 Rust、复现环境和主清单。两边清单一致。保留[原 36 项计划](governance-plans-pre.md)及最初起点，本轮增量关联 `etcd.server-lifecycle`、`etcd.files`、`etcd.sources` 与 `TM6`。

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 干净。Rust HEAD 为 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f`，本次增补前已有上一轮 294 个文件改动。两仓均查过分支和 HEAD。按 `git ls-files --modified --others --exclude-standard -z` 的相对路径去重排序，每行文件内容 SHA-256、两个空格、相对路径、LF。清单 SHA-256 为 `42a381fa1453fda12263925d00b14c1b5fe7c823af89731964c26436e51ef272`。本次文件未计入。

## 独立清单与依据

原版路径相对 `../FlyEnv/src`。据 `main/utils/RunPath.ts` 和 `ServerPath.ts`，R 为所选运行根，优先非空 `FLYENV_DATA_ROOT`。macOS 默认从 userData 向上两层查 PhpWebStudy，存在即取，否则取 FlyEnv。应用目录为 R/app，配置和缓存分别在 R/server 和 R/server/cache。

1. **etcd 直接接续。** `render/components/Etcd/Config.vue` 与 `fork/module/ETCD/index.ts` 共用 `R/server/etcd/etcd.yaml`。原文件缺失才初始化模板及 `.default`。启动给选中 bin 传 `--config-file`。历史 `4ce79270` 统一为 `fork/util/ServiceStart.ts` 的 spawn，工作目录默认是 bin 所在目录。原模板没有 data-dir 或 wal-dir，成员名为 etcd-flyenv-test。3.7.1 的默认成员因此在 `R/app/etcd/3.7.1/etcd-flyenv-test.etcd`，WAL 在其 `member/wal`。原版不要求导入，也不会因为该目录已存在就另建空库。显式相对路径同样相对 bin。起点[原版实测](etcd-pre.md)和 `tests/parity/verify-etcd-fork-cwd.py` 已覆盖 3.6.14、3.7.1 的默认与相对路径、停后重开和 KV 回读。本次只复核材料。
2. **Temporal 先查安装。** `render/components/Temporal/Index.vue` 运行态才显示按钮，加载中禁重入。点击先调 `fork/module/Temporal/index.ts` 的 uiServerInfo。已存在 `R/app/temporal-ui/ui-server` 即跳过最新版本查询与下载，Windows 带 .exe，原版 version.txt 可缺。UI 版本独立于服务 1.31.2。核实归属后复用已有 PID 或按需拉起，成功才按 `R/server/temporal/config/temporal-ui.yaml` 的端口打开回环地址，默认 8233。
3. **仅缺安装才联网。** 原版按代理设置 GET 一次 `https://api.github.com/repos/temporalio/ui-server/releases/latest`，期限 30 秒。由 tag 和架构精确匹配资产及 browser_download_url，再由 Base.installSoft 优先使用同名缓存。原版不能在查询失败后盲取缓存。403 会使 latest 返回空值，界面回退到“文件下载失败”，红态可重试，父服务保持，浏览器不开。`d3c26164` 明确撤下旧的 temporal-ui 公共目录请求，`0692031e` 明确进度 200 继续等待。核读 `885e2c2b` 删除前 `043533fa41973ca81e9bb3863a99314fb637bbe3` 的 `scripts/temporal-module-test.ts`，含原 URL、禁止旧目录、进度和按钮状态断言。该测试没有证明实际请求次数或本地复用。

## 交换后的边界裁决

**etcd 采用 ADAPT。** 起点 `crates/modules/etcd/src/settings.rs` 及其单测一概拒绝已有默认目录。空目录反例仍成立。仅对正式桌面同一 R、已核验同版可执行文件、原 YAML 未指定 data-dir 和 wal-dir、精确 `R/app/etcd/<版本>/<成员名>.etcd` 的完整旧成员允许原地启动。首次用同一次原版启动与退出日志、程序、版本、配置参数、成员目录和监听信息互证。不得拼接不同时段的成功片段，或单凭文件名和日志认领。核实本用户私有目录、规范路径、无重定向或多链接文件、DB 与 WAL 完整且可重开。未知、占用、与既有私有库冲突等情形不得改库、删库、抢占 PID 或切向空库。显式外部路径仍受保护。保留原 YAML、模板及原 WAL 位置，运行快照延续回环限制。禁止软件卸载连带移除成员。

**最小归属回执符合起点保护。** 依据 [AGENTS.md](../../../AGENTS.md)“保留既有安全与数据保护”，起点 `plan.rs::paths`、`storage.rs::MemberIdentity`、`core/src/release_claim.rs` 已校验版本、目录和数据库身份，`core/src/user_config/server.rs` 已在私有目录记录原配置来源。仅在自有进程健康且双监听归属通过、未取消、目标与身份复核一致时，向本宿主的 `etcd/profiles/<版本>` 原子写入不覆盖的最小归属记录。不得向旧库写接管标记或复制日志、配置、KV、秘密，检查、预检失败和未就绪均不得登记成功。后续以身份核验为准，清日志后仍能重开。已绑定成员缺失、被替换或回执冲突时阻止误建新库。首次证据不足应报告具体归属问题，保留原库。此限制作保护差异记录，不能扩为所有启动都要历史日志。

**Temporal 复用现有正式路径。** 上一轮的 `panel.rs::desktop_bin` 先查同一运行根，再查已绑定私有包。`releases.rs::desktop_helper` 的本地架构、所有权、已有回执检查必须保留。无本地包时 403 符合原版可能结果。不得引入备用接口、额外查询、认证步骤或全局错误改写。

### TM6 最新版本查询失败提示

governance_review 补充裁决 APPROVED。原版 `fork/module/Temporal/index.ts` 第 461–495 行的 fetchUiLatest 捕获请求异常并返回 null。内建模块经 `fork/BaseManager.ts` 第 109–110 行和 `fork/ProcessSend.ts` 第 6–7 行发送 `{code: 0, data: null}`，无 msg。`render/components/Temporal/Index.vue` 第 102–114 行仅在 UI 未装时查 latest，缺 URL 且无错误文案时调用 `I18nT('fork.downloadFileFail')`。第 148–150 行设为红色错误态并显示通知。`lang/runtime.ts` 按当前语言翻译，`lang/zh/fork.json` 和 `lang/en/fork.json` 第 10 行分别为“文件下载失败”和“Download file failed!”。

Rust 起点及本次增补前的 `src/modules/Temporal/Module.tsx` 直接展示桥接错误。同意仅在 Temporal Web UI 的 openPanel 因本地安装缺失而调用 `panel_release.rs::catalog` 时，将 latest 网络请求失败（含 HTTP 403）的界面通知改为上述原文。桥接仍返回原错误码和详情，父服务继续运行，面板按钮恢复可点、红态保留，浏览器不开。只允许用户再次点击重试。不得仅凭错误文本含 403 全局替换，不改请求、缓存或安装顺序。保留其他阶段的真实错误，包括本地安装与身份检查、元数据及来源校验、归档下载与安装、端口、启动、取消和打开网址。

## 复测要求

使用隔离 HOME、标准桌面入口及指向完整独立样本的 `FLYENV_DATA_ROOT`。另以 `FLYENV_POC_HOME` 验证隔离，能扫描到程序也不能据此取得正式数据或 UI。保留用户设置。

- 从正式窗口对已有真实 KV 的 3.7.1 做启动、停服、清日志、应用重开及原键回读。核实原目录、原 WAL、双监听、所选进程与回执。反例覆盖换库、丢库、权限、链接、错误版本、冲突、启动失败、卸载保护和另一私有版本的数据不变。
- 1.31.2 配本地有效 UI，断网首次点击和复点均核实零外部请求、同一面板、有效端口和实际打开动作。缺安装时分别以中英文核实 latest 403 的原文、桥接原错误、单次请求、无安装与开页、红态可重试和父进程保留。用归档下载 403、端口占用和本地校验失败反查没有误换文案。不得跨根取用其他安装。本根已有安装但回执失效或架构错误时，不能用下载掩盖身份问题。

本次仅做实施前源码与历史核查。未接触用户数据，未执行 UI、编译或服务测试，以上场景待实测与后审。
