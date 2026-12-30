# 首次启动与旧数据目录前审

2026-12-30。业务基线为 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，本轮 Rust 起点为 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 加改动前工作区。首轮截图定位、目录复用和全局存储分阶段保存输入摘要，见[文件摘要](../evidence/macos/desktop-storage/changes.tsv)。复核时使用旧源码和合成数据。讨论稿不参与决策、代码生成或验收。

## 原版调查与交叉核对

`review_shared`、`runtime_scan_review` 和 `node_review` 在获知主清单之前分别独立调查旧版调用链，随后比对清单、既有保护和反例。三方确认以下范围可实施。首次转换源自用户明确要求，保留已经验证的旧用户数据语义，取消另选备份文件的前置操作。原有手动导入入口保持可用。按用户要求排除 PHP 与 PHP-FPM 模块行为变更。

| 行为 | 主审与独立复核依据 | 分歧与处置 |
| --- | --- | --- |
| desktop.G01 | review_shared 核对 `src/main/index.ts`、`utils/RunPath.ts`、ServerPath、ConfigManager、ModuleOnboarding、Windows 提权根 | 浏览器和用户配置共用 userData，安装与服务沿用独立 RunPath。两处的旧名和新名分别选择。链接、损坏配置及明确隔离的 profile 不能触发跨根替换。Windows 普通安装保留受保护的本机根，便携版本独立。 |
| desktop.G02 | review_shared 核对生产窗口、`src/render/util/Storage.ts` 和 localForage 默认库。node_review 补查锁、序列和外置值 | 只读 file: 正式来源，不读取开发、外站或无关对象仓库。区分封装和直接值、过期、已删除、覆盖、压缩、外部 Blob 和 localStorage 备用驱动。应用不随附 Electron。 |
| desktop.G03 | runtime_scan_review 核对 `LanguageProjects/Project.ts`、`InstalledVersionNote.ts`、ServiceManager、工具、插件和启动组。review_shared 补核 Windows 目录显示，node_review 核对真实服务消费者 | 所有显式读写键逐项对应。项目标识与未知字段、版本备注完整身份、命令显示记录、数据库密码及目录关联独立。保留未移植数据，不能由路径、缓存或项目记录伪造可执行授权。目录选择、项目 shell、命令、模型密钥、插件和证书继续受各自保护。 |
| desktop.G04 | review_shared 和 runtime_scan_review 复核首跑提交、断点、已有空表和独立子目标 | AppContext 在注册元数据后、初始化页面与服务前同步完成转换。每个源分别标记，每项成功记录后才开始下一项。占用和损坏时可重试，不能把缺失源、旧锁和真实空列表混用。已存在的 Native 文件、空列表和后续清空操作优先。 |
| desktop.G05 | node_review 核对 HostFile、HostStartupSync、HostsSettingsController、Host/index.ts、Nginx/Host.ts、Vhost.vue 和原版 #700 | 兼容明文和旧编码。站点、系统 Hosts 开关、Nginx 有效配置共用正确目录。不同登记、同名、混杂 server、独立 rewrite、远端变动或无权限不能被误覆盖。真实系统 hosts、服务和用户站点禁止用作测试夹具。 |

## 所有权、终态和回收

首跑由创建 AppContext 的线程持有受管目录租约。读取端以每个库为单位持有共享锁并核对文件快照，离开作用域时释放。转换在当前线程同步收尾，不留常驻进程。可恢复错误保留来源和已提交项，退出后下次启动重试。消息与状态文件中不包含源值或令牌。临时目录和验证进程由测试启动者回收。Windows 与 Linux 单独记编译证据，实机验证仍待执行。

## G03 服务目录补查

在修正这些目录的消费者前，runtime_scan_review 另从旧版启动代码核实了目录旁的配置、授权和兼容边界。对照 Minio、RustFS、MeiliSearch、Consul 的 aside.vue 和 fork/module，目录映射仅决定工作或数据目录，固定配置仍跟随 RunPath。PostgreSQL 和 Tomcat 的配置随所选目录。MySQL、MariaDB 的 my-X.Y.cnf 能指向另一 datadir，即使原默认目录为空也不能据此安全地另建数据库。相应历史包括 2174f3c6、1ef3d3ee、d6feaa21、1e1782a4、361e0a02、0c5d79cb、67fff03c 和 b3954113。继续执行 Native 对主机绑定、配置解析、用户目录、健康账号和授权的检查。发现不兼容配置或未认证的旧数据库时保留原件。

Windows 的 Tool.win/init.ts、GitBashIntegration.ts 与 6bc96ed0 说明旧脚本会使用 bin/.flyenv.dir。便携版单独维护其受管登记，旧的空列表、非空列表及伴随文件都不能授予执行权限。版本选择需覆盖旧 bin 失效及只含目录和版本的记录，Windows 路径表示变化不能放松文件身份检查。

## G01 和 G03 的 Tomcat 补查

通用导入复查时发现专项决定与默认的版本匹配存在冲突。修正前由 runtime_scan_review 独立核对固定版 `Tomcat/index.ts:230–235,319,354`、`StartupGroupRuntime.ts:94,138–139`、`Tomcat/setup.ts:17,29`、[用户的首选项和备注决定](../approvals/module.tomcat-discovery.json)与[外部目录决定](../approvals/module.tomcat-base-mapping.json)。旧 Unix `startup.sh` 记录不授予 `catalina.sh` 首选项或备注。即使版本、目录完全相同且仅有一行，也不能从候选行推回。保留现有原生选择、旧扫描目录、正常首行、精确 `catalina.sh` 和 Windows `startup.bat`。新选择写回原样。启动组按安装目录关联，单独处理。外部目录只能作为提示。用同一安装两个脚本、同键冲突、重新选择并重开、旧版预览导入作反例。

## G04 占用提示补查

review_shared 在调整消息前核对了原版 Launcher.ts、LanguageProjects/Project.ts、StartupGroupStore.ts 和新版桥接。旧版单实例和浏览器驱动不含原生读库的独立错误界面。保持现有页面内联位置和错误码，只翻译两条明确的占用、读取提示。其他校验、写入、Helper 与外部进程诊断保持原文。启动组可与偏好并行加载，验收时要把它作为首屏，另核对项目页、释放锁后重启和再次打开。
