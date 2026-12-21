# MySQL macOS V1 · 受管实例

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，起点 a7fd953a。macOS 15.0.1 arm64、Rust 1.100.1、NSH 0.8.1。进程 PATH 前置 $HOME/.cargo/bin 解决 MacPorts rustc 1.86 版本不兼容。原版 clean，新版已有的 Tools、主题及文档差异未纳入提交，窗口使用工作树共享主题和图标。下述通过项均退出 0，保留有效。用户排除具名组。

## 普通服务与消费者

S1 复用 [201681f 实机](../mysql-family.md)、[848f542 窗口](../mysql-family-window.md) 和 [跨版本直切](../../../reviews/mysql-family-post.md) 的 MySQL 两版身份、数据隔离、认证拒绝、占端口恢复、错误与慢日志和重开。新增可选 dump 指纹不改变扫描缓存键，缺失不影响服务。原版 mysqld_safe 映射沿用 version_migration/install.rs。普通侧栏、托盘、startupTargets 和 MCP 仍通过同一注册服务与文档 provider，未改消费者执行分支。

## 产品入口

b7338706 生产代码。用 tests/ui/verify-mysql.py 的 App.tsx 后台 AppKit 开发宿主，每次新建数据根、随机端口和临时 HOME，产物在仓库外生成后归档。脚本拒绝窗口期间 rebuilt App.tsx。没有发行包或系统包写入。

- E1/E2 运行 python3 -B tests/ui/verify-mysql.py /tmp/mysql-final。窗口 62896、62930。点击 MySQL，选择 9.6.0，核对五个标签、行菜单、85% 抽屉、空列表、600 点建库表单和空用户名。1200×800 英文浅色，9.6 运行、5.7.44 停止。用 python3 tests/parity/original-renderer/mysql-family-manage.py 生成原版 Vue 只读夹具同状态对照。原版保留组标签供核对，原生未注册。工具栏用通用网页图标，显示私有套接字。
- E3 运行 nsh test tests/ui/MySQLManage.test.tsx --target macos，11b26e8d 的 800/1200 两档 AppKit 夹具通过。名称同步、短名拒绝、切换字符集清校对、勾选、显隐、取消口令表单。后审发现的用户名初始值由 E2 在真实窗口补验。
- C1 同 E1，常用项从 3306 改临时端口，保存后断言 my-9.6.cnf，再从安装行启动。当时的只读 socket 已由 C2 取代，query_cache_size 仅 5.x 显示。
- A1/B1 同 E1，输入 sampledb、选择 utf8mb4_bin、创建并验证设置文件 0600，中文备注回车保存，勾选并通过下拉设置目录，导出 SQL 含该库名。关闭抽屉、停止到 PID 消失，同目录重开，在管理页启停并读回备注。首次 11b26e8d 连续窗口命令在备份前连接断开，根因未确定。按临时目录和进程收据核实，回收残留进程；补异常回收、分步等待弹窗和落盘，改用独立输出目录，冻结窗口通过。
- [原版服务](original/original-mysql-service.png) / [原生服务](service.png) · [原版管理](original/original-mysql-manage.png) / [原生管理](manage.png) · [原版新增](original/original-mysql-add.png) / [原生新增](add.png) · [常用配置](common.png) · [备份](backup.png)。建库截图仅含临时空实例的随机测试值，实例已删除。

## 安装来源

- P1 65e59826 执行 cargo test --locked -p flyenv-application --test mysql_sources -- --include-ignored --nocapture，live_catalogs、admin_download 通过。真实只读 Homebrew 查到 mysql 与 8.0、8.4、9.7，MacPorts 按 server 描述过滤并配对 -server，识别已装 mysql57。
- P2 同次 private_port_pair 因 /var 与 /private/var 管理器收据路径不一致失败。保留 PATH 字面值后只跑 cargo test -p flyenv-application --test mysql_sources private_port_pair 通过。私有 port 脚本、真实 PTY，拒绝缺确认请求，验证 clean 与 install 同时带 mysql987 和 mysql987-server，退出码 17 透传并关闭会话。按任务书不安装、升级或卸载真实系统包。
- P3 b7338706 执行 python3 -B tests/ui/verify-mysql.py /tmp/mysql-pkgs --scenario packages，窗口 62973。[初次缺 HOME](brew-no-home.png)按真实错误展示，配置临时 HOME 后切换 [Homebrew](brew.png) 和 [MacPorts](port.png)，分别断言 mysql@ 与 mysql57。

## phpMyAdmin

- H1 同 P1，真实上游下载立即取消，无根目录，再试校验 SHA-256 并发布，复用同目录，删除测试副本的 index.php 后拒绝重新安装。下载策略固定 files.phpmyadmin.net 的 5.2.3 all-languages 和对应 .zip.sha256，未沿用原版动态 latest。
- H2/H3 在 c6f1f2ca 窗口 63145 运行 python3 -B tests/ui/verify-mysql.py /tmp/mysql-site5 --scenario site --php /Users/x/Library/PhpWebStudy/app/static-php-8.4.23/sbin/php-fpm。首次系统异步 AlertDialog 等待超时，AX 与测试宿主同时响应又报 no dialog is shown。改用原版 500 点弹窗层次，进度用 NSH 横条。实际 [取消后重开](site-confirm.png) → 确认 → [下载](download.png) → 校验 host.json 和目录 → 完成确认 → [站点待启动](site.png)。独立临时站点，未写系统 hosts 或证书。真实 PHP mysqli 加载新站 config.inc.php 认证 SQL，@@port 等于随机端口。停止后同一脚本走 503 分支。PHP 直接读配置的验证不涉及公共 DNS、外部浏览器或已存在的第三方站点。
- H4 7135723f 窗口 63235。后审发现仅凭注释前缀识别可能覆盖用户改动，改为匹配完整模板，cargo test --locked -p flyenv-mysql-family rebind_only_unmodified_owned_configuration 通过。重跑上面的 site 场景在全新实例完成绑定，追加自定义行后再次点击 phpMyAdmin，[显示保留提示](site-preserve.png)，校验内容逐字节不变，停止分支仍生效。

## 恢复与工程检查

- R1 7135723f 窗口 63280。python3 -B tests/ui/verify-mysql.py /tmp/mysql-reset --scenario reset。取消维护后 PID 不变且无管理记录；生成测试值只更新本地记录时原 PID 未变，列表出现错误与重试。确认重置后验证 PID 更新、列表恢复、[抽屉状态](recovery.png)及最终停服。真实新旧口令、逐用户及多库导回另见 [DB-ACCOUNT.1–4、DB-RESET.1–2、DB-BACKUP.1–3](../mysql-management.md)。
- L1 使用 ohmyrust doctor --json --cwd .、cargo check --locked -p flyenv-mysql-family、cargo clippy --locked -p flyenv-mysql-family --all-targets -- -D warnings、nsh check 和针对 Composition.ts 的 TypeScript 检查。只执行目标检查，未运行全 workspace gate。
- L2 组合根注入 Hosts 与 MySQL 实现。首次架构检查指出跨模块私有导入，改由 Composition 组合后 python3 scripts/check-architecture.py --runtime 和 --self-test 通过。python3 scripts/check-wire.py --write --self-test 初版 583 方法，因增加 bindAdminSite 补跑后 81 DTO/枚举、584 方法，错误样本被拒绝。管理操作只暴露给 mysql，MariaDB 不注册。状态型 wire 外形夹具另有真实调用验证。冻结 SHA 后仅文档更新不失效。

## 用户反馈后的冻结验收

P3 旧截图与只检查行存在的断言失效，以下证据替换该结论。生产代码 03f8036e 和 6330d175，后续 499ae4eb 只修订测试。运行 python3 -B tests/ui/verify-mysql.py /tmp/myfinal --scenario 加下列场景名，App.tsx 1200×800，独立根，拒绝热重载。

- P3 packages 64052。真实管理器只读，[中文列表](brew.png) 严格断言 mysql、mysql@9.7、mysql@8.4、mysql@8.0 的全序和更新按钮。已安装 9.6.0。[切至 MacPorts](port.png) 仍列出 mysql57，显示本机索引过期的警告。63745 的 waitUntil 返回数字，改为布尔后 63897 英文通过。64003 中文设置漏填 accent，修复夹具后 64052 同时断言中文表头和没有错误。
- P4 install 63971。隔离脚本 tests/fixtures/mysql-catalog/brew 读写临时标志，用真实 PTY 和普通产品按钮执行。脚本声明真实 Cellar 位置以验证同根守卫，不调用系统 brew。增加三段伪版本 8.91.0 验证原版排序键。[安装](install.png) 替换列表，从服务页[返回](reattached.png) 后保持输出。[成功](finished.png) 确定后恢复列表，确认卸载，随后模拟[失败 17](failed.png) 与取消自动回表，命令计数无重放。
- P5 install 63971。[安装未结束时从服务页启动](parallel.png) 实际 9.6.0，PID 51296。卸载测试版本、失败和取消后 PID 不变，最终停服。63860 初验后增加目标符号链接保护、禁用获取 PTY 前的取消，因而在 63971 重新验证。cargo test --locked -p flyenv-core --lib package_manager 通过 50 项，含同目标、近似名称、符号链接、依赖与缺失路径。普通写入之间继续串行。没有实际安装、更新或删除本机系统包。
- E4 switch 64065。同一临时端口，9.6.0 PID 53081 运行时[悬停目标行](hover.png)，点击启动后[切至 5.7.44](switched.png) PID 53157。检查旧 PID 文件已消失、进程路径、数据目录和停服回收。64005 二次打开配置时保留常用页，等待原文编辑器超时，改为等待实际可见的端口输入框。
- L1/L2 增量通过 cargo clippy --locked -p flyenv-core -p flyenv-mysql-family --all-targets -- -D warnings、nsh check、TypeScript Composition.ts、python3 scripts/check-architecture.py --runtime 和 --self-test。沿用 P1、P2 与 SQL 验收。未更改跨桥序列化字段，BrewLookup 是模块内部声明。

## 三版本服务页复验

原版 c39c72df，反馈前 6d99e983。Rust c8b0e93a，生产页面 9dd2f0ca，视口脚本 a1ff2931。原机 macOS arm64，App.tsx 开发宿主，临时数据根和端口。旧图仅代表当时状态，以下替代 E4 及服务页外观证据。

- E5 冷扫描与刷新。用户图中 8.4.13.1_1 标红，重开隔离窗口 64541 时 8.4.13 已可探测，无法还原当时该行的错误。实际 9.6.0 的 mysqld -V 退出 SIGABRT，dyld 提示缺少 libprotobuf-lite.33.4.0.dylib。系统 opt/protobuf 指向 37.0，两个 MySQL 的 INSTALL_RECEIPT.json 分别记录 33.4_1 和 37.0。仅向标准 Homebrew Core MySQL 子进程传入本机已存在的依赖目录作备用搜索路径，不写入用户环境或系统软链接。缺失、越界、链接目录与伪收据的过滤见 runtime.rs。收据所需的旧库若已删除仍会失败。版本取自 mysqld --no-defaults -V，忽略用户选项文件与包修订号。三行实测 9.6.0、8.4.13、5.7.44，点击刷新后顺序不变。
- E6 三个启动目标。运行 python3 -B tests/ui/verify-mysql.py /tmp/mysql-three-final --scenario versions --mysql 加实际程序。[64738 MySQL 9.6.0](running-9.6.png) 使用 /opt/homebrew/opt/mysql/bin/mysqld，[64782 MySQL 8.4.13](running-8.4.png) 使用 /opt/homebrew/opt/mysql@8.4/bin/mysqld，[64758 MySQL 5.7.44](running-5.7.png) 使用 /opt/local/lib/mysql57/bin/mysqld。用客户端分别执行 SELECT VERSION(),@@datadir，确认返回值和独立目录，停服后确认 PID 文件消失。首轮测试脚本直接运行损坏的 9.6 服务端获取预期值，改为同安装客户端读取参考版本并核验真实 SQL。64647 未提供 PHP 运行时导致等待弹窗超时，补 --php ~/Library/PhpWebStudy/app/static-php-8.4.23/sbin/php-fpm 验证[图标与安装确认](admin-entry.png)，取消无下载。64703 同时检查宿主时出现热重载，废弃。64782 单独重跑，临时 native_window.py 调整 --window-size 仍实际为 1200×800。
- E4 64837。python3 -B tests/ui/verify-mysql.py /tmp/mysql-three-final --scenario switch 使用 app.setViewport(1448,1055)，实测输出 2896×2110。[9.6 选中](three-stopped.png) → 9.6 启动 → 悬停 5.7 行启动 → [5.7 运行](three-switched.png)。核对 PID 换代和命令行后停止。按原版移除常驻 socket 文字与普通底栏，连接信息在配置中，运行程序失去对应行时保留紧急停止。只在 MySQL 使用 64 点头部和 59 点表格行。测试 PATH 前置服务器目录，环境变量勾选随真实路径变化。共享侧栏遵循本仓库可见性偏好，未恢复具名群组。
- 回归。FLYENV_TEST_SQL_BINS=/opt/homebrew/opt/mysql/bin/mysqld:/opt/homebrew/opt/mysql@8.4/bin/mysqld cargo test --locked -p flyenv-application --test mysql_family two_series -- --ignored 验证两套真实实例。FLYENV_TEST_MYSQL_BIN=/opt/homebrew/opt/mysql@8.4/bin/mysqld cargo test --locked -p flyenv-application --test mysql_management manage_owned_server -- --ignored 通过，含备份、改密和导回。cargo test --locked -p flyenv-mysql-family 的四项测试、对应包 clippy --all-targets -- -D warnings、nsh check、TypeScript Composition.ts、python3 scripts/check-architecture.py 均通过。无桥接字段变化。

### 7936bb75 · 配置和管理复验

使用 macOS arm64 的 AppKit 产品窗口，运行 python3 -B tests/ui/verify-mysql.py /tmp/mysql-sock-场景 --scenario 场景 --mysql /opt/homebrew/opt/mysql@8.0/bin/mysqld。重置、建站和切换另传 --php ~/Library/PhpWebStudy/app/static-php-8.4.23/sbin/php-fpm。前两轮 management 出现 rebuilt App.tsx，舍弃这两轮窗口证据。

- C2 [初始配置](socket-defaults.png) 和 [开启并输入](socket-edit.png)。依用户截图，新生成文件省略 port 和 socket 两行，UI 显示未勾选的 3306 与 /tmp/mysql.sock。原版 Config.vue 默认文本显式包含两行。勾选、关掉再开启，输入含空格的绝对路径，保存并以客户端 --protocol=SOCKET 读取 @@socket。8.x 不显示 5.x 专用的 query_cache_size。对带引号的值，表单显示去引号后的路径。重复项仍需源码处理。
- C3 [运行中的管理抽屉](socket-running.png)。停止图标为成功色，停止和重启均 22 点。52197 reset 确认取消不换 PID、维护换 PID、恢复连接、停止释放文件。52227 site 下载并校验 phpMyAdmin，用 PHP mysqli 读取同一实例端口，手改配置保持不动，停服后拒绝连接。切换或重启使 socket inode 改变时，需从 FlyEnv 再次打开站点。52250 switch 经 /tmp/mysql.sock 启动 8.0.46，直切 5.7.44，确认 PID 和数据目录后停止。
- FLYENV_TEST_MYSQL_BIN=/opt/homebrew/opt/mysql@8.0/bin/mysqld cargo test --locked -p flyenv-application --test mysql_management manage_owned_server -- --ignored 通过。保存不同目标尚未重启时，建库仍发往原进程。独立实例的导出与导回通过。
- 52273 和 52306 management 使用 /tmp/mysql-sock-final。中文实窗 1451×1055，打开配置、输入、保存、启动、建库、中文备注、备份、关停，再次打开同一临时根，从管理抽屉启动及检查备注后停止。两次会话均无热重载。
- FLYENV_TEST_SQL_BINS=/opt/homebrew/opt/mysql/bin/mysqld:/opt/homebrew/opt/mysql@8.4/bin/mysqld cargo test --locked -p flyenv-application --test mysql_family two_series -- --ignored 通过。9.6 和 8.4 实查 @@socket，旧版精确模板在内存按默认值打开，读取不改磁盘，定制端口和注释原样读取，拒绝相对、父目录和重复项。
- L1/L2 运行 cargo test --locked -p flyenv-mysql-family，5 项通过，覆盖占用、链接和 PHP 模板。cargo clippy --locked -p flyenv-mysql-family --all-targets -- -D warnings、ohmyrust doctor --json --cwd .、nsh check、Composition.ts 类型检查、python3 scripts/check-architecture.py 和 python3 scripts/check-migration.py 通过。桥接类型未变，沿用版本管理与安装窗口证据。

### E7 · 管理页服务进度 c2baa290

原版 c39c72df。macOS arm64 中文浅色，AppKit 1451×1055。执行 python3 -B tests/ui/verify-mysql.py /tmp/mysql-spin57 --scenario transition --mysql /opt/local/lib/mysql57/bin/mysqld，55288 通过。服务按钮组原位切换为单个进度图标，正文保持停服提示或表格，没有加载文字。检查进度位于添加数据库左侧、建库禁用、关闭和 phpMyAdmin 可用，操作结束后按钮恢复并检查 PID。占用测试端口复验启动失败。

[启动](transition-start.png) · [停止](transition-stop.png) · [重启](transition-restart.png) · [失败后恢复](transition-failed-start.png)

既有服务占用默认 socket，首轮改用独立路径。8.0 的停止快于两次窗口采样，未将超时当作通过。python3 -B tests/ui/verify-mysql.py /tmp/mysql-spin-final --scenario transition --mysql /opt/homebrew/opt/mysql@8.0/bin/mysqld 在 55349 通过。为观察[停止中](transition-stop80.png)，测试核验独立进程命令、数据目录和 socket 后短暂暂停该子进程，finally 恢复。生产时序未变。

nsh test tests/ui/MySQLManage.test.tsx --target macos 在 800 和 1200 宽度通过。nsh check、Composition.ts 类型检查、架构和迁移检查通过。沿用 Rust、安装和数据库证据，桥接和后端没有变化。

### E8 启动失败消息

macOS arm64，中文浅色 1451 × 1055。运行 `python3 -B tests/ui/verify-mysql.py /tmp/mysql-toast5 --scenario toast --mysql /opt/homebrew/opt/mysql@8.0/bin/mysqld`，55885 会话通过。使用隔离 socket 和临时监听器制造端口冲突。首版窗口 Overlay 被原生 Sheet 遮挡，改为最内层宿主渲染。[抽屉](toast-drawer.png)与[服务页](toast-service.png)都只显示一条错误，顶距 16，中心 x 725.5。手动关闭保留抽屉，服务页自动消失，两次均无 PID。保留实际端口错误。未修改用户的默认 socket 或服务。

去重调整前另跑 `python3 -B tests/ui/verify-mysql.py /tmp/mysql-toast57 --scenario transition --mysql /opt/local/lib/mysql57/bin/mysqld`，55810 会话启停、重启及失败恢复通过。最终版通过 nsh check、../FlyEnv/node_modules/.bin/tsc -p /tmp/mysql-integration.json、python3 scripts/check-architecture.py 和 python3 scripts/check-migration.py。仅测 macOS，未实测长文、悬停、Esc 和连续堆叠。
