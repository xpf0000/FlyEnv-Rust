# 站点启动、系统 Hosts 与 FlyEnv DNS 的实测记录

2026-12-28，macOS 15.0.1 arm64，NSH 0.8.1，Rust 1.100.1，Go 1.24.5。原版固定在 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。新版为 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加当时工作区及本轮改动。起点快照包含 1297 项存量改动，索引的 SHA-256 为 `e641b623e23a56e7d9c8e8e87c02714bc3c5028320985e9fe319508984ce3d1c`。下方 revision 标记指当前基线提交，实际受测文件见[源码及测试摘要](sources.sha256)。

[启动前审](../../../reviews/hosts-startup-helper-pre.md)与[抽屉前审](../../../reviews/hosts-editor-dns-pre.md)列出历史修复、固定原版与起点差异。[工作包](../../../modules/hosts-startup-editor-dns.md)区分三处用户指定调整和原有安全约束。

## 正式入口对照

macOS 以三个隔离 PHP 站点运行，启用写入和 IPv6，保留一个不存在的别名文件。未安装可用的 v51 帮助程序。站点表、偏好和旧数据根均隔离，未授权或替换任何系统服务。旧包和新包使用相同的输入结构，站点示例、侧栏可见项与用户图有所不同。系统路径只核对文件身份、摘要和选中结果，未保存原文。

| 操作 | 上一份公证包 | 本次 |
| --- | --- | --- |
| 冷启动 | [未出现确认](previous-startup.png) | [ZIP 解压启动](delivered-startup.png) · [TAR.XZ 解压启动](tar-startup.png) · [开发版正式入口](enabled-startup.png) |
| 取消后手动打开 | [读取失败红条和询问叠加](previous-read.png) | [仅询问一次](enabled-read.png) |
| 取消安装 | [左上角单独按钮](previous-hosts.png) | [居中修复、右上图标和固定路径](enabled-hosts.png) |
| 站点网络 | [原界面](previous-dns.png) | [按规则定位](enabled-dns.png) · [文件缺失](enabled-missing.png) |

上一份公证包通过受测进程的辅助功能标识记录了 `previous startup helper false` 和 `previous manual extra failure true`。本次两份解包应用均生成三个站点的私有映射。用系统 Vision 读取受测进程自身的窗口截图，均为一个 Warning、包含 FlyEnv Helper 和取消按钮、没有重复读取错误。锁屏期间系统不返回应用内按钮节点，旧包复测也一样。点击、取消、刷新和 Finder 的证据来自本轮同源码的 macOS 原生 App.tsx 窗口。没有把开发版的控件断言计为发行包点击结果。

## 实窗和受控回归

以下命令在仓库根运行，D 为新建的临时目录。NSH 窗口串行运行。每组根独立，系统中已存在普通的 `/private/etc/resolver/test`，且 `missing.flyenv-check.invalid` 不存在。

```sh
D="$(mktemp -d)"
python3 -B tests/ui/verify-site-startup-helper.py --screenshots-dir "$D/window" --finder
python3 -B tests/ui/verify-hosts-helper-states.py --screenshots-dir "$D/window"
python3 -B tests/ui/verify-site-dns.py --screenshot "$D/window/full-dns.png"
nsh test tests/ui/SystemHosts.test.tsx --target macos
nsh test tests/ui/SiteDns.test.tsx --target macos
python3 -B tests/parity/verify-original-renderer.py --views manual-hosts --screenshots-dir "$D/original"
python3 -B tests/ui/verify-helper-manual-hosts.py --screenshots-dir "$D/native" --renderer-log "$D/original/manual-hosts-renderer.log"
```

- 启动用例全部通过。三站显式开启、未保存偏好且 Tomcat 仅有别名、隐藏站点侧栏三组会询问。关闭写入、空表、只有 localhost、IP、通配或待复核站点，以及没有初始化站点的空根四组不询问。退出后最后一组仍没有 hosts 目录、app.hosts.txt 和 site-network.json。其余组核对注册和偏好不变。用户取消启动询问后，正常进入站点页。手动读仅有一次询问，禁存状态 Cmd+S 无效，明确刷新才发起下一次读取。
- Finder 原先已选中目标时先定位独立标记，确认离开后再点规则。输出 `PASS Finder selected /private/etc/resolver/test`。相同后缀只出现一次。缺失文件显示精确路径，刷新清除提示，不触发安装。每个场景结束都检查 hosts 和 resolver 的 inode、修改时间、权限及 SHA-256，缺失文件依旧不存在。增删改、关闭选项、退出和共享站点上限另跑完整站点网络窗口，结果通过。
- 系统 Hosts 实窗 8 项、FlyEnv DNS 实窗 4 项通过。组件测试使用真实抽屉、对话框与控制器，替换提权接口。覆盖重复请求、关闭后迟到、已保存但回读失效、并发编辑与撤销、慢补写后失败、Finder 返回失败与状态过期。窗口见[英文浅色](editor-1200-missing.png)、[中文深色窄窗](editor-800-missing.png)、[宽窗](editor-1519-missing.png)、[安装中](editor-1519-installing.png)、[安装成功等待刷新](editor-1519-ready.png)及[刷新后](editor-1519-loaded.png)。
- 原版 Vue 和 TSX 各记录 800、1200、1519 三个宽度的正常、普通读失败、写失败及回读失败四种状态。[几何数据](frames.json)逐一对比导航、内容、底栏、定位、保存的坐标和宽高，60 组边框共 240 项的最大误差为 0.25 点。该结论不覆盖用户指定的新控件和整图逐像素差异。
- 另以无目标平台的 NSH 测试运行 SystemHosts、WindowsSystemHosts、LinuxSystemHosts、SiteNetwork、SiteToolbar、Helper，分别通过 8、1、2、5、3、16 项。模拟平台结果不等于 Windows 或 Linux 真机验收。

## 运行与失败边界

```sh
cargo test --offline --locked -p flyenv-hosts
cargo test -p flyenv-application --locked --offline --test system_hosts_preview -- --include-ignored
cargo clippy --offline --locked -p flyenv-hosts --all-targets -- -D warnings
cargo clippy --offline --locked -p flyenv-application --no-deps --lib --test system_hosts_preview -- -D warnings
python3 -B scripts/check-wire.py --write --self-test
python3 -B scripts/check-architecture.py --runtime --self-test
python3 -B tests/parity/verify-helper-macos-prompt.py -v
python3 -B tests/parity/verify-helper-macos-installer.py -v
(cd helper-go && go test -mod=readonly -count=1 -run 'Test(Site|ConsentedRoute|UnrelatedDomains|LostManaged|Hosts|UnixHosts|DarwinSite)' -v .)
```

Rust 站点通过 120 项，3 项忽略。应用边界 3 项全部通过，含实际系统文件只读检查和冷启动的惰性目录反例。帮助程序授权提示和安装脚本分别通过 7、18 项，未请求管理员权限。Go 站点和 Hosts 通过 26 个顶级测试。桥检查匹配 84 个类型与 651 个模块方法，架构及负例、格式、上述两个 Clippy 检查、tsc、nsh check、nsh build App.tsx 通过。node --experimental-transform-types 分别执行 tests/architecture 下 startup-groups.mjs、site-state.mjs 和 helper-messages.mjs 通过，后者含 35 项。

原版历史脚本在 072bd1b2 的独立归档通过。043533fa 的前三项异步断言运行后，对 main.ts 的静态检查失败，固定版入口已迁至 App.vue。最初立即失败会让确认落在抽屉下方，改到首次布局后读取再重测。Windows 模拟初次编译碰到改动期间生成的旧站点库，重建通过。访达能保留已删除的选中项，第一次复测返回 -2763，脚本现区分该无效选择，正向仍要求精确选中目标。

全库 ohmyrust audit 仍列 87 个错误，均不在此次修改文件内。包含所有依赖的 Clippy 在 tools/json_converter.rs 遇到四处既有告警，单独检查应用 wire 测试仍在 wire/ai_cli.rs 遇到一处既有借用告警。未在日用系统执行管理员激活、替换服务、写系统文件、清理 resolver 或真实安装后的同根补写。真实安装和不同账户、平台的验收仍需独立可恢复环境。

## 双向观察

PARITY module.hosts hosts.startup-helper hosts.startup-helper.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 三站显式开启、默认仅有 Tomcat 别名和侧栏隐藏时各出现一次确认，取消后私有映射保留，偏好未被回写。

PARITY module.hosts hosts.startup-helper hosts.startup-helper.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 关闭写入、空表和无有效名称时均不询问，未初始化的空根保持无站点目录，未知回执也不进入安装。

PARITY module.hosts hosts.editor-helper hosts.editor-helper.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 正式窗打开系统 Hosts 只见一个确认，取消后可见单个居中安装入口、固定路径和 32 点刷新图标，保存禁用。

PARITY module.hosts hosts.editor-helper hosts.editor-helper.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 普通读取故障仍能诊断并重试。模拟安装期间提示让开标题，补写延迟或失败不重复要求安装，也不重放编辑。

PARITY module.hosts hosts.resolver-reveal hosts.resolver-reveal.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d FlyEnv DNS 面板只显示一条共享 test 规则，从非目标状态点击后 Finder 确实选中 /private/etc/resolver/test。

PARITY module.hosts hosts.resolver-reveal hosts.resolver-reveal.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 缺失的别名显示具体路径，刷新后错误消失。退出后文件仍不存在，现有 resolver 和 hosts 的文件身份及字节未改变。
