# macOS 旧版应用偏好副本前审

独立 reviewer `legacy_prefs_source` 对照 FlyEnv c39c72d 的 Electron 设置和运行消费者。范围是选定的 `user.json` 副本中的应用偏好及首次引导。许可证、插件数据、服务选择和数据目录有各自的所有者。

| 项目 | 固定原版语义与新版接入 |
| --- | --- |
| 语言 | `src/main/Application.ts` 从 `setup.lang` 初始化，`LanguageCoordinator` 持久化后发布。按 `src/lang/catalog.ts` 识别英文和简体中文。繁体及其他语言保留现有目标语言并说明差异。 |
| UI 和编辑器 | `src/render/components/Setup/UIConfig/index.vue` 及 `Theme`、`AppFont`、`CodeFont`、`TrayStyle`、`EditorConfig` 分别保存 `theme`、`appFont`、`codeFont`、`trayMenuBarStyle` 和三项编辑器设置。按字段验证，保留显式空字体和合法零值。编辑器需接受既有 `hc-dark` 别名。原生强调色沿用目标值。 |
| 显隐与引导 | `setup.common.showItem` 仅以原版精确 typeFlag 消费，显式布尔 false 隐藏。固定版本不再读取默认对象遗留的大写键，`7dacac5c` 记录旧版改用规范键。只预览已注册、适用的 macOS 项，保留本地已有键和设置入口。根字段 `moduleOnboardingVersion` 缺失时，有效旧档案等同已完成，显式 0 保留未完成含义，已有完成状态不可退回。 |
| 运行中的消费者 | `Application.ts` 的全量保存会触发代理、菜单和运行配置更新。原生 PHP-FPM 与启动组的交互式显隐也会停服务。导入走设置所有者的持久化路径，避免把选中旧文件变成系统登录项变更、自动启动、联网更新或外部程序执行。 `autoLaunch`、`autoStartService`、`autoCheck`、`autoHide`、`showTool` 和 `showAIRobot` 尚待各自消费者迁移。 |

历史 `057a18bb` 保护引导完成与选择免受迟到的设置快照覆盖。`746b42ec` 和 `d69b76b4` 约束语言提交与主进程初始值。`885e2c2b` 移除了相关脚本，最后版本为 `043533fa`。在临时目录用固定源码、相邻原版仓库已锁定依赖和 Node 24 执行 `scripts/language-coordinator-test.ts`，退出码 0。历史引导脚本的口令断言在 macOS 失败，实际原版 `ConfigManager` 会主动清空 macOS 口令。仅把该断言预期改为空字符串后，在固定源码重跑 `scripts/module-onboarding-test.ts`，退出码 0。原版工作树无修改。

实现前需将上述边界落实到隔离副本夹具。验收操作包括选文件、取消、冲突、重复运行、两份设置部分失败时回滚、重开可见性、语言、主题、编辑器与托盘，以及导入期间旧源哈希和活服务 PID 保持。事务由应用设置所有者管理，在现有写入锁下验证目标身份。普通设置和引导的独立保存继续保留已确认的新状态。
