# mysql 独立前审 · macOS arm64

独立 reviewer /root/review 在收到主清单之前读取相邻仓库 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c（clean），对照 Rust a7fd953a。高风险，以下为源码和既有证据核查，未执行 OS 或截图验收。用户明确排除具名群组，Group、徽标、组配置日志及组启动均不迁移，独立 cluster 插件不属于此入口。

## 独立发现

- src/render/components/Mysql/{Module.ts,aside.vue,Index.vue}。数据库服务 mysql 顺序 6，30px 图标，侧栏点击导航、开关阻止导航、状态/禁用原因、托盘与全局普通启停。进入 checkVersion、扫描后初始化保存项。主窗侧栏至内容区核对 mt-3 单选服务、版本管理、配置、日志、慢日志。服务左侧 phpMyAdmin 29px、600ms 提示和行操作 SetUp 管理。原版 ServiceManager，VersionManager，Conf，Log 共用入口需在同状态、800 和正常宽度下检查中英文浅深色、滚动、焦点及取消。
- VersionManager/index.vue 在 macOS 默认 hasStatic=false。修正初查的在线包判断，Mysql/index.ts 的 winx64 ZIP 不适用。保留官网、brew mysql 及 mysql@数字版本、port mysql 数字版本及配套 -server 同增删（VersionManager/port/setup.ts），刷新、失败和任务反馈。包管理器真实变更需授权。
- Config.vue 绑定当前 X.Y，原文/常用切换，端口、socket、key_buffer_size、query_cache_size、tmp_table_size、innodb_buffer_pool_size、innodb_log_buffer_size、sort_buffer_size、read_buffer_size、read_rnd_buffer_size、thread_cache_size、table_open_cache、max_connections，启用与编辑按 500ms 回写。校验版本支持和切换时未提交项。Logs.vue 绑定 error/slow。沿用受管私有 socket、目录及真实实例检查，保留边界并说明禁用项。
- Manage/index.vue 无头 85% 抽屉、关闭销毁，绑定点击行。停服提示、运行时加载与重启后刷新，有忙锁。行启停重启、建库、root、phpMyAdmin、备份拆分按钮。Manage/manage.ts 的 flyenv-mysql-manage-key 按 bin 保存口令、备注/库用户、目录，运行结果临时。成功取全用户后清理已删除用户和库记录，失败不可清空保存值。database.vue 多选，按保存且仍有权限的用户、直接全库权限、全局权限、root 顺序，排除系统库，复制库/用户名、遮罩显隐和显式复制口令、修改备注。适配时避免全局表串实例、跨代迟到覆盖和原版 console 泄密。
- addDatabase.vue 先校验库/用户 ASCII 字母开头及字母数字下划线 3–64/32，库名同步用户，密码生成 16、最少 3、字符约束。utf8mb4 默认，另有 utf8/gbk/big5，修改清空校对，8+ 0900，默认与显式选项。停服先启动；已有库/账号测试权限范围和部分失败，避免通配下划线授权。setPassword.vue 保存仅更新本地，重置须确认并停服维护、验证后恢复，root 及普通用户都要覆盖，失败不可误报。禁止 argv、日志或普通快照泄密，维护隔离网络，退出回收。
- setBackupDir.vue 支持输入、目录选择、取消。无选择/重复备份不执行，无目录临时选目录。src/fork/module/Mysql/{index,DatabaseDump}.ts 按实例配置/端口、同目录 mysqldump、utf8mb4、single-transaction、no-tablespaces、>8.0.0 关闭列统计、逐库临时文件成功才发布，失败独立汇总，结束打开目录。验证取消、同名不覆盖、目录拒绝、Unicode 及 GTID 新实例导入。
- ServiceManager/setup.ts 查 isAppPHPMyAdmin，Manage/index.vue 查 phpmyadmin.test。按 SSL、运行中的 nginx/apache/caddy 端口打开；缺站由 ServiceManager/phpMyAdmin.vue 选择最高 PHP 版本，Host/Task.ts 的 TaskAddPhpMyAdminSite 复用缓存/站点、下载解压、CA 条件、建站、刷新并打开；覆盖取消、进度、失败。未经授权不可改系统 hosts/证书。AI/Fn/Mysql.ts 依赖普通扫描启动，既有服务和 MCP 消费者需维持身份边界，无需另迁 AI。

## 历史与对表

读取 694e7ef8 dump diff、AccountSession.ts 和 043533fa:scripts/mysql-init-password-port-test.ts（885e2c2b 删除），按 b3954113、8b24415a 保留实例端口/socket、重试与脱敏。7f510231、ac1285c3、7e39c2da、fa020056 对应反斜杠和 NO_BACKSLASH_ESCAPES、权限字面量校对、版本校对选项、无 shell dump。见 [既有原版实测](mysql-family-management-pre.md)。

与主清单核对后同意开工。普通服务认证、原文和日志按 [旧窗口证据](../evidence/macos/mysql-family-window.md) 中未受影响部分复用。入口与常用配置补差，管理、软件源、phpMyAdmin 新增。已回传口令两动作、管理实例归属、Port 配套包、两处站点查询差异。后审按实际变更核对，尤其不得将未授权系统动作、旧普通服务、原版实跑或模拟结果记成新管理路径验证。

## 前审 ID 回填

Reviewer /root/review 独立调查后与主清单对照，以下均同意进入实现。此处仅补 ID，不追认实施阶段结果。

| ID | 前审结论 |
| --- | --- |
| mysql.entry | DELTA。保留服务、托盘与公共开关，去除具名组及标记，核对五页与行管理。 |
| mysql.common | DELTA。常用项与原文联动，沿用受管私有 socket 和版本校验。 |
| mysql.packages | NEW。官网、Brew 和 Port 配套包，winx64 ZIP 不适用。 |
| mysql.accounts | NEW。按运行实例建库授权，校对、备注、取密与仅保存密码分开验证。 |
| mysql.reset | NEW。确认后独占维护、认证、恢复，覆盖错误旧凭据与过期请求。 |
| mysql.backup | NEW。按实例及同安装 dump、多选、部分失败、目录与回灌。 |
| mysql.phpmyadmin | NEW。服务与管理两个入口，复用 Host，验证已有站点和安装链，保持系统权限边界。 |
