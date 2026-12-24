# mysql · 独立后审

审查人 /root/review。范围为 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 普通 MySQL，见[前审](mysql-pre.md)。核对 a7fd953a 至 65e59826 和 11b26e8d 的生产改动、测试与 [MySQL 实机记录](../evidence/macos/mysql-management.md)，不含具名群组。以下为独立复核已运行结果，不重复执行同一 SQL 场景。

## 首轮结论与处置

1. **高，mysql.phpmyadmin**。原版使用默认 Unix socket，新服务使用应用根私有 socket。65e59826 admin_site.rs 只校验和发布上游文件，11b26e8d Hosts/MySQLSite.ts 创建网站时没有实例连接信息。默认 localhost 不能保证指向所选受管实例，可能触及别的本机实例。需绑定私有端点或阻止不安全的登录，核对切换版本、停服与已有站点，不能以下载通过代替建站和登录验证。
2. **高，mysql.accounts**。重复对已有库授权时 accounts.rs 无条件写空备注，已由 account_reconciliation 首跑复现（预期保留，实得空）。另需避免无有效用户快照时清空所有保存值。对新增、授权撤回、删除用户与删除数据库分别做增量回归。
3. **中，mysql.entry**。[原版](../evidence/macos/mysql/original/original-mysql-add.png)初始用户名空白，原生初始 root，输入库名后才被覆盖。应按模式初始化。首次正式窗口在备份步骤 NSH 连接断开，已完成的入口和建库截图有效，备份、关闭和重进需补证。
4. **验证边界**。抽屉中触发 phpMyAdmin 时取消与进度仅在服务页工具栏，需确认可达性。备份业务按原版无单独的运行中取消按钮，文件选择取消、宿主取消与部分失败不可混算。已有站点按名称匹配，原版服务入口还查应用标记。无需为此扩大到重做其他模块。

## 已核

- [服务](../evidence/macos/mysql/service.png)、[管理](../evidence/macos/mysql/manage.png) 对照同目录 original，1200×800 英文浅色、9.6.0 选中运行、5.7.44 停止、空表。原版隔离窗口保留 280px 侧栏空间，无真实外框。原生侧栏、五页顺序、安装行、抽屉 x180 和工具栏、表头顺序及空态吻合。额外 socket、状态栏，phpMyAdmin 通用图标及 Error Log / Slow Query Log 文案不同。建库 600px、字符集默认、校对默认、口令生成、取消确认均在，自动焦点与确认文字适配。常用项私有 socket 不可写，9.6 隐藏 query_cache_size。800 与 1200 的 MySQLManage.test.tsx 两项通过，仅证明模拟服务的操作，不证明 OS 或代次拒绝。
- DB-ACCOUNT、RESET、BACKUP 核对 mysql_management.rs 的实际 AppContext 请求及两版记录。运行期 generation、bin、健康探测与操作锁按请求验证，重置通过停服、无网络 init-file、真实认证和回收后独立重启。密码只在显式动作返回，私有文件仍是明文。导出同安装指纹、独立发布不覆盖、缺库与错误密码错误码、Unicode 新实例导入、外链拒绝、配置换代和旧请求拒绝有覆盖。普通服务与日志未改行为部分沿用 [旧实机](../evidence/macos/mysql-family.md) 和 [旧窗口](../evidence/macos/mysql-family-window.md)。
- mysql.packages 按 macOS 原版仅 Brew/Port，Port 伴随 -server。实际只读目录查询及隔离 phpMyAdmin 下载、取消、重试和损坏拒绝通过。Port 私有脚本首次 /var 与 /private/var 路径断言失败，复测私有 PTY 通过，未实际安装卸载系统软件。已查 wire 输出与 Cargo/frontend 边界通过，状态型 wire 样例仍需依赖实机断言。

上述开放项已反馈主代理，首轮不签整体通过。

### 增量复核

- 发现 2 已关闭。复查 accounts.rs 79abc0e7 按库保留备注并仅更新用户，空用户集合提前返回。account_reconciliation 实机复测 8.12s 通过，覆盖重复建库、新增第二账号、撤销权限、删除账号与数据库、重新创建。空账号集合保留凭据和备注的单测通过。
- 发现 3 的初始值修复已核对 ManageEditor.tsx 62e71511，仅建库模式为空。后续窗口图与备份结果仍需核对。

### b7338706、c6f1f2ca 增量与 ID 对照

Reviewer /root/review 复查这两次 diff、verify-mysql.py、[正式窗口及截图索引](../evidence/macos/mysql/README.md) 和管理、包、站点三次执行输出（62896、62930、62973、63145），以及第二次 wire 检查（81 DTO / 枚举、584 个方法，负例被拒）。以下仅计 macOS arm64，未覆盖安装卸载真实系统软件、外部 DNS、证书变更、浏览器登录、强制杀死宿主。

| ID | 后审结论 |
| --- | --- |
| mysql.entry | 通过 E1–E3。原生服务/管理/建库与原版同状态对照，初始用户名现为空，截图与字段断言一致，组已排除。 |
| mysql.common | 通过 C1。常用端口从表单写入版本配置后启动，站点测试又由 PHP 认证读取实际端口。旧原文/日志仅复用 S1 对应项。 |
| mysql.packages | 通过 P1–P3。真实目录与两来源页面、缺 HOME 错误、Port 伴随包 PTY 失败传播均已核实，实际系统写入不在授权范围。 |
| mysql.accounts | 通过 A1、DB-ACCOUNT.1–4。表单校对与建库成功，中文备注关闭重开保持，二版本重复授权与清理增量已覆盖。 |
| mysql.reset | 通过 DB-RESET.1–2、R1。AppContext 真实实例恢复 root 及普通用户，拒绝旧代次和探活用户。正式 AppKit 窗口验证 root 取消、仅保存与确认重置后恢复。 |
| mysql.backup | 通过 B1、DB-BACKUP.1–3。断线后分步等待和独立数据根补测，勾选、目录、发布文件、停止与重开通过，SQL 回灌与失败保护另由后端实测。 |
| mysql.phpmyadmin | 通过 H1–H4。下载取消、重试、站点、新弹窗、私有实例连接及用户自定义配置保护均已核实。 |

站点初版问题已关闭。安装初态禁用，bindAdminSite 用 manage 的活动 bin、generation 与真实探测校验，PHP 配置明确私有 socket。以实际 PHP mysqli 读回目标端口，停止后脚本走 503 分支。现有第三方根仅提示后打开；管理抽屉先关闭再进入站点弹窗，进度与取消不再被遮挡。原生截图中下载为 0% 初态，后续由 host.json、配置与 PHP 断言确认。站点服务器未启动时只提示检查服务与解析。

新增保护问题：b7338706 仅用固定注释前缀识别生成配置，若用户在原文件末尾追加自定义设置，下次绑定会覆盖。已反馈，需按完整模板验证后再覆盖。

**mysql.phpmyadmin 配置保护已关闭，后审通过。** 复核 admin_site.rs blob 6a552a8a91566453ddc6496bcb2361c47cd52c69。写入前比较完整禁用模板或同一私有目录、数字 X.Y.sock 对应的完整旧模板。rebind_only_unmodified_owned_configuration 测试通过，覆盖追加文本、改主机、外目录与非系列文件的拒绝，以及原模板允许再绑定。生成 PHP 文本与原有 H2/H3 初始禁用路径语义未变，增量复用 PHP 实测。目标 crate 检查通过。

### 7135723f 最终窗口增量

Reviewer /root/review 核对该提交 tests/ui/verify-mysql.py、新增两次窗口执行结果及[证据索引](../evidence/macos/mysql/README.md)。均为 MySQL 9.6.0 的 App.tsx 开发宿主。

- R1 窗口 63280 返回 PASSED reset。取消后 PID 不变且无管理记录。只保存生成值后 PID 不变，出现重试。确认 root 重置后 PID 改变、编辑器关闭、[管理抽屉恢复](../evidence/macos/mysql/recovery.png)、重试消失，最终停服回收。独立验证新旧凭据的证据仍为 DB-RESET。
- H4 窗口 63235 返回 PASSED site。首次 PHP 认证确认目标端口，修改临时站点配置后再打开，[明确提示保留用户配置](../evidence/macos/mysql/site-preserve.png)，脚本断言配置逐字节未变。停服后 PHP 仍返回 stopped 分支。关闭配置覆盖风险。

**最终结论**：/root/review 同意以上七项在本轮 MySQL macOS arm64 范围通过独立后审，无未解决的高优先级发现。首轮窗口连接断开的原因未定位，补验成功；系统级改写、已存在的外部站点与非 macOS 平台均不计为已实测。

### 用户反馈增量复审 · Homebrew 和其他版本启动

Reviewer /root/review 对照原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 和 104f51c0..6330d175 实际变更。本次只复验 mysql.packages、mysql.entry 命中项。旧 P3 未断言顺序和装卸中行为，不能覆盖本次反馈。

- **排序通过**。PackageSources.releaseKey 按原版 brew/setup.ts 的可用版本字段拼接数字键后稳定降序，仅显式启用的 MySQL 生效。App.tsx 64003 实际 Homebrew 全序 mysql → mysql@9.7 → mysql@8.4 → mysql@8.0，MacPorts 切回 mysql57 正常。63971 额外的三段 8.91.0 排在四段 8.4.13.1 之后，符合原版算法。64003 的设置夹具漏 accent，截图仍英文且出现初始化错误，已反馈，不能用此轮证明中文界面。
- **安装窗口通过**。App.tsx 63971 点击安装进入版本页内联 PackageTerminal，截图确认列表替换、运行状态、可见 PTY、取消、离开重挂、成功与失败 17 终态确认。卸载保留删除确认，升级仍有预览。运行和刷新由 BrewUpdates 维护，检查未取得 PTY 时不可误取消；取消后自动回表。隔离 brew 脚本只写临时标志，确认实际命令、环境与三次安装请求，未装卸系统软件。
- **安装期间启动独立版本通过**。63971 私有 mysql@8.91 模拟安装尚未释放时从服务页启动实际 9.6.0，返回任务后安装完成、卸载、失败和取消，原服务 PID 仍在，最后停止并核对 PID 文件回收。03f8036e 让 MySQL provider 独立申明同一 Cellar 的兄弟公式，仅目录已安装、路径可解析且独立时豁免，保留目标和未知依赖互斥，禁止顺带升级已装依赖者。核心包管理 50 项通过，包括别名、缺失路径、同目标与依赖，clippy 通过。没有变更普通服务独占语义。
- **补验通过**。499ae4eb 仅调整测试。64052 完整偏好下再查真实来源，断言“可用版本”、全序和无错误提示，中文截图顺序清晰，Port 页保留管理器自身的索引陈旧警告。前次 64005 切换脚本二次进入配置时等候原文编辑器超时，截图显示已保留常用标签，修正等待目标。64065 在同一独立根与临时端口从 9.6.0 运行态悬停 5.7.44 整行，截图显示启动三角。点击后旧 PID 文件消失，新 PID 不同，ps 核对实际 MacPorts 二进制及 data-5.7，选中行和 socket 切至 5.7，停止后 PID 文件回收。两种情况均有证据：包操作中允许独立安装运行，以及普通 MySQL 在版本间独占切换。真实系统包变更未执行。

**结论**：以上三条反馈通过增量复审。测试使用真实 AppKit 窗口、真实版本目录和服务进程，装卸写入一项使用隔离管理器与真实 PTY。无新增阻塞级问题。

### 三版扫描与服务页独立增量后审

Reviewer /root/review 复核 6d99e983..9dd2f0ca、视口测试 a1ff2931、实际 AppKit 截图及执行结果。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。前次两版通过不能证明安装第三版后的依赖状态。

- **mysql.entry / S1 通过**。本机旧窗 before.png 的 8.4.13 已有版本号，失败的是另一 Homebrew 行。实际目录为 mysql@8.4/8.4.13.1_1，不能把包修订直接当成引擎版本。核对 9.6.0 安装收据引用 protobuf 33.4_1，仍有 libprotobuf-lite.33.4.0.dylib；8.4 的收据指向 37.0。runtime.rs 只为标准 Homebrew Cellar 内的 mysql 或带数字版本的 mysql@ 目录读取 homebrew/core 收据，过滤跨目录、外链目录和缺失项，通过子进程级备用搜索路径传入探测、配置检查、初始化、运行、客户端与导出。仍需真实 mysqld -V 成功，未根据目录猜版本，不写系统链接。依赖已清除或非标准前缀时该补救不适用，失败应保留诊断。
- **真实验证**。64703 出现 rebuilt 标志，废弃该轮。64738、64782、64758 三个冻结宿主分别通过 9.6.0、8.4.13、5.7.44，刷新前后顺序一致，真实回环 SQL 验证 VERSION() 与 @@datadir，停止回收。模块 4 项测试、双系列真实认证隔离、8.4 的 manage_owned_server（16.15s，含账户、重置、导出和回灌）、clippy、架构与 NSH 检查均通过。
- **mysql.entry / mysql.phpmyadmin 展示通过**。原版三色 SVG 路径经格式压缩，图标 29 点，目录按钮后可点击打开并取消安装弹窗。正常服务页移除 socket 字样和运行/PID 底栏，开关及行启停状态保留。缺失运行行时仍保留安全停服入口。配置与 phpMyAdmin 的实际私有端点不变。共享 Header 和 ServiceManager 尺寸只在显式启用时改变。
- **同尺寸切换通过**。64782 的截屏实际为 2400×1600 像素，只按 1200×800 点计。64837 的 app.setViewport 明确设置 1448×1055，three-stopped.png 与 three-switched.png 均为 2896×2110 像素。中文浅色下三行路径可见，悬停另一行后从 9.6 切至 5.7，旧 PID 文件消失，核对新进程命令和 data-5.7，再停服回收。

本轮无新增阻塞发现。以上结论限 macOS arm64 已有安装与隔离数据，不推及外部终端直接执行旧版 mysqld、缺失依赖的自动安装或其他平台。

### Socket 配置、管理和共享端点独立增量后审

Reviewer /root/review，基于 95c7c671 后的 MySQL 工作树、固定原版 c39c72df 以及本次实机测试。此次覆盖原先“常规服务始终使用只读私有 socket”的结论，不影响 MariaDB。

- **mysql.common / mysql.entry**。新模板省略 port 和 socket 两行，常用面板显示 3306、/tmp/mysql.sock，初始均未勾选。这与原版显式写入默认项的表示不同。缺失或空 socket 的运行默认值一致。支持启用、去引号、带空格路径和关闭后回退，校验绝对路径与长度。旧版仅完全匹配生成模板时返回新默认内容，保留磁盘 revision，不在读取时写回；修改过的 port、socket 或附加注释不匹配此分支。旧默认文件在实际保存前磁盘可能仍显示旧路径，应以读取结果及运行中 SQL 为准。
- **端点所有权**。常规启动前及初始化后检查目标 socket 与 .lock 是否已存在。已有链接、锁和活动监听直接报错，不主动删除。never_replace_a_socket_symlink_or_lock 单测覆盖锁文件原文、悬空链接及占用失败后仍可连接的 UnixListener。启动记录 active_endpoint，管理依赖安装、运行代次、peer PID、SQL 版本、端口与 datadir 核验。即使文件修改也不会把运行任务重定向到新配置。
- **mysql.accounts / mysql.backup / mysql.reset**。查询与导出使用同安装客户端和当前运行 socket；准备及重置操作隔离在私有端点，维护客户端跟随，成功后从正式配置重新启动。管理抽屉停止与重启图标为 22 点，运行停止图标使用成功色。首次窗口日志出现 rebuilt App.tsx，不当作冻结结果。
- **mysql.phpmyadmin**。绑定当前 socket 的路径和 inode，类型或 inode 变化时配置返回 503。重启或切换后需从 FlyEnv 重新打开以更新绑定。沿用旧私有模板完整比对，对新模板完整比对路径及 inode，已修正路径含分隔字样时的解析。对用户编辑过的配置拒绝覆盖。inode 是防止误连的额外检查，不代表持续的进程身份证明。

**7936bb75 增量结论**。核对 5 个模块单测和 manage_owned_server 21.14s 通过，后者覆盖含空格的 socket、运行时更换磁盘配置仍可对当前实例建库、密码维护、多库逻辑备份与新实例回灌。首次及 52142 宿主报告 rebuilt，均不计为冻结通过。独立复查 8.0.46 下的四组通过窗口：

- 52197 reset，确认前取消不换 PID，仅保存错误值触发重试，提交重置后 PID 更新，recovery.png 可见绿色暂停形停止按钮和普通重启图标，最终停止清理。
- 52227 site，defaults.png 和 common.png 对照显示默认未选与自定义启用状态，实际 SQL 返回含空格的自定义路径，PHP mysqli 认证读取正确端口，修改生成文件后保留自定义内容，停服后配置拒绝连接。
- 52250 switch，实际连接 /tmp/mysql.sock 并核对 @@socket，8.0.46 运行时悬停切换至 5.7.44，核对 PID 与进程命令并停止。没有用原版命名管道或外部系统服务代替。
- 52273 / 52306 management，/tmp/msrun-final 通过。复核 /tmp/mysql-sock-final 中 defaults、common、manage、backup 四张图，默认值未勾选，启用后指向带空格的自定义路径，管理抽屉可见绿色停止和普通重启按钮。SQL 核对实际 socket，创建 sampledb、写入中文备注、备份文件内容及重开备注检查通过，停服清理 PID 和自定义 socket。

**旧模板回归**。核对工作树 mysql_family.rs 与 /tmp/mslegacylog，two_series_preserve_authenticated_data_and_reject_foreign_targets 通过（22.02s）。测试按隔离目录和 uid 构造旧私有路径，改端口并附注释的配置原样返回，未改模板读为新默认且磁盘原文保留，保存后启动用 SQL 核实 /tmp/mysql.sock。覆盖相对路径、上级目录、单引号及换行注入拒绝。此项使用构造的旧文件，未操作用户真实数据库。

以上运行端点、配置交互、维护、备份、站点及运行颜色的增量复审通过。保留共享路径占用即拒绝启动的安全行为。

### mysql.accounts / mysql.entry 管理页启停进度独立后审

Reviewer /root/review。对照原版 c39c72df 的 Manage/index.vue、独立前审、6c295b1d 后的 src/modules/MySQL/Manage.tsx 与 tests/ui/verify-mysql.py 工作树。只评估 MySQL 管理抽屉。

- **位置和状态通过**。管理页使用控制器和安装 bin 识别当前服务操作，单个 14 点 Loading 在卡片工具栏首位替代服务按钮组，位于建库左侧。RowButton 以 animate-spin 旋转。操作仍交给 serviceAction，目标在 finally 清除。其他版本忙时只禁用，列表读取不在正文插入加载行，数据库写操作仍有独立忙状态。关闭与 phpMyAdmin 在服务操作中可用。关闭再打开及其他版本忙分支按源码复核，未计作独立实窗操作。
- **5.7.44 实窗通过**。核对 /tmp/mspin57 的 55288 会话及 /tmp/mysql-spin57 四图。中文浅色、1451 × 1055、自定义端口和独立 socket。启动时正文是停服提示，重启和停止时为原空表，三图进度均在同一位置。脚本逐次验证服务按钮消失、建库禁用、进度在建库左侧、正文无加载行，结束后恢复按钮并检查 PID 文件。占用端口再启动后 failed-start.png 显示恢复播放按钮，进度消失且无 PID 文件。此图验证失败后的恢复，未断言错误通知文案。
- **8.0.46 复测通过**。此前系统 socket 占用改用独立路径，55314 会话在停止瞬态捕获超时（30.3s），不计通过。复核更新后脚本，仅在非 5.7 停止截图前读取隔离 PID 并匹配二进制、临时 datadir、独立 socket，SIGSTOP 暂停该测试服务，finally 中 SIGCONT 恢复，生产请求和 UI 时序未加延迟。/tmp/mspinfinal 的 55349 会话通过，/tmp/mysql-spin-final 四图与 5.7 同位置、同恢复结果。8.0 停止图验证等待期间的显示，不能据此推断自然停服耗时。

本次进度位置与成功失败恢复通过，无阻断项。以上实窗为 macOS，原版动态状态以固定源码为准，未做原版逐帧比对。

### mysql.entry / mysql.accounts 启动失败提示独立后审

Reviewer /root/review。对照固定原版 c39c72df、前审、5259fc88 后工作树（含新建的 src/components/UI/MessageLayer.tsx）。仅核 MySQL 及其公共提示接入。

- **两处启动失败提示通过**。管理抽屉与服务页由同一 InstalledController 的失败回调进入公共 messageError。Main 与 Sheet 各提供宿主，当前最内层负责渲染，保留独立通知历史和具体错误详情。NSH 以可选中文本显示，不解释进程输出中的 HTML。原版错误文案前增加了本地化的操作失败前缀。其他模块和 MariaDB 未选择此新策略。
- **实窗层级和关闭通过**。macOS 中文浅色、1451 × 1055，8.0.46 使用独立 socket 并用测试监听器占用本次端口。复核 /tmp/mtoastlog2 的 55737 会话与 /tmp/mysql-toast2 中 failed-start.png、service-error.png。两图均为窗口顶中红色消息，覆盖管理抽屉或服务页，正文仍显示具体端口错误。/tmp/mtoastlog3 的 55775 会话新增两处坐标断言通过，顶部 16、中心 x 725.5（容差分别小于 1、1.5）。仅一条错误，旧通知未同时出现。管理页进度已清除，叉关闭后抽屉保留。服务页提示 5 秒内自动消失。两次失败均无 PID 文件。
- **时序按源码核对**。每条消息使用独立 3000ms 计时器，移入暂停、移出重计。Overlay 取消时关闭最新一条。长文、悬停、键盘取消、多条堆叠未独立实窗验证。上述时间上限断言不能替代精确测时。
- **首轮回归**。首版 showServiceError={!mysql} 隐藏所有状态错误。crates/core/src/service.rs 的 OwnedService.observe 在非预期退出后返回带错误的成功结果，经 mysql-family/src/service.rs 的 status 到达 refreshStatus 成功分支，不触发操作失败回调。此路径需保留提示能力，同时避免启动失败重复显示。
- **复审通过**。已撤销整个状态错误栏的隐藏逻辑。Installations.ts 仅在状态错误与最近已报告文案相同时抑制页脚重复展示。不同文案的后续异常退出仍可显示，控制器原状态保留。复核 /tmp/mtoastlog4 的 55853 会话与 /tmp/mysql-toast4 两图，8.0.46 两处失败路径和坐标断言再次通过。此前 55810 的 5.7.44 transition 回归通过，管理页启动失败图可见相同位置的消息。后续进程异步退出路径按源码复核，未在此轮主动终止进程。最后复核 control 开始时已清空 reported，避免后续经此入口启动时沿用上一轮的文案去重记录。此项为 55853 之后的源码核对。

本次 MySQL 启动失败提示位置、层级、手动关闭及自动消失均通过，未发现本次目标范围内的阻断项。

## 公共提示动画增量

/root/post。复核 4d7cf37f 至 c69c75e1、前审和[动效证据](../evidence/macos/module.nginx/toast-motion.md)。原版 c39c72df 的 Mysql/Manage/manage.ts 调用 MessageError，Element Plus 在顶部居中时按自身高度向上偏移，透明度 300 ms，位移 400 ms。正式入口的主窗和管理抽屉仍由最内层 MessageLayer 呈现。退出只保留视图，关闭时不重复写历史，按钮、悬停与进程控制逻辑不变。

- E8。my 的 MySQL 8.0.46 回环端口冲突实测通过。检查 failed-start 和 service-error 两张图及 verify-mysql.py，两个入口分别只出现一条错误，居中且顶距 16 点。手动关闭后管理抽屉仍在，主窗消息到时消失。两次均无右下角重复通知。
- E7。抽屉恢复启动按钮，过渡控件消失，两次失败都未留下服务 PID。没有更改 MySQL 的服务代码。
- 动画时间过程以共享 ToastMotion 的 mm2 探针为据。每 32 ms 读取原生值，在同一错误和成功通道分别验证进场和退场的中间值、时长、目标与完成状态。MySQL 实窗验证承载位置、关闭及失败恢复。pg2 另验处理中消息与错误并存。堆叠移动和减少动态效果仅代码复核。未重打发行包。

PARITY module.mysql mysql.entry /root/post APPROVED 0fef3b6829cb5f9f8e70ab933c67589ddf64756569989a2ed3df6290672fbdce

## MacPorts 成功查询的提醒增量

/root/post。对照 7dd3aa51 至 8fd61559、独立前审及[共享表格实测](../evidence/macos/module.nginx/port-notice.md)。固定原版 c39c72df 的 Mysql.portinfo 调用 portSearch 解析标准输出，port/index.vue 直接展示目录。按用户决定，本节取代旧 P3 中过期提醒可见的结论。

- P3。portmy 经正式版本页从 Homebrew 切至 MacPorts，截图中表头下直接显示六个包行。未见索引超过两周或 port selfupdate 提醒。
- P1。mysql57 5.7.44 保留已安装标记和卸载入口，核对对应 mysqld_safe 存在。Brew 仍按序显示 mysql、mysql@9.7、mysql@8.4、mysql@8.0 和更新入口。
- 复核 ManagerTable 仅对 MacPorts 成功结果筛除完整匹配行，空表文案按剩余警告判定。Nginx 共用表格的 portred 复现原警告，portgreen 仍展示其他诊断、正常空表和非零退出错误，刷新可恢复。未执行 selfupdate，未变更查询或安装逻辑，未重打发行包。

PARITY module.mysql mysql.packages /root/post APPROVED 711031959642d4d95d7e57be7d02b83e1974b9fe2b200e127a781ffd1f8277b2

## mysql.entry · 全局提示复核

/root/post 核对 d5284d11 至 99191fd4，沿用 E7、E8 起点。Manage 的 MessageLayer modal 仍独占当前窗口提示。Main 和 Node.js 包抽屉已移除单独渲染，普通事件按身份替换，任务保留独立关闭及计时。macOS arm64 的 smy 通过，MySQL 8.0.46 实窗 failed-start.png 顶部仅一条错误，保留端口占用原因，抽屉仍在。snotify 两例通过，含并发与旧事件关闭保护。见[共用证据](../evidence/macos/module.nginx/global-toast.md)。未改服务控制或数据访问。

## mysql.entry · 提示图标复核

/root/post 核对 7f899f66 至 a18827a0。原版 c39c72df 的 Element.ts 启用关闭按钮，style/index.scss 对状态图标和关闭按钮设置 align-self: center。公共 MessageLayer 改用方形 SVG，保留抽屉宿主、关闭回调、计时和动画。核对[实窗截图](../evidence/macos/module.nginx/toast-icons.md)与 iview 原件一致，双行错误、成功、处理中均居中。itest 两例通过，普通提示和独立任务图标、关闭按钮均为 16 pt，纵向中心差小于 1 pt。ilog 验证正式日志清空失败与重试。MySQL 入口未变，本轮未重跑服务。

## FrankenPHP 共享实现增量复核

7315700b 至 a826c4f0 的[独立影响审查](frankenphp-service-post.md)由 `/root/post` 完成。仅更新该表列明的既有行为摘要，保留原审查角色和证据。没有对这些目标重新迁移或扩大验收范围。

## Tomcat 共享文件 L1 影响复核 · 2026-12-24

本次复核由 /root/post（tomcat-independent-post）独立完成。PARITY 行中的原 reviewer 标识保留历史归属，本次增量结论由本段复核人负责。按[复核范围](tomcat-post.md)仅更新下列既有行为的摘要，未扩大原验收。

- mysql.entry。c69c75e1。Composition.ts 仅向站点模块注入 Tomcat 页面工厂。MySQL 工厂、服务和抽屉错误提示、按钮状态与 PID 回收路径未改。沿用一次顶部提示的原有结论。
