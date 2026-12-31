# 旧版 etcd 数据和 Temporal 面板回归

2026-12-31 · macOS arm64。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f`。在服务治理 36 项工作包的未提交实现上补验。前后版本依据见[独立增补前审](../../../reviews/governance-legacy-pre.md)。历史 [etcd](etcd/checks.md) 和 [Temporal](temporal/checks.md) 的其他断言继续适用。以下路径里的 R 表示当前桌面运行根，P 表示当前宿主的私有资料目录。

## 从用户报错还原

- 选择旧版 3.7.1 时，原版程序在工作目录中默认使用 `etcd-flyenv-test.etcd`。迁移起点发现同名目录就拒绝启动，报 `requires explicit import`。即使没有日志异常，用户也无法直接接续。
- 上次预览设置了 `FLYENV_POC_HOME`，能扫描旧版服务程序，却不会取得正式桌面数据或面板。缺包后 latest 接口实际返回 HTTP 403 rate limit exceeded。此前应用集成测试的两次真实失败都来自 `network`。本机原有 `R/app/temporal-ui/{ui-server,version.txt}`，版本为 2.52.1。正式桌面已具备优先读取同根已安装面板的路径。本次修正了预览用根及缺包时的错误提示，未更换请求源或引入自动重试。
- 日常调试可使用隔离配置。完整桌面测试在临时 HOME 中设置一套独立的 R 与 P，取消 `FLYENV_POC_HOME`。演示窗口用原桌面根，五个入口仅在当前会话里显示，不保存显隐偏好。真实旧成员只做停机只读预检。下文所有写库、清日志、换包、篡改和卸载反例均在另建的临时样本中运行。

## etcd 原址接续

原版入口为 `src/fork/module/ETCD/index.ts`、`src/fork/util/ServiceStart.ts` 和 `src/render/components/Etcd/Config.vue`。未显式指定 data-dir 和 wal-dir 时，既有默认库落在所选程序旁。新版只为已核实的 `R/app/etcd/<完整版本>/etcd` 和 `R/server/etcd/etcd.yaml` 解析该默认成员，在临时 YAML 指向它，继续使用原 `member/wal`。保留起点的回环限制。新库与已有私有库沿用原私有路径，不把新库写入安装目录。

1. 首次接续要求同一根下的旧成员、归属和权限正确，私有资料不冲突。核对最近一次完整原版调用的参数、版本、目录、单成员、端口、ready 与正常关闭顺序。反向分块读最新日志，识别超过查看器尾部范围的启动记录，不执行或解析成命令。新于该记录的未登记存储不自动接续。
2. 仅对已停止的目标试取数据库及 WAL 锁。读取有界头部，检查 [bbolt 元页](https://raw.githubusercontent.com/etcd-io/bbolt/v1.4.3/internal/common/meta.go)及[初始页上界](https://raw.githubusercontent.com/etcd-io/bbolt/v1.4.3/db.go)，核对文件长度能覆盖所引用的页。依据 [WAL 创建和轮换](https://raw.githubusercontent.com/etcd-io/etcd/v3.6.14/server/storage/wal/wal.go)和[帧编码](https://raw.githubusercontent.com/etcd-io/etcd/v3.6.14/server/storage/wal/encoder.go)检查段名、CRC、元数据及首个快照或轮换状态的记录类型和长度。Linux 同时覆盖 [WAL 文件锁](https://raw.githubusercontent.com/etcd-io/etcd/v3.6.14/client/pkg/fileutil/lock_linux.go)。预检不重放日志、不修库，不承诺检测全部内容损坏。
3. 现有服务控制器拥有启动、停止和失败回收。最终发起进程前复查程序身份。只有进程属于本次启动、客户端健康、peer 与 API 均为自有监听且请求仍有效时，才以不覆盖方式原子创建 `P/etcd/profiles/<版本>/.flyenv-legacy-member`。发布前再次核对程序及成员。回执只记录版本、目录名和文件身份，原库不写管理标记。清空日志以后凭回执核实并重开。
4. 保护差异包括显式外部路径、来源不明、缺少首次证明、内容不完整、路径重定向和身份冲突时拒绝启动。已登记而原库缺失时禁止用空库替代。首次启动虽已产生新日志却未能完成登记时，重试不会跳过失败记录去追认更早的一次成功。须重新具备可核验的完整原版启停记录，或恢复有效原始数据与归属证明。任意外部库导入及损坏恢复不在本次范围内。

[3.7.1 清日志后重开](legacy/3.7.1-reopened.png) · [3.6.14 清日志后重开](legacy/3.6.14-reopened.png)

## Temporal 原版与新版同状态

[原版 Vue](../../../reviews/governance-legacy-pre.md) 的 `fetchUiLatest` 在请求失败时返回空值。用固定原版的实际点击处理、翻译和 Element 消息，测试替身只返回未安装与空查询结果。核对只发生 uiServerInfo、fetchUiLatest 各一次。新版在正式服务页点击，受控离线代理每次拒绝一个到 api.github.com:443 的 CONNECT，拒绝码为 403。该离线反例与上面的真实 GitHub HTTP 403 分开记录。桥接保留原始失败，前端只在 openPanel 尚未取得 URL 且错误码是 network 时采用原版文案。

| 1200 × 800，浅色，1.31.2 运行中 | 原版未能取得版本 | 新版未能取得版本 | 新版本机 UI 启动成功 |
| --- | --- | --- | --- |
| 中文 | [文件下载失败](legacy/original-temporal-zh-failed.png) | [红态和提示](legacy/zh-failed.png) | [恢复正常](legacy/zh-opened.png) |
| 英文 | [Download file failed!](legacy/original-temporal-en-failed.png) | [红态和提示](legacy/en-failed.png) | [恢复正常](legacy/en-opened.png) |

两端消息、面板图标红态、运行行和开关一致。原生窗口还显示宿主控件、悬停背景和浮动入口，原版隔离截图使用短样例路径。分别保留实际截图。未对外部浏览器截图或用户数据归档。

2.52.1 的本地 HTML 和 default 命名空间接口均为 200。另查浏览器实际呈现，同一服务在 Safari 打开 `/namespaces/default/workflows`，Chrome 159.0.8154.113 拒绝了页面内置 CSP 下的两个动态模块导入。见 [Temporal UI #4125](https://github.com/temporalio/ui/issues/4125) 与 [2.58.1 发布说明](https://github.com/temporalio/ui/releases/tag/v2.58.1)。在临时目录单独验证[官方 2.60.1](https://github.com/temporalio/ui-server/releases/tag/v2.60.1)，Darwin arm64 归档 SHA-256 与发行资产一致。Chrome 两次都出现 Workflows | default、Workflow ID 表头和空工作流状态，服务 90807、面板 90955、端口 50126。用户选择保留 2.52.1，用 Safari 查看。未更改产品的系统浏览器调用、浏览器默认项、CSP 或本机已安装组件。


## 复现与结果

完整命令及目录约定见[开发手册](../../../../DEVELOPMENT.md#验证服务治理)。这里记录独立测试进程，不要求复用相同的 PID 或端口。

- `verify-etcd-legacy.py --negative` 用 3.7.1 的 API 和 peer 端口 51877、51878，`--older` 用 3.6.14 的 51960、51961。先用同包的 etcdctl 在原版启动方式下写入测试键并正常停止。点击正式服务按钮，核对两处 PID、监听、原键、原始 YAML 与默认模板。清空输出，退出再进。原 member、数据库及 WAL 目录 inode 保持不变，原库中没有新增 FlyEnv 标记，另一私有版本的样本文件未变。
- 拒绝较晚的不完整启动、错误版本、外部占位、数据库或 WAL 单独加锁、WAL 开头置零。登记后再验换库、链接、同 inode 只剩元页或只剩前两帧、原目录丢失、回执变动和清空日志后回执缺失。恢复样本后能再次启动。运行中触发 Force Delete，仍持有原 PID 和两路监听。
- `--swap` 在输出已追加而就绪等待尚未结束时换入相同版本的另一文件。修复前错误地进入运行态。修复后报告 installation changed，未留下回执、PID 或监听。立即重试报告程序变化，刷新后重试无法核实首启证明。早期探针因二次连接遇编译锁错过了通知，最终在同一次窗口连接完成点击与错误断言。
- `verify-temporal-local-ui.py` 中文父进程 70737、面板 70845、端口 64397，英文父进程 88537、面板 88693、端口 49543。两种语言各两次查缺包仅各发一次请求。补齐原版 UI 后每种语言再点两次均复用原进程且没有出网。非法架构和损坏回执不回退到下载。真实端口占用另由 `verify-governance-web.py` 验证，父服务 92627，两次点击均保持红态及原有监听。
- `nsh test tests/ui/TemporalPanel.test.tsx` 从真实 TSX 按钮进入桥接解码，注入 latest 的 network 403、归档的 download 403、来源及归属错误，逐次断言消息和请求数。归档 403 是桥接反例，没有对上游重新发包。`verify-governance-isolation.py` 在单独私有资料目录能扫描两个桌面程序，未取得其成员或伴随面板，原测试根的文件身份、大小和修改时间不变。
- Rust 的 `cargo test --offline --locked -p flyenv-etcd`、`cargo test --offline --locked -p flyenv-temporal`、`FLYENV_TEST_ETCD_BINS=… cargo test --offline --locked -p flyenv-application --test etcd_service -- --ignored --nocapture` 通过。单独用 `FLYENV_TEST_ETCD_LEGACY_ROOT` 对两个已停版本做只读预检，验证临时归属目录为空。应用集成回归还覆盖私有成员切换、替换、恢复和换库拒绝。
- Linux arm64 和 Windows x64 均运行 `cargo check --target <目标> --offline --locked -p flyenv-etcd -p flyenv-temporal --all-targets` 通过。后续在 [Linux 离线来宾](../../linux/service-governance-legacy.md)重放两个默认成员的锁冲突和重新启动，并验证 UI 2.52.1 连续打开和工作流响应。Windows 仍需在独立桌面根上验证普通盘符、规范路径、成员重开和面板。

## 双向观察

PARITY module.etcd etcd.server-lifecycle etcd.server-lifecycle.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 原版默认库 3.7.1 的 PID 567 → 1058，3.6.14 的 PID 3005 → 4279。清日志、退出重开后原键仍为 retained，库和 WAL 目录身份不变。

PARITY module.etcd etcd.server-lifecycle etcd.server-lifecycle.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 独占数据库或 WAL、原地截断、换库、丢库和隔离根均拒绝启动。进程启动后换包未获回执，两份 PID 和监听均回收。运行时强制删除保留了原进程和成员。

PARITY module.temporal TM6 TM6.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f Temporal 1.31.2 和原桌面 UI 2.52.1 在拒绝出网时两次打开均复用同一进程。Safari 已显示 default 工作流列表。没有再次请求 GitHub。

PARITY module.temporal TM6 TM6.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 缺包重试每次只发起一次查询，父进程保留。中英文提示与固定原版一致。归档 403、来源或身份错误和端口占用保持各自信息，隔离根没有借用桌面 UI。
