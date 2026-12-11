# 安装表 Env 列独立前审

原版 `c39c72d`，原生 `197fbb7`。**建议保留公开 `Installation.inPath` 的首选命令含义，单独报告安装目录是否列入 PATH。** 普通用户可能显式把两个版本都加到 PATH；在宽表和窄窗详情中，现有单值会丢掉其中一项信息。

## 原版读什么

- Unix 的 `fork/module/Tool/path.ts` 从 login shell 环境获取 PATH。对每个仍存在的条目调用 realpath 并检查目录类型，去重，再从 FlyEnv 自己的 env 目录补充 `appPath`；Python 另外识别 python、python3 的文件 shim。Windows 的 `Tool.win/path.ts` 使用其系统 PATH 获取逻辑、解析目录与应用 env 登记；renderer 还合并本地已登记的 Windows 路径。Windows 和 Linux 本次只审源码。
- `ServiceManager/EXT/store.ts::isInEnv` 判断 `dirname(item.bin)` 是否在规范路径集合内。PHP 使用 `phpBin` 的 CLI 目录，缺失时回退到安装根的 `bin/php`。另一函数 `isInAppEnv` 检查应用登记的 binary、目录或该安装下的 bin/sbin。原版表格依次显示操作中、FlyEnv 管理、外部提供、未加入，后两类与 FlyEnv 管理有不同的颜色、提示和动作。
- `fetchPath` 的进行中请求共享一个 Promise，错误和超时释放状态，成功冷却 60 秒。原版 `scripts/renderer-operation-boundaries-test.ts` 的断言覆盖 Promise、等待/冷却与终态清理。这个读状态与写系统 PATH、应用临时 PATH、alias 及更新 shell 配置有独立的授权和验收范围。

## 现有 wire 和消费方

`platform::discovery::discover_with_layout` 已遍历进程 PATH，对主要命令名逐项核实真实可执行文件。所有发现的真实 bin 去重进入清单，其中首项的真实 bin 与该行身份相等时 `Candidate.in_path=true`。因此文件级软链接也可使某行成为有效首选。应用 L1 的 `ScanInputs` 已包含 PATH 原始值、模块偏好版本及环境代次。[发现实现](../../../crates/platform/src/discovery.rs) · [L1 查询身份](../../../crates/application/src/installed.rs)

截至上述原生基线，Apache、Nginx、Redis、MongoDB、PostgreSQL、Node、Python、PHP、Memcached、MySQL/MariaDB 共享引擎均向 `Installation` 转发此字段；PHP 的附加 MacPorts 编号 FPM 候选另有显式 false，CLI 路径则放在 `paths.phpBin`。对外 `contracts/bridge.json`、生成的 Wire.ts、TS Provider、宽表 Env 勾选、窄窗 Env 详情都消费这个含义。安装性能对照脚本把 `inPath` 纳入快照键；Redis 发现回归明确断言 PATH 中四行只首个为真，删除首选后次选接任。应用选择授权、启动目标和进程身份各自核对已验证 bin。额外的原版 replay 测试夹具也使用这个字段。[公开契约](../../../contracts/bridge.json) · [共用表格](../../../src/components/ServiceManager/Index.tsx) · [Redis 回归](../../../crates/modules/redis/tests/discovery.rs)

## 两个真实命令的隔离复验

macOS arm64，A 为 Homebrew Apache 2.4.66，B 为 Apple Apache 2.4.59。私有临时目录中建两条指向实际 bin/sbin 目录的链接，每个子进程只继承表内 PATH。分别执行按 PATH 找到的 `httpd -v`、真实 `AppContext.application.installed(refresh)`，并提取固定原版的 `resolvePathDirectories` 和 `isInEnv` 函数执行。结果按行 A、B 排列。

| 子进程 PATH | 实际命令 | 原版目录在 PATH | 原生 inPath |
| --- | --- | --- | --- |
| 目录链接 A，再 B | 2.4.66 | true, true | true, false |
| 目录链接 B，再 A | 2.4.59 | true, true | false, true |
| 单文件 shim/httpd → A，再 B 的目录链接 | 2.4.66 | false, true | true, false |

第三行尤为重要，单文件链接可使命令可执行，却没有把其安装目录放进 PATH。普通窗口和固定原版截图同时保留了两行勾选差异。[同状态实测](apache-service-post.md)

## 准入条件

1. 第一段仅增加只读的「目录在 PATH」信息。建议增加兼容旧回执的可选布尔字段，由 Rust 确定；旧客户端继续收到原有 `inPath`。宽表和窄窗同时表达目录是否列入及当前优先项；收到旧回执时只能准确显示已知的优先项。遇到只有文件 shim 的行，仍能单独标注为首选。原版另一层「FlyEnv 管理的 PATH」需要真实持久化/管理记录；无记录时不应归类为 FlyEnv 写入。
2. 复用当前查询读取的 PATH，按目录身份去重，对 PHP 取已解析 CLI。可在一次 `application.installed` 共享的目录批次中惰性缓存 PATH 目录集合；绑定原始 PATH 和这次查询，防止跨次误用旧结果。保持现有二进制版本缓存键，单次不随行数重复执行 shell、brew、版本探测或枚举；目录软链接改指/消失、串行切换 PATH 及显式 refresh 后重新求值。Unix 的普通 GUI 正在使用进程 PATH，原版读取 login shell PATH，要向用户标明当前信息来源；Windows 注册表与大小写/目录联接另验。
3. 按上表覆盖三种身份并测试 PHP 的 bin/sbin 分离、缺失或非目录条目、重复 PATH、空 PATH、旧回执、宽窄窗。如纳入应用管理颜色还须覆盖外部与受管的两种真实来源。保留 Redis 首选移除后继任回归及现有发现计数。
4. 独立重跑 `cargo test --locked -p flyenv-application --test discovery_environment -- --nocapture`，实际启动两次管理器命令；跨两个模块 load/refresh/列表失效及四次查询渠道均新增 0 次；显式重新探测再加 2 次，同路径替换管理器再加 2 次。共享目录门禁要求八个并发读者实际枚举一次，跨模块、循环及别名 fixture 保持读取 1、命中 1、跳过 4。后续增加 PATH 状态须与这份基线对照。[A8.6 目录复用](../../architecture/a8/A8.6-DIRS.md) · [A8.6 环境复用](../../architecture/a8/A8.6-ENV.md)
