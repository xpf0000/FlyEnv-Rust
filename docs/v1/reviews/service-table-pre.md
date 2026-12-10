# 已安装版本表及行操作前置审查

行为 `service.installed-table`。独立 reviewer `inventory` 从固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 调查。先从 Nginx 与 Redis 的 Service 标签，反查 ServiceManager/index.vue、base.vue、setup.ts、EXT、侧栏、原版 fork/main 及两个删除回归。六张用户图主要为其他标签，不能作为这张表的已验截图。

## 页面与资源归属

- `src/render/components/ServiceManager/index.vue` 的表头左侧是模块标题、添加扫描目录按钮及模块提供的 tool-left 区域，右侧刷新。表按版本、路径、备注、可选模块列、环境、别名、服务、操作排列。版本和备注宽 140，环境 100、别名 120、服务 110、操作 100，服务和操作固定在右侧。路径占余宽。错误行保留识别失败的目录与原因，点击仍可打开目录；前三行错误提示向下，其余向上。Windows 的 Apache、MySQL、MariaDB、PHP 有 VC Runtime 说明及专属版本表。原版 base.vue 是不带服务操作的另一个消费者，不能为语言工具造假启停。窄窗仍要能找到备注/环境/别名和操作，支持长路径、主题、焦点和中英文。
- 版本文字只 emit `onVersionClick`，Nginx/Redis 未消费该事件；路径点击是 `shell.openPath(dir)` 打开安装目录。现有原生显式选择须单独保留并验证，不可将“选择供本应用使用”、在 PATH 中可用、服务已运行混成同一状态。当前行标记在原版由路径与版本匹配，运行/正在操作另由实例状态持有。测试应使用两个相同版本不同路径实例，以及版本为空、探测失败的实例。路径来自发现记录，经模块重新解析后交宿主打开；前端不直传任意路径给特权入口。
- 已安装列表与侧栏共用模块/provider，同一受理操作在两处显示一致的忙碌和最终状态。单实例模块进行中阻止另一行抢占；多版本服务如 PHP-FPM 只锁相关行。未探测到合法版本禁止启动，运行时显示停和重启、未运行时显示启。重启若 stop 未明确成功不得再 start；当前已有 Supervisor、归属、私有控制及异常回收保留。原版 `ServiceManager/setup.ts` 的 MySQL groupStart/groupStop、PHP 专用菜单、Redis Commander、PostgreSQL 扩展等，由来源模块注入，不下沉共享 switch。

## 已安装表行为清单

| 用户动作 | 原版语义与原生验收 |
| --- | --- |
| 刷新与自定义目录 | 刷新使本模块 installedFetched 失效并调用 `fetchInstalled(true)`，进行中显示 loading 并阻止重复刷新。目录弹窗按 typeFlag 持有 dirs。系统目录选择支持隐藏/新建，取消或未选不改；加入、替换和移除目录后保存配置并失效，关闭有改动时重新扫描。移除扫描路径不应删除磁盘内容。目录扫描 A8.6 的来源与 L1/L2/批次复用策略不可被表格改变。 |
| 编辑备注 | 双击或编辑按钮进入单行输入，上限 200，回车或失焦保存、Esc 放弃，带完整备注 tooltip。身份由 `InstalledVersionNote.ts` 中 typeFlag、版本、规范化 bin、规范化 path 构成，持久键为 `flyenv-installed-version-notes`；trim 后空串移除。重复版本、切模块、重新发现、重启仍要按身份匹配。一轮完整可信扫描仅对该模块清理不再存在的备注；不完整/失败扫描不应清理未确认消失的用户备注。并发失焦和回车、失败保留编辑输入须验收。 |
| 环境行与菜单 | `EXT/store.ts` 区分 FlyEnv 设置、外部 PATH 命中、未加入和按 bin 进行中。打开菜单前按需刷新真实 PATH 数据，共用进行中的查询，超时 20s 解除等待，成功 60s 冷却；过时回调不得清掉新状态。PHP 用 CLI bin，不能用 FPM bin 冒充环境目标。点击列图标和菜单复用一次实际操作。Unix `src/fork/module/Tool/path.ts` 与 Windows `Tool.win/path.ts` 有不同持久系统效果；保存成功后刷新出错仍保留已保存动作、给 warning、不重放写入；写失败给 error。原生按明确用户动作与平台边界接入，日常验证用隔离 home/测试账户或 VM，不修改开发者真实 PATH。 |
| 别名 | EXT 表显示本行 bin 的别名逗号列表。编辑弹窗可列出、复制名称、定位路径、新增/改名/删除，删除有确认。Composer 额外可选择 PHP 版本，PHP 指向实际 CLI。来源为 `EXT/alias.vue`、`aliasEdit.vue`、`store.ts`、`src/fork/module/{Tool,Tool.win}/alias.ts`。原版 Unix 写启动包装文件并更新 shell profile，Windows 包装形式/环境不同；UI 仅在 fork 成功后更新配置。验证真正可调用的受管文件、含空格参数、重名/输入限制、取消及失败后元数据，不能只在 UI 写“已设置”。原版编辑仅检查本行同名及非空，原生需按真实共享别名命名空间约束目标，不覆盖无关文件。 |
| 更多操作 | 原版从右侧菜单触发，在左侧展开，按模块插入专属操作，公共动作依次是 PATH、别名，macOS PostgreSQL 有扩展，通用删除入口仅 Windows 可见。自带静态包的卸载和安装表行的强制删除来自不同入口。应按平台、来源与 provider 决定真实动作，缺能力不得把通用“删除”绑定到外部安装目录。保留原生已有可信包卸载并记录与原版入口差异。 |

## 删除、历史修复与失败断言

原版 `EXT/store.ts.delVersion` 按来源分三支。内置 isLocal7Z 经确认登记 excludeLocalVersion；自定义来源经确认移除对应扫描目录，清备注、保存后刷新；两者均不删目录文件。原版这两支的停止异步没有等待，路径来源判别依赖字符串包含，应以内生安装身份、规范组件边界和真实停止结果适配。其他来源进入 `staticVersionDel` 及 `delDialog.vue`，区分可用包管理器说明与真正受管目录的 Force Delete。普通版本清理和用户数据/站点/数据库目录必须区分。

`VersionDeleteOperation.ts`、`VersionDeleteController.ts`、`src/shared/VersionDelete.ts`、`src/main/core/ManagedVersionDirectory.ts` 确认目标在 FlyEnv 受管包目录。危险动作展示实际路径和后果，必须精确输入 `Force Delete`，大小写或前后空格错误、回车或取消不授权。停止前、删除前核实同一目标身份，停止必须是 true。按真实目录合并并发请求，关窗重开不重新提交。删除失败保留元数据可重试；删除已提交后，即使清备注或刷新列表失败也保留已发生结果，独立刷新继续执行，不能再删一次。检查过历史 `63e1377a`、`e2a58d0f`、`9f8dd196`，分别覆盖删除闭环、PATH 查询超时/协作及备注键。

从固定提交归档 `scripts/version-delete-test.ts` 与其模块到临时目录，使用已安装 tsx 在 macOS arm64 运行，**19/19** 通过。含临时包身份、目录边界、并发、失败与已提交后刷新失败。另读取 `scripts/version-delete-ui-test.ts` 中英两种语言的受管路径、警告、错误确认文本与重复操作用例，未运行其 Electron 场景。测试没有写开发者 PATH、shell 配置或删除真实安装。

## 待对照

主清单需逐项指定当前工作包接入的原生动作、下游依赖和平台状态。真实 PATH、别名脚本、Windows 强制删除、额外模块列、启停等动作应有单独验收归属；不能由于实现首段只改布局与已有功能便把其余动作标为已迁移。首次原生实测应验证实际扫描、同版本不同位置、路径打开、备注重启、选中/运行分别标记和错误行操作。独立前审待主清单核实后裁定。

## 主清单核对

独立 reviewer `inventory` 已对照 `docs/v1/modules/service-table.md`。首段覆盖已注册表列、真实发现与刷新、实际安装路径打开、选中、备注及失效状态。先以 Nginx、Redis 和无 service 的 provider 检查列差异，验证同版本不同路径不串行、失败行、空列表、处理中切页和重启持久化。已有原生选择作为明确增强保留；PATH 命中、已选和真实运行分别展示。无可用后端的行操作不可伪报成功，现有 provider 可用功能不得因对齐布局而移除。

完整备注兼容键与清理策略、Windows 删除三分支、按权限真实 PATH 与包装文件、专属 EXT/列、其他消费者与真实服务结果已明确分段；首段通过不得覆盖其执行状态。首次若尚未完成四元键兼容，只能报告现有备注的实际作用域。前置裁定 **APPROVED（已核对的安装表首段）**，后置验证须提供正常入口与实际磁盘、应用重启和行身份结果。
