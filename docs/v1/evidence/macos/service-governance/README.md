# 服务治理的正式入口和实测

2026-12-31，macOS 15.0.1 arm64，NSH 0.8.1。原版 FlyEnv 固定在 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。Rust 从干净的 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 开始，验证对象是加上本次改动的工作区。验收中的 revision 是这个起点。后审摘要另绑定实际文件内容。

[原版入口、历史修复与计划处置](../../../reviews/governance-pre.md) · [36 项双向计划](../../../reviews/governance-plans-pre.md) · [平台范围](../../../reviews/governance-platform-pre.md) · [暂停与退出](../../../reviews/governance-exit-pre.md)

## 模块与验收入口

| 正式入口 | 窗口服务样本 | 本轮安装包 | 真实版本目录行数 | 断言与观测 | 等状态整窗 |
|---|---|---|---:|---|---:|
| [Consul](../../../modules/consul.md) | 2.1.1 / 2.0.3 | 2.1.1 zip | 7 | [38 项](consul/checks.md) · [8 项双向](consul/parity.md) | 27 |
| [etcd](../../../modules/etcd.md) | 3.7.1 / 3.6.14 | 3.7.5 zip | 3 | [38 项](etcd/checks.md) · [7 项双向](etcd/parity.md) | 27 |
| [R-Nacos](../../../modules/rnacos.md) | 0.8.6 / 0.7.10 | 0.8.10 tgz | 4 | [35 项](rnacos/checks.md) · [8 项双向](rnacos/parity.md) | 27 |
| [Temporal](../../../modules/temporal.md) | 1.31.2 / 1.30.6 | 1.33.0 tar.gz | 20 | [32 项](temporal/checks.md) · [7 项双向](temporal/parity.md) | 33 |
| [Temporal CLI](../../../modules/temporal.md) | 1.8.1 / 1.7.3 | 1.11.0 tar.gz | 12 | [31 项](temporal-cli/checks.md) · [6 项双向](temporal-cli/parity.md) | 21 |

前审逐个核对 Vue 入口、共享样式、子组件、fork 和历史脚本。五个入口各自选版本、编辑备注并保留版本源和任务。运行互斥是每个模块自己的约束。Temporal 不把 CLI 的开发服务当成随主服务启动的依赖。分类位置见[首次进入](category.png)。etcd 有独立错误日志页。R-Nacos 的两路日志和 Temporal 的配置、日志在卡头内切换。CLI 的页面只展示 stdout，MCP 仍能枚举 stderr。

### 对照窗口

| 模块 | 1200×800 英文浅色服务表 | 800×600 中文深色 | 1480×800 中文浅色运行中 |
|---|---|---|---|
| Consul | [原版](consul/original.png) · [新版](consul/native.png) | MacPorts [原版](consul/original-port.png) · [新版](consul/native-port.png) | [原版](consul/original-running.png) · [新版](consul/native-running.png) |
| etcd | [原版](etcd/original.png) · [新版](etcd/native.png) | 错误日志 [原版](etcd/original-tab4.png) · [新版](etcd/native-tab4.png) | [原版](etcd/original-running.png) · [新版](etcd/native-running.png) |
| R-Nacos | [原版](rnacos/original.png) · [新版](rnacos/native.png) | 日志 [原版](rnacos/original-tab3-1.png) · [新版](rnacos/native-tab3-1.png) | [原版](rnacos/original-running.png) · [新版](rnacos/native-running.png) |
| Temporal | [原版](temporal/original.png) · [新版](temporal/native.png) | UI 配置 [原版](temporal/original-tab2-1.png) · [新版](temporal/native-tab2-1.png) | [原版](temporal/original-running.png) · [新版](temporal/native-running.png) |
| Temporal CLI | [原版](temporal-cli/original.png) · [新版](temporal-cli/native.png) | 配置 [原版](temporal-cli/original-tab2.png) · [新版](temporal-cli/native-tab2.png) | [原版](temporal-cli/original-running.png) · [新版](temporal-cli/native-running.png) |

原版用固定版本的真实 Electron/Vue 组件和共享样式，外部 IPC 换为匹配状态的测试数据。新版使用 App.tsx 正常入口，运行画面来自隔离的正式程序。另测 960 和 961 点的英文服务表。三种主窗口含空表、两版本和异常行、运行、Static、各适用管理器以及全部文件页，常宽另有菜单。135 对完整窗口的文件摘要见 [windows.csv](windows.csv)。保留上表 15 对原始图片，其他状态可按下方命令重建。运行中进程、时间和临时路径会变化。

`check-governance-layouts.py` 按状态测卡片、分组及表格位置，在统一色彩空间比较采样色，并检查多余的选中填充。135 对通过，测点最大偏差 0.5 pt，sRGB 单通道最大差 3。图标在原始 2× 窗口裁框内按可见前景复查。另通过原生控件几何检查 959 点折叠、960 点展开并保留组内距、961 点展开和手动折叠。上述结果限实际测点。字体栅格、原生文件面板、焦点反馈与系统菜单仍由平台实现。[公共面板按钮约定](../file-tools-and-panels.md)保留 32×32 居中 20 点图标，原版各页的实际点击框有差异。

## 复现条件与命令

从本仓库根运行。使用独立安装的 NSH、Swift、Rust、Python 和原版相邻仓库的前端依赖。窗口脚本串行运行。窗口、剪贴板、系统文件选择和 Finder 测试需前台图形会话。Finder 验证还需 UI 自动化权限。不要把测试指向日常数据根。下面各目录指独立临时目录，二进制和归档分开准备。

- `RELEASES/<模块>/<版本>/<程序>` 为上表窗口两版的官方可执行文件。程序名按表依次为 consul、etcd、rnacos、temporal-server、temporal。另放 `RELEASES/temporal-ui/ui-server` 和随包的 `version.txt`。etcd 的持久性验证还使用同目录客户端 etcdctl。R-Nacos 的实际切换用 0.8.9 与 0.8.6，需另放 `RELEASES/rnacos/0.8.9/rnacos`。0.7.10 忽略 SDK 与控制台的 HOST，只用于版本发现或禁止监听的沙盒。初始化只复制测试所需文件。
- `DIST` 的归档名为 `consul-2.1.1.zip`、`etcd-3.7.5.zip`、`rnacos-0.8.10.tgz`、`temporal-1.33.0.tar.gz`、`temporal-cli-1.11.0.tar.gz`。首次联网、旧缓存、损坏重取分别用独立根。版本目录为本次快照，在线首项会更新。
- `SHOTS`、`ORIGINAL`、`RECOVERED` 分别存原生图、参考图和修复后的归档。选择单项时，验证脚本支持 `--module consul` 等目标。未指定时按内置清单遍历。

```sh
python3 -B tests/parity/original-renderer/governance-probe.py --screenshots-dir "$ORIGINAL" --full
python3 -B tests/ui/verify-governance.py --screenshots-dir "$SHOTS" --full --actions
python3 -B tests/ui/verify-governance-running.py --releases "$RELEASES" --screenshots-dir "$SHOTS" --restart
python3 -B tests/ui/verify-governance-discovery.py --screenshots-dir "$SHOTS"
python3 -B tests/ui/verify-governance-discovery.py --screenshots-dir "$SHOTS" --breakpoints
python3 -B tests/parity/check-governance-layouts.py --original "$ORIGINAL" --native "$SHOTS"
python3 -B tests/ui/verify-governance-panels.py --screenshots-dir "$SHOTS" --paths --documents
python3 -B tests/ui/verify-governance-panels.py --screenshots-dir "$SHOTS" --finder
python3 -B tests/ui/verify-governance-bindings.py
python3 -B tests/ui/verify-governance-packages.py --screenshots-dir "$SHOTS"
python3 -B tests/ui/verify-governance-releases.py --screenshots-dir "$SHOTS" --archives "$DIST"
python3 -B tests/ui/verify-governance-releases.py --screenshots-dir "$SHOTS"
python3 -B tests/ui/verify-governance-releases.py --screenshots-dir "$SHOTS" --damaged-cache --keep-archives "$RECOVERED"
python3 -B tests/ui/verify-governance-persistence.py --releases "$RELEASES"
python3 -B tests/ui/verify-governance-persistence.py --releases "$RELEASES" --relative-sqlite
python3 -B tests/ui/verify-governance-web.py --releases "$RELEASES" --screenshots-dir "$SHOTS"
python3 -B tests/ui/verify-governance-consumers.py --screenshots-dir "$SHOTS" --releases "$RELEASES"
python3 -B tests/ui/verify-governance-consumers.py --screenshots-dir "$SHOTS" --releases "$RELEASES" --visibility
python3 -B tests/ui/verify-governance-mcp.py --releases "$RELEASES"
python3 -B tests/ui/verify-governance-stop.py --screenshots-dir "$SHOTS" --releases "$RELEASES"
for lang in en zh; do
  python3 -B tests/ui/verify-governance-failures.py --lang "$lang" --screenshots-dir "$SHOTS" --releases "$RELEASES"
done
```

首次安装在没有 current 的偏好下从版本页操作，核对磁盘、实际选择及下游读取。故障与恢复测试只对本轮创建、核对过路径和进程身份的子进程发信号。版本计次、失效程序、PATH 与别名使用可辨识的隔离程序。Homebrew 和 MacPorts 使用受控前缀及管理器替身，终端、复制、拒绝和命令顺序走原生代码。没有修改日常包管理器。托盘路径验证的是应用动作调度和服务效果。MCP 通过真实适配器直接调用，没有开放网络服务。

## 系统结果与限制

- 各模块实测记录给出启动组、托盘、MCP、故障重试、持久性和超时过程的 PID 与端口。启动成功后主动终止服务，中英文均能重新启动。用户不需要关闭常驻退出码通知。启动阶段的真实错误仍走顶部消息，分别验证悬停、手动关闭和自动消失。旧日志不拼到新一次启动的诊断。
- 受管命令只操作独立的 HOME。输入别名后分别启动 Bash 和 Zsh，验证解析到相同文件，删除绑定保留程序。所有模块的版本信息、同路径别名去重和异常项重试分别通过冷扫、重开、换包、修复、再次重开核对。
- 版本管理的 Static 行在传输期间保留原安装文字、转圈和禁用状态。进度轨道用受控数据验证，零长度与未知总量的填充为零。取消按真实按版本桥接接口调用，逐一读回取消状态和磁盘。原行没有增加取消按钮。损坏包从原来源重取，复用缓存安装、真实预编译文件探测以及确认移除另测。服务和 UI 独立持有进程。配置和日志读写检查修订与文件身份。
- 桌面原版安装与已受管程序共存。受信来源、权限和归属约束沿用起点实现。遇到未授权目录、身份被替换、既有成员库缺少归属或 PID 文件属于其他进程时，拒绝相应操作并保存已有内容。Consul 与 etcd 继续限单机回环。etcd 模板保留通配原文，实际运行使用校验后的私有快照。R-Nacos 运行时沿用已验证的控制台监听。Temporal 的可选 CLI 只作用于本实例的 gRPC 地址。第三方 tap 写入需要原有确认。
- 原版隐藏已安装项会尝试停止。[现有显隐规则](../../../modules/module-visibility.md)保留受监管进程与任务。五个入口均实测隐藏模块、恢复、再隐藏分组，PID 未更换，退出释放。原版同状态图不承担验证磁盘或进程效果的职责。
- Temporal UI 旧安装可直接复用。缺失时从原上游查 latest 并安装 2.61.0。一次 403 限流按失败处理，独立重试成功。成功时 Server PID 37139，面板 PID 37262，两次打开共用一个进程。另用非本实例 PID 文件和被占用的面板端口验证拒绝后保留父服务。
- macOS 15.0.1 上 `waitid(WEXITED | WNOHANG | WNOWAIT)` 仍会返回携带 PID 的 CLD_STOPPED。修复前 `foreground_exit` 的第一项在暂停后丢失组归属，真实面板暂停后 1.13 秒即被误报为已停止。现在只认可自身子进程的实际退出。暂停、带信号退出、超时及取消三例通过。实测 PID 47834 和独立面板 47869 在 10 秒超时后仍保留三份登记。由测试恢复面板后重新打开，面板成为 49105，父服务仍是 47834。退出后登记及服务、HTTP、UI 三个端口全部释放。应用不会主动恢复已暂停的用户进程。

### 后审补验

- 原版 `src/fork/module/Temporal/index.ts` 将空白 UI PID 当作无登记，主服务的 `ServiceStart.ts` 也清理旧 PID。修复前空白桌面文件触发 `Unrecognized service PID file`。现在仅对已核实目录、属主、唯一文件和指纹的桌面标记采用无登记语义。既有 32 字节上限不变。空私有标记、非空错误内容、活进程、非唯一链接和替换仍拒绝。执行 `cargo test --offline --locked -p flyenv-core --lib service::pid_files::tests` 共两例通过。再用真实面板验证，写入活 PID 后打开失败且保留原文件。改成空白后面板启动为 90608，超时重试换到 90751，父进程一直是 90577。

- Temporal Server 1.31.2 从 PID 62346 重开为 62531，CLI 1.8.1 从 62755 重开为 62927。先按绝对路径写工作流，退出后把配置路径改成 `data/default.db`、`data/visibility.db` 和 `data/dev.db`，再从正式页面启动。修复前两者均错误地进入程序目录。修复后用 lsof 验证进程工作目录分别为原版绝对配置下的程序目录、相对配置下的已校验模块数据根。两次读取的首条工作流事件完全相同。程序目录下的空 data 保持空白，强制卸载后 3 个库的 inode、大小和修改时间不变。
- [初始](temporal/panel-idle.png)、[首次失败](temporal/panel-error-1.png)、[关闭消息后重试](temporal/panel-error-2.png)均为真实 App.tsx 窗口。占用 UI 端口 56388，点击两次均报出该端口，32 点按钮保持可点，图标经 sRGB 校准后的红色像素从 0 变成 279、279。父 PID 63747 和占位进程均未更换，无 UI 登记。成功外开由 Linux GTK 通过 GIO 记录，macOS 此项没有启动个人浏览器。
- 原版 Temporal `uiOnly` 属于进程清理指令。现由 `Panel::retire`、`stop_panel` 和应用关闭流程内部回收，保持独立登记。服务页面没有单独停止 UI 的用户按钮。
- 原版 macOS `binXattrFix` 对安装文件调用 xattr。Rust [解压器](../../../../../crates/shared/src/archive.rs)按条目新建普通文件，写入内容并设执行位，不对既有程序递归清除扩展属性。官方缓存包 R-Nacos 0.8.10、Temporal 1.33.0、CLI 1.11.0 的临时副本加独立属性 `org.flyenv.test.cache` 后从版本页安装。属性仍在归档上，三个程序均为 0755 且无该属性。该测试只验证普通属性没有沿用，不改动系统隔离标记。

### 独立复验

```sh
cargo test --locked --offline -p flyenv-platform --test foreground_exit
cargo test --locked --offline -p flyenv-core -p flyenv-platform -p flyenv-shared --lib -- --test-threads=3
cargo test --locked --offline -p flyenv-consul -p flyenv-etcd -p flyenv-rnacos -p flyenv-temporal
cargo test --locked --offline -p flyenv-application --test service_governance
FLYENV_GOVERNANCE_DIST="$RECOVERED" cargo test --locked --offline -p flyenv-application --test service_governance official_archives_in_desktop_cache -- --ignored --nocapture
FLYENV_GOVERNANCE_RELEASES="$RELEASES" cargo test --offline --locked -p flyenv-application --test service_governance temporal_legacy_panel_and_hidden_cli -- --ignored --nocapture
FLYENV_GOVERNANCE_RELEASES="$RELEASES" cargo test --locked -p flyenv-application --test service_governance temporal_first_panel_download -- --ignored --nocapture
cargo test --locked -p flyenv-application --test service_governance live_governance_feeds -- --ignored --nocapture
node --experimental-transform-types --test tests/architecture/governance-controls.mjs
nsh test tests/ui/GovernancePlatform.test.tsx
```

四个模块的本地测试和指定的真实服务场景分别运行。内核、平台、共享库的最终 lib 测试为 143、74、13 项通过，默认忽略合计 2 项。macOS 公共 UI 的 14 套 54 项按 `nsh test tests/ui/<套件>.test.tsx --target macos` 验证。使用无头运行器时，若干针对原生几何、悬停和长按的断言不适用。本轮最初的构建空间不足在回收本次临时构建后重跑。WindowsCommand 和 GovernancePlatform 按模拟平台运行。46 个单目标公共探针有独立回执，见上一级的 `module.<模块>-probes.json`。部分测试覆盖相同组件，计数不相加。

[Linux arm64 的普通用户实测](../../linux/service-governance.md)另有 10 个中英文窗口和离线安装。 [Windows](../../windows/service-governance.md)仅交叉编译、归档和平台条件验证。仍缺 Intel Mac、Windows 桌面、Linux x86_64、真实系统包管理器写入、签名发行包及用户存量库的非隔离系统验证。旧版数据保护与正式入口以各项双向记录为准。
