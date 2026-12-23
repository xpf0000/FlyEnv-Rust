# Caddy macOS arm64 增量证据

2026-12-23 · [范围和恢复入口](../../modules/caddy-service.md) · [前审](../../reviews/caddy-pre.md) · [后审](../../reviews/caddy-post.md) · [34 项正式报告](../../acceptance/module.caddy.json)

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 1fc8ff05，首轮应用实现止于 e857368d。默认配置增量从 082c8dd9 到 56b0ec27，71ed058d 仅补实窗测试。b1fc0488 补 defaults 测试。9f22e93a 因后审指出异目录正例缺失，补测 caddy_draft，单项退出 0。每行 SHA 是所测路径的版本，后续未改变该结果所依赖的行为。开发宿主 App.tsx 使用隔离 FLYENV_POC_HOME、私有临时目录、回环高端口，拒绝测试中热更新。部分截图由 NSH 窗口内绘制，不能证明锁屏下的系统面板。原版 Electron 在真实 Vue 组件中注入版本数据，不证明整套外部系统。未做签名发行、系统信任、真实包管理器写入或其他平台验证。

[原版六图](caddy-delta/original/) · [原生窗口截图](caddy-delta/native/) · [真实下载六图](caddy-delta/static/) · [公共十组](module.caddy-probes.json) · [共用 PTY](minio-delta.md)。原版 1200 的[服务表](caddy-delta/original/original-caddy-1200-service.png)与[新版服务表](caddy-delta/native/1200-service.png)按同一状态比较。原版侧栏邻项不作为验收依据。

## 断言与适用边界

每行只认所述层级。PASSED 是该条观测结果，目标结论见独立后审和严格门禁。归属和范围见 [行为记录](../../migration/caddy-service.json)。

| 断言 | 实现 | 结果 | 观测 |
| --- | --- | --- | --- |

| CAD.core.entry | 18338d5f | PASSED | 正式 nav-caddy 打开 caddy-tabs，英文服务表、配置及日志可往返，中文深色窄窗可读。 |
| CAD.core.failure | 7c7c98dd | PASSED | 迟发绑定失败恢复旧快照，更新的停止意图阻止回滚，坏配置不接替原监听。 |
| CAD.core.scope | e857368d | PASSED | #700 改名保持 ID 日志路径，复用域名使用新 ID，重复清理只移除退休 ID，保留同名旧文件及邻站。 |
| CAD.ui.frame | 18338d5f | PASSED | 原版 Vue 与 App.tsx 的 800 折叠、1200 和 1440 展开整窗服务表对照，配置和短日志同内容、vs-dark，路径按真实安装显示。 |
| CAD.ui.controls | 18338d5f | PASSED | 已核行悬停、备注输入、操作菜单、静态下载中取消及日志清空禁用，公共探针覆盖空行、目录错误、交互焦点。 |
| CAD.ui.extras | 18338d5f | PASSED | 原版与新版均依次为 Service、Version、Configuration、Log。运行行停止按钮可用，额外状态底栏已移除，缺失运行行仍有停机兜底。 |
| CAD.files.write | 9f22e93a | PASSED | Rust 快照在同目录和其他目录实写与读回含中文的 Caddyfile-custom.conf，超过 5 MiB 拒绝，禁止导出覆盖受管 Caddyfile，原配置逐字相等。另存后源字节未变，仅文件边界。 |
| CAD.files.collision | ef97e8eb | PASSED | Caddyfile-custom.conf 写入 protected 后，原生 Cancel 保留该字节串，Replace 后与导入草稿逐字节相等。两次操作均未改受管配置，明确保存后才与 Input.conf 一致。 |
| CAD.panels.native | ef97e8eb | PASSED | AppKit 打开和另存分别连续取消两次，配置不变且目标目录为空。实际导入、导出后重开分别回到输入目录和 Caddy-Export。Finder 另已核对配置与日志选中。 |
| CAD.service.direct | 18338d5f | PASSED | 首次进入不点选版本，从行内启动 2.11.2，lsof 和 ps 核 PID 46504 及可执行路径，真实回环 HTTP 正文匹配。 |
| CAD.service.transition | 18338d5f | PASSED | 端口 52577 被测试进程占用时不抢占，释放后重试成功。InstalledRows 另验证只有目标行显示进度。 |
| CAD.service.consumers | adb6b1d7 | PASSED | 新增首站直达 HTTP 200，冲突保留记录。启动组使用另一版本，侧栏及系统托盘可停机，MCP 经批准换代。 |
| CAD.messages.error | 53af8bdb | PASSED | 下载失败只显示一条顶部居中的全局错误，距顶 16，旧 notice-close 为零，保留行内 Retry。 |
| CAD.messages.lifetime | 53af8bdb | PASSED | 下载错误手动关闭后往返不重弹。重试后切至服务页仍可见，悬停移出并等待 6200 ms 后消失。 |
| CAD.installations.first | 18338d5f | PASSED | 未预选且未点击时首个可用 2.11.2 已选中，失效路径也回退，另验有效选择重开。 |
| CAD.installations.coexist | 7c7c98dd | PASSED | 两个实际版本 2.8.4 与 2.11.2 分别在 52453、52454 返回预期 HTTP 和访问日志，切换保留配置。 |
| CAD.installations.path | b1fc0488 | PASSED | defaults 使用未追加 Caddy 目录的宿主 PATH，命中 PhpWebStudy/env/caddy/caddy。commands 另在私有 zsh 登录环境核对软链、别名和版本。 |
| CAD.installations.rows | 18338d5f | PASSED | Local 备注落盘，更多菜单中 PATH 位于别名前，caddylocal 实际返回 v2.11.2，公共表格探针补同版本行独立编辑。 |
| CAD.versions.catalog | e857368d | PASSED | 实际 Static 列出五版。隔离 brew 走直接配方，port 正则仅显示 www 且描述匹配的 2.991.27，拒绝另两行。 |
| CAD.versions.change | 7c7c98dd | PASSED | 真实安装 2.11.9 后缓存摘要等于收据，删除返回再取消保留包，输入 Force Delete 后仅移除目标包，配置不变。 |
| CAD.static.initial | 7c7c98dd | PASSED | 真实下载显示 Downloading 0 B，starting.png 的 y=470 轨道 412 像素、蓝色填充 0。 |
| CAD.static.partial | 7c7c98dd | PASSED | 真实传输 receiving.png 为 3%，y=470 蓝色段含抗锯齿 11 像素，轨道 412 像素，后续终态已安装。 |
| CAD.static.cancel | e857368d | PASSED | 跨页取消未发布，重试成功。独立临时根中截断 tar.gz 被修复，过期身份保留 PID 52397，确认后释放端口 53290。 |
| CAD.packages.partial | e857368d | PASSED | 部分元数据失败保留 sample 和 sample@2，独立失败另报，PackageCatalogProbe 对 installationKnown=false 不生成安装命令。 |
| CAD.packages.trust | e857368d | PASSED | Caddy 只取直接 core 配方。隔离 brew 安装后刷新，取消卸载零变更，确认命令仅命中 homebrew/core/caddy，隔离 port 取消无安装。 |
| CAD.upgrade.preview | e857368d | PASSED | 升级和清理预览均取消，无 mutations。公共升级探针 11 项通过，另核同版 keg 优先与仅 revision 可更新。 |
| CAD.config.persist | 56b0ec27 | PASSED | 首次进入配置页，两份文件均与原版输出逐字一致。未改保存不写，外改副本后恢复只改草稿，保存只写主文件。删副本重开禁用恢复。 |
| CAD.config.effective | 71ed058d | PASSED | 双版本运行中恢复默认后，保存才更换 PID 并释放 51055、51056。空模板无 TCP 监听，自定义和受管站点共存，注释导入后均停用。 |
| CAD.logs.rotate | 18338d5f | PASSED | 404 可搜索，替换 inode 后旧确认拒绝，重读中文后取消保留，确认清空而旧文件不变，真实 writer 清空后继续写入。 |
| CAD.tasks.owner | e857368d | PASSED | Static 任务跨页继续，取消无残包。运行中的受管版本拒绝旧删除身份，不停止无关实例，当前收据删除时回收目标监听。 |
| CAD.tasks.partial | adb6b1d7 | PASSED | 预占 53186 导致首站启动失败，host.json 保存成功，错误可见，释放后编辑未重新触发首站启动。 |
| CAD.terminal.session | 18338d5f | PASSED | brew 安装时切页再回到原 PTY，继续完成且可刷新。复用 8467e2d6 的同 key 不同 provider 真 shell 退出隔离。 |
| CAD.cache.restart | 7c7c98dd | PASSED | 同一临时根独立进程冷、暖、单文件替换后两行累计执行次数依次为 [1,1]、[1,1]、[2,1]。 |
| CAD.wire.contract | adb6b1d7 | PASSED | 82 个类型与 605 个模块方法匹配，拒绝 reloadChanged 多余 bin，firstSiteReady 过期 revision 返回 false，漂移负例被拒绝。 |

## 复现与失败恢复

从仓库根使用 rustup stable 1.100.1 和本机 NSH。下列命令为记录，已通过的断言无须重跑。输出目录参数可换成新临时目录。除单列失败项外，记录的成功路径退出 0。

```sh
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
B="$HOME/Library/PhpWebStudy/env/caddy/caddy"
export FLYENV_TEST_CADDY_BINS="/opt/homebrew/bin/caddy:$B"
cargo test --locked -p flyenv-caddy --lib
cargo test --locked -p flyenv-core --lib github_release
cargo test --locked -p flyenv-application --test caddy_service --test caddy_cache -- --include-ignored --nocapture
FLYENV_CADDY_BIN="$B" cargo test --locked -p flyenv-application --test caddy_mcp -- --ignored --nocapture
cargo test --locked -p flyenv-application --test caddy_service corrupt_static -- --ignored --nocapture
cargo test --locked -p flyenv-application --test caddy_service caddy_draft
cargo test --locked -p flyenv-caddy -p flyenv-hosts --lib caddy_
cargo test --locked -p flyenv-core --lib -- partial_success_and_missing_names executable_probe_matches_the_exact_port macports_integer_ports_match untrusted_tap exact_keg_overrides individual_failures_keep
cargo clippy --locked -p flyenv-caddy --all-targets -- -D warnings
ohmyrust audit --cwd crates/modules/caddy --json
python3 scripts/check-wire.py --write --self-test
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
python3 scripts/check-migration.py --probe module.caddy --output docs/v1/evidence/macos/module.caddy-probes.json
python3 scripts/check-migration.py --probe module.caddy --include terminal --only TerminalProviders --output docs/v1/evidence/macos/module.caddy-probes.json
nsh test tests/ui/PackageCatalogUpgrade.test.tsx --target macos
python3 tests/parity/verify-original-renderer.py --views caddy --screenshots-dir /tmp/caddy-original3
python3 tests/ui/verify-caddy.py --caddy /opt/homebrew/bin/caddy "$B" --screenshots-dir /tmp/caddy-window2
python3 tests/ui/verify-caddy-static.py --screenshots-dir /tmp/caddy-static3
python3 tests/ui/verify-caddy-delta.py --mode group --screenshots-dir /tmp/caddydelta
for mode in service tray; do python3 tests/ui/verify-caddy-delta.py --mode "$mode" --screenshots-dir /tmp/caddydelta2; done
for mode in dark commands brew upgrade logs reveal; do python3 tests/ui/verify-caddy-actions.py "$mode" /tmp/caddyactions; done
python3 tests/ui/verify-caddy-actions.py pair /tmp/caddyactions2
python3 tests/ui/verify-caddy-actions.py port /tmp/caddyactions9
python3 tests/ui/verify-caddy-actions.py defaults /tmp/caddydefaults
python3 tests/ui/verify-caddy-first-site.py --caddy "$B"
python3 tests/ui/verify-caddy-first-site.py --caddy "$B" --conflict
```

- 7c7c98dd 的原版首轮静态源为空，补数据后发现编辑器和 PATH 不同，修正后录六图。新版初次浅色编辑器改为明确指定 vs-dark 后补拍。普通窗口首次使用失效的 log-tools，改用 Cmd+F。初次下载把 128 位十六进制校验值按 SHA-256 解析，改认发布方 SHA-512；第二次有热重载不计，冻结第三次通过。缓存与收据 SHA-256 均为 `d075afc620376679a77b453399bf7ada264cab3280b2833e4ed1372abc0c1c13`。按 2400×1600 原始截图第 470 行从 x=1026 计量。SHA-256 共用分支两项通过。
- 18338d5f 前的 service 和 tray 均发现额外底栏，修复后分别重测。group 在 52409 启动 PID 44480，页面保留 2.11.2；tray 停止 PID 46909、释放 52626。MCP 隔离子进程在 63565 从 40895 换为 40909，停机断连。外改与编辑器保存争用修复后重测 caddy_service 四项，日志改动只重测三项及 journal 用例。原版站点、TLS、FPM、代理、证书和按 ID 清理分别复用 [HTTP](caddy-sites-http.md)、[TLS](caddy-sites-tls.md)、[恢复](caddy-recovery.md)、[日志](caddy-journal.md)。首站新策略单独实测，手动双服务脚本增加既有项目以保持前提，仅做语法检查，旧截图只证明未改的渲染与运行行为。
- adb6b1d7 新增首站检查后重跑 wire 与架构。首测侧栏虚拟列表未滚动，第二次隔离配置漏 admin off，修正后直接新增站点，PID 51052、端口 53129、Host chosen.test、正文 cold site。冲突提示曾在分段重连前消失，将断言移入保存步骤通过。e857368d 补齐 Unix 注册表读取的编译条件，macOS 分支等价。补测只读项目、过期修订、ID 隔离。坏缓存首次在未选择安装前保存被拒，改按安装、扫描、选中、保存、启动顺序通过。MacPorts 初测误等 port installed，原版要求按可执行文件探测；加入 www 限制和两个反例后重测。登录 shell 与 brew、port 均隔离，不宣称真实系统安装。公共 PTY 源和同名测试相对 8467e2d6 无差异。
- L1 和 L2 覆盖服务、站点、契约、共享校验和、缓存、UI 及来源。ohmyrust 修复 expect 和 unsafe 等项目后 95 分、零错误、一个警告。原有工作区包含其他未提交修改，公共包管理器测试基于当时工作区，未将其纳入提交。NSH 缓存的 TypeScript 7.0.2 使用临时 tsconfig 继承根配置，仅 include src/modules/Caddy/**/*.ts、同目录 TSX 和 src/modules/Hosts/Module.tsx，退出 0。
- 全仓 `nsh check` 退出 1，Rust 成功，`src/modules/Neo4j/Module.tsx(76,46)` TS2339，ProcessStatus 缺 generation。基线已存在，未改 Neo4j。默认迁移检查及 27 项自测通过。按底稿条件集合核对时发现初始九组未含 TerminalProviders，仅补这一组。真实 NSH 测试确认同号句柄隔离和隐藏退出事件，十组摘要与当前源码匹配。首轮后审核对了 32 条通过标记与九项排除理由。锁屏阶段目标检查退出 1，`missing or empty reference docs/v1/acceptance/module.caddy.json`。当时仅保存工作底稿。
- 原生文件面板最初拒绝私有路径，Swift 驱动分支顺序与缩进匹配已修正。随后增加控件可用等待、AX 超时和角色诊断。锁屏时测试宿主的两个 AXWindows 均返回 AXApplication，无法取得取消按钮，驱动 5，脚本 1。AX 和键盘权限均为 true，CGSSessionScreenIsLocked 为 1。已加锁屏预检，不模拟用户确认。

## 解锁后的增量验收

冻结 ef97e8eb5102c8c62e8f5b14f9dca8183819b8a6，原版和产品源码未变化。只恢复上述两项。预检确认桌面未锁定，执行 `python3 -u tests/ui/verify-caddy-actions.py files /tmp/caddy-panel-recheck` 退出 0。NSH 仅连接本次隔离的开发宿主，AppKit 驱动按 PID 与临时目录限定操作。窗口测试期间没有热更新。

- 两次取消打开后，在原生面板确认私有 Input.conf，重开显示 caddy-ui-dwdwcfow。两次取消另存后，另存至 Caddy-Export，重开仍显示该目录。目录中仅一个 Caddyfile-custom.conf，内容为加上 `# imported` 首行的原始配置。
- 已有文件改写为保护标记后，系统覆盖提示依次返回 `Selected Cancel in the native overwrite prompt for Caddyfile-custom.conf` 和 `Selected Replace in the native overwrite prompt for Caddyfile-custom.conf`。逐次读取目标及受管文件，最后点击配置保存，全部字节断言通过。驱动退出后临时根已回收。

独立后审确认补验结果后，`python3 scripts/check-migration.py --target module.caddy --self-test` 退出 0，27 项自测通过。三个行为均为 VERIFIED，正式报告覆盖 34 个通过断言，十组公共探针的源码摘要均匹配。

## 默认配置增量 · 56b0ec27 和 71ed058d

D1–D4 细化上述两个断言。冻结 macOS arm64 App.tsx，独立数据根，未操作用户原版配置。固定提交下的模板原样嵌入，三处路径按数据根替换。原版初始化函数用模拟文件接口执行，实际文件来自新版窗口。

- D1／D3　`python3 tests/ui/verify-caddy-actions.py defaults /tmp/cd-ui2`。首测对照脚本未处理原版 TypeScript 非空断言，修正后比对两个文件，各 683 字节。[服务页](caddy-delta/native/defaults-host-path.png)未创建文件。[首次打开](caddy-delta/native/defaults-first-open.png)未改保存 mtime 不变。外部改副本后[恢复草稿](caddy-delta/native/defaults-default-draft.png)，显式保存后副本 mtime 不变。[副本缺失](caddy-delta/native/defaults-missing-copy.png)重开保留主文件。
- D1／D2　`cargo test --locked -p flyenv-application --test caddy_defaults -- --include-ignored --nocapture` 两项通过。首次红测为查询状态即写入。补并发首读、空文件、残留副本、链接拒绝、uchg 使第二次发布失败后重开、无版本和失效偏好。真实启动首测暴露自动 HTTPS 字段兼容问题，调整运行 JSON 后两版通过。后审补测导入位置和 ID。2.8.4、2.11.2 的 PID 96308、96536 无 TCP 监听。含空格中文目录下分别以 64719、64726 同端口区分 Host，返回 imported 与 managed。同 ID 磁盘配置返回 existing。注释 import 后端口可重新绑定。
- D4　`python3 tests/ui/verify-caddy.py --restore-running --caddy BIN1 BIN2`，冻结 App.tsx 会话 51057，退出 0。恢复时仍是原 PID，主文件未动。保存后 PID 293 → 387、512 → 613，旧端口均拒绝连接，停止后两份文件一致。双窗常规用例首轮因热更新作废，隔离运行后 64590、64591 返回预期 HTTP，保存换进程，日志、停止、重开和切换通过。沿用既有外改和冲突证据，本轮另跑 caddy_service 的 watch、回滚、冲突和草稿边界。`node --experimental-transform-types --test tests/architecture/config-restarts.mjs` 四项通过，虚拟时钟验证 800ms、最多重试一次及取消。
- L1／L2　架构、Caddy 局部 TS、Clippy -D warnings 通过。ohmyrust 90 分，零错误，布尔参数和 clone 密度两条警告。全仓 nsh check 仍报上述 Neo4j TS2339。首次轮转遇过滤项冲突，修正后两版默认保留五份、显式十份。caddy_mcp、caddy_sites_tls、frankenphp_service、host_sites 和 host_legacy_php 的相关真实用例通过。导入处理调整后补跑轮转、TLS 和站点用例通过。
- 额外复测 `cargo test --locked -p flyenv-application --test caddy_service corrupt_static -- --ignored --nocapture` 在 GitHub v2.11.9 发布元数据处返回 403，剩余额度为 0，未进入配置步骤。额度恢复后可单跑此项。未改安装实现，沿用原先真实下载安装、损坏缓存修复和移除证据，本次网络请求不计通过。未重跑打包、Windows 或 Linux。

## 静态下载错误提示 · 53af8bdb

- 前审 /root/review 核对 c39c72df 的 Caddy/Index.vue、VersionManager/static/setup.ts、ModuleStaticItem.ts 和 fork/module/Base/index.ts。原版 installSoft 直接使用 row.url 或本地缓存，失败更新行状态。全局 toast 按用户反馈补齐。Rust 原有发布资产 ID 和 SHA-512 校验流程不变。下载任务仍归 StaticController，切页保留，终态解订阅。仅 Caddy 为受管静态操作指定 messageError。
- macOS arm64，`python3 tests/ui/verify-caddy-static.py --failure-toast --screenshots-dir OUTPUT`。隔离目录预置版本列表，向本次窗口提供不可用的代理，实际触发 2.11.9 发布信息请求失败。此测试未模拟 GitHub 的 403 响应。首次 3500 ms 未消失，原因未单独确定。显式悬停移出并等待 6200 ms 后通过，App.tsx 会话 51270。[全局错误截图](caddy-delta/native/download-error.png)。未发布包。沿用 18338d5f 的服务占端口及退出提示证据。
- /root/post 复核差异和窗口证据通过。Caddy 局部 TypeScript 和架构检查通过。GitHub 限流窗口结束后单跑上述 corrupt_static，真实下载、缓存修复、运行中移除通过，旧身份保留 PID 5822，确认后释放 51305。仍可能受 API 配额影响。
