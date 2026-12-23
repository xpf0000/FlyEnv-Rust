# Nginx · macOS arm64 · 2026-12-23

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 def1b833c7ae00cd2cd6a108125ec22c2a5e0468。每个启动脚本使用隔离根，实际安装只写私有目录。使用 PATH 前置的 rustup stable 1.100.1、CARGO_TARGET_DIR=$PWD/target，未改系统设置。下文短名同 nginx.goal.*，正反编号见[前审](../../reviews/module.nginx-pre.md)。配套[实窗截图](module.nginx/)与[探针](module.nginx-probes.json)。

## 沿用边界与首次验证

- scan 复用 [fd793df 发现测量](nginx-installed-fd793df/README.md)的同机查询计数，未更换发现规则。历史 [0a0ffb2 包](release-preflight-0a0ffb2.md)已删除，监听前提、版本选择与当前证据等级不同，不作为整项关闭依据。目录操作与 Homebrew 只读预览分别参看 [custom-path](custom-path.md) 与 [homebrew-upgrade](homebrew-upgrade.md)。
- 起点没有目标验收索引。python3 scripts/check-migration.py --probe module.nginx --output docs/v1/evidence/macos/module.nginx-probes.json 首次 ConfigScrollbar 通过；其余九项首个错误为 rustc 1.86.0 不支持 nsh-base 0.8.1。改为 rustup 1.100.1，仅 --only 九项，最终十组退出 0。公共样本不证明 Nginx 的页面或系统效果。

## 配置、启动与站点

- d1c5e59200fff8c3cf26a17718090e044c957d08。cargo test --locked -p flyenv-nginx macos_factory 在起点因缺 keepalive_timeout 120 失败。修复后 cargo test --locked -p flyenv-nginx 通过，覆盖默认副本、重新打开保留主副手改、缺失返回 None、拒绝链接、扫描去重。macOS 用原版 zip 的九个文件，另五个同内容副本。主模板在初始化时直接提供五个临时路径，使用进程用户与相对日志路径。未覆盖已有主配置或在列出 MCP 文件时重建。
- cargo test --locked -p flyenv-application --test workflow --test config_restart -- --include-ignored --nocapture --test-threads=1。config_restart 1/1，workflow 初次 7/8。真实 1.28.0 下载 6855 字节取消，重试 1825696 字节并服务及卸载。另验端口冲突、异常退出回收、配置编码权限和外改、日志轮转截断及多字节。仅会话隔离少环境变量，FLYENV_TEST_NGINX=$(which nginx) FLYENV_TEST_REDIS_8=$(which redis-server) cargo test --locked -p flyenv-application --test workflow services_and_terminal -- --ignored 补验 1/1。此处 HTTP 使用显式样例。
- b8059a6b6462a721e8ccdb59a62a9e561816dcfb。cargo test --locked -p flyenv-application --test workflow factory -- --ignored --test-threads=1 两项通过。新根真实启动，lsof 对 master 无 TCP 监听，停止后主文件不变。删除 proxy_temp_path 后单独 check 不改修订，启动仅补一次。显式站点的 CSS 响应 text/css，未知后缀 application/octet-stream，正文相同。
- FLYENV_TEST_NGINX=$(which nginx) FLYENV_TEST_OPENSSL=/opt/homebrew/opt/openssl@3/bin/openssl cargo test --locked -p flyenv-application --test host_sites generated_site_certificate -- --ignored。第一次验证新模板正常加载，第二次增加恢复再重启，第三次因后审发现带引号引用及行内块遗漏而加反例，均通过。HTTPS 恢复后仍返回 certificate fixture。cargo test --locked -p flyenv-nginx restore_finds 先失败，修复后 prepare:: 两项通过，含变量、注释、嵌套及混合换行。混合换行只验内存分支。
- python3 -B tests/ui/verify-nginx-default.py 首次挂载后替换副本，点击恢复未读出 173。改为点击重读后五段 AppKit 通过。120 → 173 不落盘，重新加载放弃草稿，再恢复并保存，删除副本重开后禁用。未改桥接类型。

## 版本与入口

- b8059a6b。python3 -B tests/ui/verify-static-release.py --screenshots-dir OUTPUT 初次安装成功后旧断言 KeyError sha256。3cca3746 与 [静态审计](../../../static-binary-install-validation-audit.md)明确新收据不存摘要；改验版本、HTTPS 发行路径、文件名、若含旧摘要则校验格式，保留实际 -v 核对。实窗通过 1.28.0 与 1.27.4 安装、取消重试、重开取消卸载、确认卸载保留另一份。此时未实现复用缓存。
- 8884734d937a00a152e5fd737c95a3be10c20afd。python3 scripts/verify-workflow.py --screenshots-dir OUTPUT 最初日志工具旧 ID 不存在，改用 mod+f，随后查明 Homebrew 目录仍在 Loading。等待 brew-version 出现后分段通过，切换及恢复改动后全程四段通过。编辑 137 仅改一项、恢复 120、下载、配置检查、回环 HTTP 200 及正文、访问日志、错误日志路径、停止、brew --version 退出 0、中英亮暗及重开备注写入。重开截图有“操作失败”，追加观测在保存备注之前已出现，临时跟踪得到 mcp.fail 对应 configuration、status、tools，跟踪已移除。该提示未修复，不算 Nginx 错误展示验证。
- python3 -B tests/ui/verify-nginx-switch.py 先观察到运行中第二行禁用，改后验证两个独立可执行副本、先后实际 master 路径、旧 PID 回收、偏好及重开。两份同版不同目录，不能代替不同版本及启动组。
- 8f515938fd69c8908576806e2689950837228e77。cargo test --locked -p flyenv-application --test workflow live_install -- --ignored --nocapture 初次卸载后找不到缓存。修复后零传输命中，发现 percent 为 null。补命中进度后实测 0 字节、installing 100%、installed 100%。截断至一半后重新获取 1825696 字节，内容与原归档一致；替换为外部链接后报错且未传输、链接和目标不变。cargo test --locked -p flyenv-nginx cached_install 使用注入的抓取与解包回调，成功命中、坏包、权限失败分别调用 0、1、0 次，坏包重取前进度清空。cargo test --locked -p flyenv-core invalid_cache_is_replaced 共享消费者通过。

## 轮询、旧站点与失败提示

- 6e82ec6a18335d299a5c5c60ad5e52ffab2ac996。python3 -B tests/ui/verify-nginx-switch.py 新增跨轮询的实际代理连接。初测过早查询未出现的停止控件，改为先等待控件。修复前等 10 秒未切换。改用服务代次和 PID 比对后，上游定时 4 秒关闭，切换段通过，旧 PID 消失，新进程和重开偏好对应目标行。
- 0ae767d1cdd27b4bdd3a8fdcfddab2b9a184b6e2。cargo test --locked -p flyenv-hosts nginx 3/3。FLYENV_TEST_FPM="$HOME/Library/PhpWebStudy/app/static-php-8.3.32/sbin/php-fpm" FLYENV_TEST_NGINX=$(which nginx) FLYENV_TEST_OPENSSL=/opt/homebrew/opt/openssl@3/bin/openssl cargo test --locked -p flyenv-application --test host_sites native_sites_stage -- --ignored 1/1。验证受管 PHP 实际响应，运行于去除日志预扫前，沿用未改的站点渲染与私有 socket 证据。未为旧手写配置创建公共 socket。
- startup_prepares 初测缺片段。新实现通过原站点快照传递正整数版本，Nginx 只在启动时补缺。取消日志预扫后重测，检查时无新增，旧 82 不覆盖，重复 83 补一次，忽略零、字符串、其他类型及待复核记录。失效链接、手改 83、host.json 及混合换行原样保留。仅 Rust 内部站点类型新增 NginxSiteText，桥接协议与锁文件未变。共享装配与核心日志文件未改。
- 用户决定及正反向实测见[启动失败](module.nginx/log-start.md)。无需提权。四行浮层显示权限拒绝，长路径会截断，可在活动记录查看完整详情。
- python3 scripts/check-architecture.py、默认 check-migration.py、修改 Rust 文件 rustfmt --check 和 cargo clippy --locked -p flyenv-nginx --all-targets -- -D warnings 通过。初次 Clippy 指出嵌套清理条件，合并后重测。ohmyrust doctor --json 通过，deps 32 组重复，ohmyrust audit --cwd "$PWD" --json 全仓退出 2，383 降至 382，末次输出未匹配 modules/nginx。nsh check 在 Neo4j/Module.tsx:76 因 ProcessStatus.generation 报 TS2339，未改该目标。以 .nsh/tsconfig.json 为基准、include 限 src/modules/Nginx/**/* 的 tsc 退出 0。

## 增量反例与复验

- [切换、命中、保留](module.nginx/switch-cache.md)核对同版本不同路径、旧进程超时、目标启动失败、恢复以及两个实际下载版本的缓存隔离。27bdd1e1 将停止超时后的观察延续到进程退出，Nginx 范围 tsc 通过。
- [MIME、恢复、旧 PHP](module.nginx/config.md)含 e5850d5c 的 14 份原版逐字节比对、初始化中断和挂载后副本改成外链。初始化后的根若主文件被删除，重开仍保留缺失状态，遵守现有数据保护。原版按缺主文件重建。辅助文件异常中断初始化的影响仍待核查。
- 下载取消。static3 与 static6 以可访问标签触发取消，但 20 秒内未见 Retry，终态为 Uninstall。第二次已检查取消按钮可用及另一行禁用，中间一次补了 nsh/test 的 expect 导入。e5850d5c 的 python3 -B tests/ui/verify-nginx-cancel.py 在隔离 App.tsx 进程设置回环代理，目录走真实服务，只让 GitHub CONNECT 等待，TLS 前跨页取消，观察到 Retry、连接关闭、另一行恢复、无暂存和缓存。另一次临时计时诊断实测按标签操作耗时约 2471 ms，暂存目录出现后消失，得到 Cancelled 和 Retry。计时脚本主动抛出观测结果，未作为通过测试。
- 1fd389ca9b22128e7c152f454624fc81bb477cb3。保留 Cancel 标签和可用性检查，改按稳定行 ID 触发操作，仍强制等待 Retry。python3 -B tests/ui/verify-static-release.py --screenshots-dir OUTPUT 三段全部通过，重试真实下载、重开卸载和双版本归档隔离。未证明早先失败是点击派发延迟或发布抢先，不能推断任意网络时序均成功取消。
- 27bdd1e1。python3 -B -c 'import runpy; runpy.run_path("tests/ui/verify-config-restart.py")["run"]("nginx")' 退出 0。只运行 Nginx 分支。真实窗口保存后离开编辑器，HTTP before-save 对应 PID 18534，after-save 对应 18754，文件全文匹配，外部请求进入日志。此项未单独计时 800 ms。

## 服务表与日志实窗

- 8fa449d520f2bad5ad055eae7415020858534a42。[九项常用设置](module.nginx/common.md)与[共用字段基准](../../modules/conf-common.md)。保留原有即时同步保护，未改共享页面。node --experimental-transform-types tests/architecture/config-restarts.mjs 4/4。Node 24.14.0 直接运行不支持 TS 参数属性，启用转换后通过。虚拟时钟验证 799 ms 不触发、800 ms 触发，忙碌、停止、取消或换代时不误重启。原版 ModuleInstalledItem.restart 对常规失败返回字符串或 false，Conf/setup.ts 的 catch 不触发，未给 Nginx 开启其他模块的显式重试选项。
- python3 -B tests/ui/verify-service-table.py --screenshots-dir OUTPUT 退出 0。两份同版不同路径和无法识别的文件，确认错误项无启动按钮。第一份回车保存备注，第二份 Esc 放弃，重开选择及备注准确。移除扫描目录后文件仍在。[宽窗](module.nginx/service-table-wide.png)及[窄窗](module.nginx/service-table-narrow.png)。
- python3 -B tests/ui/verify-log-files.py --screenshots-dir OUTPUT 退出 0。AppKit 1200×800，日志面板 884×702。验证[缺失](module.nginx/log-missing.png)、[空](module.nginx/log-empty.png)及[有内容](module.nginx/log-content.png)，缺失禁用、刷新、清空确认和切页。清空错误日志后为零字节，访问日志仍为 GET /fixture-access HTTP/1.1。后续实测已点击定位，未独立核验 Finder 窗口选择，详见 lifecycle.md。

## 组、外部入口及安装来源

- 1ec6e6a9、fb80b9ba。[MCP 双版本控制、保存与日志失败](module.nginx/lifecycle.md)、[命名组](module.nginx/groups.md)。组首次只走启停，后审要求补测同实例重复 start。模型使用失败成员核对组结果与调用次数，真实 PID 仅取自实窗。
- [静态表直接消费](module.nginx/static-consumer.md)因 VersionProvider.ts 的 MacPorts 参数触及原 version.static-table 证据引用而单独复核，沿用原版行渲染、窄窗和外部安装保护断言。未改共享表格。
- cargo test --locked -p flyenv-application --test package_catalog failed_brew_probe -- --nocapture 新反例发现额外执行 port installed。按原版 src/fork/module/Nginx/index.ts 的文件判断改后 1/1，隔离管理器保留 nginx、nginx12，排除描述错误的 nginx34，无 installed 调用。安装状态逐项比照 /opt/local/sbin，同机 nginx 不存在。模块 Clippy 及 Nginx 范围 tsc 通过。
- python3 -B tests/ui/verify-package-sources.py --module nginx --screenshots-dir OUTPUT 在 AppKit 实读 [Homebrew](module.nginx/catalog-nginx-brew.png) 已装 1.27.5、可用 1.31.11 和 [MacPorts](module.nginx/catalog-nginx-port.png) 可用 1.28.0。旧断言只认版本文本，实际有勾选态。刷新时工具栏可以卸载，先等单个控件仍会读到中间状态，改为同时等待四个按钮及验证行安装标志。四段通过，两个复制命令均和 pbpaste 一致，切页后来源保留，偏好字节未改。
- python3 -B tests/ui/verify-server-package-rows.py --modules nginx --mode controlled --screenshots-dir OUTPUT 通过。真实 PTY 执行私有管理器 Brew 安装及卸载、port clean -v nginx 后 install -v nginx。只变更临时标记，系统路径状态保持。未执行系统包安装卸载、sudo 或 Helper 变更。未实测系统 MacPorts 已安装态。verify-packaged-nginx.py 仅对齐预期判断，未在冻结包执行。

## 选版与刷新

- 原版 App.vue 可见模块冷启和 ServiceManager 手动刷新均调用 fetchInstalled。Module.ts 按 version 与 path 核对，不匹配选择首个可用，异步保存。Homebrew 升级的 updateCurrent:false 保留选择。Nginx 普通扫描改为同会话比对安装目录和版本，失效选择排队写回，先核对偏好与模块代次。升级和外部偏好重新载入保留原专用刷新。
- python3 -B tests/ui/verify-nginx-selection.py，AppKit 正式入口，临时 -v 可执行脚本，旧实现内存已选 9.10.0 但文件仍为 gone。修改后落盘，原路径变 9.8.0 后刷新改选 9.9.0，重开前另一路径变 9.11.0，仍保留有效的 9.9.0 且不重复写。增加等待写队列后复验。node --experimental-transform-types tests/architecture/nginx-selection.mjs 覆盖空表、失败、迟到、竞争写保护。现有 bin 字段无法复原退出期间已选路径原版本，[后审](../../reviews/module.nginx-selection-post.md)有对应反例。
- python3 -B tests/ui/verify-service-table.py --screenshots-dir OUTPUT 实际同版本不同路径重开通过。verify-server-package-rows.py --modules nginx --mode system --screenshots-dir OUTPUT 取消两种真实源操作，比较选版前后偏好。改包源刷新接线后仅重验 --mode controlled 私有 PTY、verify-static-release.py --cache-only 三段实窗，全部通过。Nginx 限定 tsc 及架构检查通过。

## 身份与备注补验

- a6faa02d1dda59503d3b73068a3d1bea908d9c76。[实窗和数据](module.nginx/selection.md)与[独立后审](../../reviews/module.nginx-selection-post.md)。离线换版反例已修复。新增可选 identity，可信只读操作 nginx.ext.versionProfile，旧 get/saveChecked 三字段保持。旧三字段记录缺少先前版本，首次匹配按 bin 兼容，不单独补写。verify-package-sources.py --module nginx 实窗四段通过，旧偏好文件逐字节未变。
- python3 scripts/check-wire.py --write --self-test，82 类型与 606 方法匹配。python3 scripts/check-architecture.py --self-test 反例和 --runtime 均通过。cargo test --locked -p flyenv-application --test capabilities module_owned_readonly 1/1，--lib version_migration::tests 5 通过 2 忽略，--test nginx_mcp -- --ignored --nocapture 在同样两个独立程序上 1/1。rustfmt、Nginx 定向 tsc、Clippy 通过，首次 Clippy 指出 or_else 无需延迟，改为 or 后通过。

## 安装行及命令

- 65740e41、a271d5ed。[PATH、扫描及别名](module.nginx/commands.md)均在独立临时 HOME 完成，未改用户 shell。后审另验实际修改别名后取消，登记与命令字节不变。

## 首次启动与模板终态

- cb105b69。[五项补验](module.nginx/factory.md)和[独立复核](../../reviews/module.nginx-factory-post.md)取代前期初始化即写五项的记录。根和 NSH 锁文件只增加 Nginx 对已锁定 nix 的引用。架构和模块 Clippy 通过。host_sites.rs 全文件格式检查仍涉及起点已有第 889 行非本目标格式，保留原状。

## 配置交换与未决边界

- d11f6a26。[原生面板与文件字节](module.nginx/panels.md)和[独立后审](../../reviews/module.nginx-window-post.md)确认草稿、取消、正式保存与超限。另存建议文件名仍与原版不同，隐藏文件选项未验。
- NG04 的旧卸载实测仅证明普通确认、取消、运行中拒绝及保留缓存。原版 src/render/components/ServiceManager/delDialog.vue 的确定按钮定位文件，受管目录强删另需输入 Force Delete。Rust 的 catalog_rows 尚不返回 removal_identity，不能据旧测试关闭确认后换目录、停止失败及手动定位。
- python3 scripts/check-migration.py --target module.nginx --self-test 退出 1，缺 docs/v1/acceptance/module.nginx.json。未完成九项，尚未做当前冻结运行验收。
