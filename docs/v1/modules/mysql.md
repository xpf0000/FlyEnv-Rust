# COMPLETE — MySQL macOS V1

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。新版起点 a7fd953acdcb3434f24cb77c2cd62fd94e93a59e，原验收 7135723f，版本页 6330d175，服务页生产冻结 9dd2f0ca，测试 a1ff2931。macOS 15.0.1 arm64，开发宿主，普通 MySQL 5.7.44、8.0.46、8.4.13 和 9.6.0。用户明确去除 MySQL 具名群组，保留应用级批量控制。独立 cluster 插件和 MariaDB 未纳入。Windows 在线包路径含 winx64，macOS 原版只有 Homebrew 和 MacPorts。

[行为清单](../migration/mysql.json) · [前审](../reviews/mysql-pre.md) · [后审](../reviews/mysql-post.md) · [窗口、目录和建站](../evidence/macos/mysql/README.md) · [账号、维护和逻辑备份](../evidence/macos/mysql-management.md)

| 队列 | 行为与责任 | 通过断言 |
| --- | --- | --- |
| CLOSED | mysql-family.service-profiles 的 MySQL 部分，沿用 [普通服务](mysql-family.md) 的扫描、私有目录、服务、原文和日志 | S1 |
| DELTA | mysql.entry 正式侧栏、五个标签和管理抽屉。mysql.common 由 VersionDocuments 按系列持有草稿，保存时校验引擎并按运行实例重启 | E1–8、C1–3 |
| NEW | mysql.packages 复用 CatalogOperations 和 BrewUpdates，Homebrew 安装直接进入内嵌终端，卸载保留确认，退出码和刷新分别处理，取消结束 PTY，系统卸载不删除受管数据 | P1–5 |
| NEW | mysql.accounts、mysql.reset 以 bin、generation、探活身份和独占操作锁校验。凭据和备注按实际数据系列保存，更新本地记录与维护重置分开，维护退出后恢复服务 | A1、DB-ACCOUNT.1–4、R1、DB-RESET.1–2 |
| NEW | mysql.backup 由 Rust 监管同安装 dump，按库发布不覆盖已有文件，保留成功项与脱敏错误。原版仅有导出，导回用于检验备份 | B1、DB-BACKUP.1–3 |
| NEW | mysql.phpmyadmin 下载由 Transfer 负责，取消后清理 staging，完成后站点保存失败可复用软件重试。已有站点与受管站点分开，后者只绑定已认证的运行端点 | H1–4 |

本轮 7 项 VERIFIED，32 条 PASSED，另沿用 1 项已关闭公共行为的 S1。无开放项。提交依次为 65e59826、11b26e8d、b7338706、c6f1f2ca、7135723f。用户反馈后依次补交 f1c00bf8、03f8036e、6330d175、499ae4eb。首次窗口备份前断线原因未确定，按所属 PID 清理后分步冻结验证通过。

初始化和密码维护保留私有 socket，普通服务采用可配置 socket、回环 TCP、受限配置与单一前台进程。phpMyAdmin 新站采用非特权端口，系统 hosts 和证书沿用站点模块的显式操作。未实改系统包、系统 hosts、证书或已有站点，未验外部浏览器登录、强杀导出中宿主、其他平台与发行包。无下一模块或自动续跑任务。

## 用户反馈复验

104f51c0 的 P3 只等到某个 mysql@ 行出现，不能证明排序、装卸窗口和并发。本轮撤销该项旧结论。与独立前审一致，按原版 brew/setup.ts 的可用版本键稳定降序，MySQL 通过模块策略启用版本页 PackageTerminal。新装点击具体公式即提交，卸载保留删除确认，升级继续使用预览。BrewUpdates 持有单个任务，离页仅卸载视图，退出后刷新目录与已安装列表，终态确认或成功取消后回收。Rust 仍核验程序、公式与状态，仅对该 provider 验明独立的兄弟公式放行，未知路径、同公式、其他依赖和包写入继续互斥。已存在的服务切换行为实窗复核。

## 服务页三版本增量

6d99e983 对两个版本的测试未覆盖安装 mysql@8.4 后 Homebrew 共享依赖链接变化。原版与独立前审均以同目录 mysqld 的版本输出为准。实机冷启动 64541 可识别 8.4.13，9.6.0 因 protobuf 的 opt 链接切换无法执行，与用户窗口标红行不同。已按 MySQL 自身 Homebrew 收据限定子进程备用库目录，扫描仍须成功执行服务器，不能根据目录猜版本。已有服务和命令所有者继续负责退出与回收，不改系统链接。按原版恢复服务页高度、图标和运行态，保留异常丢行的停服入口及配置中的私有 socket。

### 2026-12-21 用户复验补充

按 mysql-pre 增量核对原版 Config.vue、Manage/index.vue 和启动参数。常规 MySQL 恢复 /tmp/mysql.sock 和可编辑的端口、socket，抽屉运行中使用成功色。服务操作锁持有启动、重启和维护，运行快照绑定端口与 socket，子进程退出后清空。拒绝覆盖占用路径，初始化及重置继续隔离，配置保存仅影响下次启动。MariaDB 不变。

配置生产冻结 7936bb75。C2 和 C3 通过，详见[实窗和命令](../evidence/macos/mysql/README.md)。按用户截图新建配置时端口和 socket 均不显式写入，分别回退 3306 和 /tmp/mysql.sock。旧文件仅在匹配完整旧模板时按新默认读取，手工改动保留。运行端点改变后从 FlyEnv 重开 phpMyAdmin。未触碰现有数据库。

### 管理抽屉的服务进度

按 Manage/index.vue 和增量前审，服务请求仍由 InstalledController 持有，抽屉按安装路径显示单个进度图标，成功失败均清除。关闭抽屉不取消服务。数据库操作继续使用自己的忙状态，列表查询不在正文插入加载行。

启停进度冻结 c2baa290。E7 在 5.7.44 和 8.0.46 的启动、停止、重启和失败恢复中通过。

### MySQL 启动失败消息

按原版 MessageError 与增量前审，管理和服务共用窗口级错误提示。MySQL 安装控制器选择公共提示策略，其他模块保留现有策略。每条提示管理独立超时，关闭或到时只移除自身，历史仍可查看。保留具体错误详情，不渲染进程输出中的 HTML。

当前生产冻结 e293abf9。E8 验证服务页与管理抽屉的顶层提示、去重、手动关闭与自动消失。
