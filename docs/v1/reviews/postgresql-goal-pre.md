# PostgreSQL 单模块独立前审

审查者 /root/pre，macOS arm64，高风险。固定相邻 FlyEnv 提交 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。先用 git ls-tree、git grep、git show 与 git log 按原版抽取下列七组行为，再与主实施者交换。此处记录源码与计划核实。没有运行应用、拍摄截图或执行安装，不能作为实现通过证据。

## 独立抽取

以下 Vue 路径相对 src/render/components，后端相对 src/fork/module/Postgresql。

1. PG-ENTRY。PostgreSql/Module.ts、aside.vue 注册 dataBaseServer 第 9 顺位、/postgresql、托盘和组操作。主窗检查选中、运行图标、禁用提示、开关阻止导航。Index.vue 的 mt-3 单选组按服务、版本管理、配置、日志顺序切换。AppModuleSetup('nginx') 混用模块键，不能让 Nginx 状态决定 PostgreSQL 结果。ServiceManager/index.vue 工具栏自定义扫描目录、tool-left、刷新。版本 140、路径自适应、备注 140、环境 100、别名 120、服务 110、操作 100，右侧固定列。验收正式窗口 800/1200、中英文深浅、长路径、无版本、失败行、备注编辑和横向滚动。行菜单 EXT/index.vue 依次 PATH、别名、macOS 扩展，Windows 删除不移入。
2. PG-DISCOVERY。index.ts allInstalledVersions 查自定义路径及 /opt/local/lib/postgresql*/bin/pg_ctl，合并去重，TaskQueue 执行 --version，保留失败、禁用、排序。brewinfo 查 postgresql@版本，portinfo 查 ^postgresql\\d*$ 并过滤描述和检查 pg_ctl。Manager 有 EDB 下载链接。观察双版本共存、同版不同路径、安装/卸载后选中项和刷新代次。fetchAllOnlineVersion 中 pg_ctl.exe 不足以证明 macOS 可安装该包。
3. PG-DIR。PostgreSql/setup.ts 单次加载 flyenv-postgresql-storage-dir，按 bin 保存，默认 PostgreSqlDir/postgresql<major>。aside 为启动和停止均提供路径。Index 显示当前项，点击打开，任何实例运行时禁止修改，取消不改值。Logs.vue 跟所选 bin 的 pg.log，LogVM 和 ToolVM 分居卡片与页脚。Config.vue 默认路径的 postgresql.conf 和 .default、不显示命令。index.ts getConfigFiles/getLogFiles 亦硬取默认目录，额外列 pgAdmin 三日志。切换目录后应避免错写其他实例，测试取消、权限、重启、首次载入竞争、保存与恢复、日志刷新和清空。
4. PG-LIFECYCLE。index.ts _startServer 仅空或缺失目录执行同级 initdb -D 路径 -U root --locale=本机 --encoding=UTF8，LC_ALL/LANG 一致，检查 conf 再复制 .default。非空缺配置拒绝，已有配置不覆盖。前台 postgres -D，双流到 pg.log。macOS 本次 stderr/exit 优先，旧 FATAL 不得覆盖。_stopServer 先停归属明确的 pgAdmin，复用请求进程表，匹配带引号的 postgres 与精确 -D 路径，核 postmaster.pid。冷停跳过 pg_ctl，活实例无授权拒绝，原生 stop 失败保留登记。原生停止后最多等待 10 秒 PID 文件消失，再最多 15 次按目录查进程，macOS 追加 500ms 共享内存清理等待。确认退出后仅清本次旧记录，不能误清并发替换 PID，不能强杀回退。覆盖冷启、端口冲突、重复操作、重启、退出及组操作。
5. PG-ADMIN。Index 只在有运行版本时显示绿色 20px 链接，打开中旋转并禁用。PgAdminPanel.ts 取实际运行项和已载入目录，PgAdminPython.ts 强刷 Python，3.9–3.13 优先环境内再最高。检测缺失和错误版本。index.ts 与 pgAdmin.ts 复核解释器和私有 venv，0700 私有目录、首装常驻通知、包修复、桌面模式服务器身份对账和 PostgreSQL 端口、单飞、HTTP 健康与进程树端口归属、冲突重试、PID 落盘确认。成功才开浏览器，失败和切页回来释放忙态、通知及订阅。随停失败能重试，元数据缺失不得误停外部服务。
6. PG-VECTOR。ServiceManager/Pgsql/extension.vue 动态打开 PostgreSql/Extension/index.vue。setup.ts 按 bin 查 share/postgresql/extension/vector.control、share/postgresql@主版/extension/vector.control、根 vector.dylib 或 vector.so。最新 GitHub tag 缓存 24h，fetchLastedTag 网络失败回退 v0.7.4。代理、目标 bin PATH、clone 指定 tag、make 和 install 经 XTerm，安装期间单任务，重开挂载、取消停止、完成复查并确认回收。fork.installPgvector 的执行被注释，不能据此判定不可达。
7. PG-HISTORY。0a8809c7 locale、a64eb084/b7cd3eca 冷停 #896 与请求快照、2f421cd0 引号、ba5cc24e 联停、e75432e2 本次错误。scripts/postgresql-startup-diagnosis-test.ts 含 Windows 日志归因边界，不移植 Windows 启动机制。scripts/renderer-operation-boundaries-test.ts 核 Python 和面板，test/mcp-tool-metadata.test.ts 核元数据。50c0ef1f 增加的 scripts/postgresql-pgadmin4-test.ts 在 885e2c2b 删除，已回看删除前断言，含拒绝 Python 3.14、数据库注册端口上限 65534、面板默认 5050 和 21 个扫描候选。

## 与主清单核对

主实施者确认七组范围一致。允许进入实施，下列为验收条件，后审仍须按实际 diff 和实测核销。

- 双版本、服务竞争、包管理和 pgAdmin 实机证据按依赖逐项检查有效期。受路径、启动或运行身份变化影响的证据须重测。补正式窗口 pgAdmin、PATH、别名和 MCP，不能用元数据代替真实文件读取。
- 明确选择的外部目录按当前用户私有、绑定身份、拒绝链接及版本不兼容处理，禁止擅改已有数据权限。修正 Config/MCP 与自选目录分裂，验证实际端口、目标文件和另一实例保持不变。
- pgvector 用私有构建目录、无 sudo、目标 pg_config 和退出码复核，避免共享 /tmp 清理和错装。主计划提到固定 v0.7.4，已反馈仅作回退，正常获取与缓存需另验。固定版本不能计完整等价。系统目标不可写须显式失败，保留已完成的独立结果。

主清单对照索引。PG-ENTRY、PG-DISCOVERY、PG-DIR、PG-HISTORY 及服务归 postgresql.service-profiles，面板归 postgresql.pgadmin-companion，扩展归 postgresql.pgvector。

## 用户截图复查

/root/pgui 在 c39c72df 独立提取 PostgreSql/Index.vue、Logs.vue、ServiceManager/index.vue、Log/tool.vue。0ca725e7 的跨页 opening 锁与 548e4c52、96a8f0bf 的清空失败反馈继续保留。按 DATA_DIR getter 跟随选择，运行身份只负责管理、锁定和连接。移除多行工具栏、正常状态页脚和第二层日志页签，保留独立诊断及受信目录确认。

## 版本行与错误

/root/pgrows 从 c39c72df 的 ServiceManager/setup.ts、VersionManager/brew 与 port 的 setup.ts 和 index.vue 独立抽取。MessageError、分段版本降序、过期更新、多副本清理、安装卸载和 MacPorts 安装勾选复用已有策略。参考 a9c8714d、cbdebb26 和 c9388cd5。按用户同尺寸图核准表头与行距。

### 服务行菜单

独立复核 pgrows 对照 c39c72df 的 PostgreSql/Index.vue、ServiceManager/index.vue 和 ServiceManager/EXT/index.vue。模块只提供左侧工具栏，行内先 PATH 后别名，扩展仅 macOS 显示。参考 6ac09a28、d8c8d79a、ade8411f。

### 移除额外操作

pgrows 复核 c39c72df PostgreSql/Index.vue 第 10–48、110–146 行。保留 0ca725e7 和 559fdd56 的打开中状态、目录选择与路径点击。标签没有点击事件，地球没有右键诊断。

### pgAdmin 首装 Toast

pgrows 独立核对 c39c72df 的 PgAdminPanel.ts 68–100 行、ceba59a8 与 559fdd56。正式的首次安装提示使用 info、duration 0、showClose，结束时关闭。打开任务由 WebPanel 持有，手动关闭只移除本条消息。保留其他模块默认通知策略。

## 公共 LogView 变更的增量依赖复核

门禁在 Nginx 清空日志提示变更中识别出 postgresql.service-profiles 直接依赖。独立前审 pre-postgresql-log-independent 仅复核 macOS arm64 既有调用者，沿用本次 d10b40da 起点和四份用户改动，不重开 PostgreSQL 迁移。

- 原版 c39c72df 的 src/render/components/PostgreSql/Logs.vue 无当前版本时返回空路径。已选版本按 bin 取自定义目录，否则用 PostgreSqlDir/postgresql主版本，均读 pg.log。Log/setup.ts 写空成功后清空显示并发 MessageSuccess(base.success)，macOS 写失败传具体错误。Rust 起点使用专用 logCleared 文案，属于存量差异，本次保持。
- S03 正向核对当前资料目录的 pg.log。crates/modules/postgresql/src/document.rs 绑定所选目录和日志身份。确认清空成功后公共组件只发一次原有 logCleared，取消、失败和卸载不报成功。S01 反向从 src/modules/PostgreSQL/Module.tsx 的日志页查无选择 missingFile 禁用、已选 document.log() 经 src/components/ModulePage/VersionDocuments.tsx 使用 LogView，两处均不传 onCleared，不应触发 Nginx 提示或重复清空。
- docs/v1/evidence/macos/postgresql-goal/README.md 的日志复验覆盖缺文件、取消和确认后的文件长度。旧证据不能单独证明提示文案，增量需另核未传回调的默认分支。本段仅为计划。

PARITY {"target":"module.postgresql","behavior":"postgresql.service-profiles","platform":"macos","reviewer":"pre-postgresql-log-independent","categories":["UI","FILESYSTEM"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/PostgreSql/Logs.vue","expected":"当前版本目录的 pg.log 清空成功后反馈一次，取消或失败无成功提示","scope":"公共 LogView 增量依赖复核，仅验 PostgreSQL 未传 onCleared 时沿用 logCleared 默认提示","forward":"S03","reverse":"S01","start":"d10b40da02b77cf6f0b300ce55638fc28f9cd727","dirty":{".agents/skills/flyenv-migration/SKILL.md":"68c475b75736379e714f9d5adbc5e3974583dca899ec28f3a61a000016c89b44","AGENTS.md":"1f695f931ff4e6892a3ada3735d53a4a44e310822ef2c04e6c617714ef4bb65f","FlyEnv-Rust-单模块迁移-Goal任务书.md":"7f608dbc082bae5b7bf7e9e287700578f32198202d29d42d05c868c7aaaecaf2","FlyEnv-Rust-Bidirectional-Parity-Goal.md":"b8ed6bd8cdcd33c39fb446d01e5e707a06adf84a83fbfd965d1256a0a83ac315"}}
