# VersionManager 平台来源前置审查

行为编号 `version.platform-sources`。

Reviewer `inventory` 从固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 源码、Git 历史、可执行 selector 和查询测试独立提取入口与失败条件，再核对本仓当前实现。范围包括 Nginx、Redis 两个普通消费者，Java/Gradle 与 Maven 的反例。

## 原版行为证据

- `src/render/components/VersionManager/index.vue` 的 `hasStatic=false, showBrewLib=true, showPortLib=true, showSdkmanLib=false` 是普通 wrapper 的默认值。macOS、Linux、Windows 各有分支；Windows 始终走 Static 内容，普通 header 显示标题及可选 URL。Linux 没有 MacPorts，普通 header 也不显示默认链接。`items !== undefined` 优先走外部驱动的 Static 表、refresh/action 事件。`all.vue`、`setupAll.ts` 则默认 Local，Windows 另有 Library。Java/Gradle 明确允许 SDKMAN，Java 的 Maven 子入口用 all.vue。故不能由一个全局版本来源列表覆盖所有模块。
- `Nginx/Index.vue` 打开 Static；`Redis/Index.vue` 未声明 Static，传入 Windows 发布页地址。`VersionManager/setup.ts` 先读 `BrewStore.LibUse[typeFlag]`，否则优先 Static，再按 `envIndex` 与已探测的 BrewCellar、MacPorts 选择，均无时回退 Homebrew。`LibUse` 在 `src/render/store/brew.ts` 初始化为空。刷新针对活动来源；管理器安装、模块查询及 Homebrew 全局操作影响 loading。终端完成后确认会复查环境并刷新，进行中取消会停止并销毁终端。MacPorts 缺失给官网及安装文档；Homebrew 缺失有显式安装按钮，检测到 bin 但启动异常有路径与错误。
- `src/fork/module/{Nginx,Redis}/index.ts`、`src/fork/util/Version.ts` 给出真实查询。Nginx 的 brew 只查 nginx，Redis 还搜索 redis@版本；批量 info 读取 full_name、stable 与 installed，PHP 对 tap 另做身份检查。port search 按名称正则和描述筛选制表符结果，原版 Nginx / Redis 分别以 `/opt/local/sbin/<name>` 和 `/opt/local/bin/<name>-server` 存在判定安装。该判定不能辨别未激活的包。基础 brew/port 查询有吞错返回空结果的分支，应在原生区分合法空、部分失败与工具故障。显式刷新先清空表的原版做法会在失败时丢失旧视图，可保留最后成功快照并标明过期。
- `src/render/core/Module/Module.ts` 按模块管理列表；Homebrew 合并在途查询，显式 fresh 在老查询后再拉，全名识别同配方版本变化。port 列表按名字和版本匹配。`VersionManager/{brew,port}/setup.ts` 负责懒加载/刷新；表行提供名称、复制命令、版本、安装状态及操作。Homebrew 还显示已装版本、不可升级原因、升级和清理。通用表只读应保持名称身份、已装与可用版本区分。PHP/MongoDB/Consul/Typesense 的首次加 tap 是特定来源和全局变更，不能在取 Nginx/Redis 目录时执行。
- 原版 MacPorts 行的复制命令与实际运行各有生成路径；卸载可能传 `--follow-dependents`，PHP/MySQL/MariaDB/Python 有额外包，旧 PHP 有编译器例外。普通执行使用架构与代理，通过 XTerm 运行 sudo，卸载后的故障不能当“未开始”。原版生成可写脚本并提权的实现不宜移植；保留真实依赖范围、明确授权、按动作显示和取消、已生效变更和独立刷新终态。

## 历史及原版运行

- `d3728173` 区分同名 PHP 配方来源；`4f02b8aa`、`431ba607` 将已确认升级限定在版本界面且保留用户设置；`9a80af44`、`2fc22ce9`、`325e4fbf` 修复停止归属、受理、传输不确定状态和目录错误。`a9c8714d` 恢复共享终端；`cbdebb26` 默认保留旧版本、支持明确清理。对应源码包括 `src/fork/module/Brew/UpgradeCatalog.ts`、`src/main/core/HomebrewOperationCoordinator.ts` 及 `src/render/components/VersionManager/brew/{Controller.ts,UpgradeController.ts,UpgradeDialog.vue}`。
- macOS arm64 将固定版的 package.json、tsconfig、src、scripts 归档到临时目录，使用原仓依赖逐一运行 `node_modules/.bin/tsx scripts/homebrew-upgrade-{catalog,admission,controller,query-failure,refresh,transport}-test.ts`（六个单独脚本），全部退出 0。断言覆盖实际/可用版本、tap/架构与异常单项隔离，带凭证的互斥、取消及停止失败、命令已提交后的未知结果、页面卸载后的进度、查询超时和错误、迟到结果、刷新保留配置和不回放命令。另用同一固定版 `scripts/helpers/load-isolated.ts` 加载生产 `VersionManager/setup.ts`，注入 Vue 响应式环境和只记调用的来源；验证了 Nginx 默认 Static、Redis 在两种工具检测状态下的顺序、按模块重入恢复和只刷新选中来源。未启动完整原版 Electron。
- 本机只读实测 `brew --version` 为 7.0.17，`brew list --versions nginx redis` 为 nginx 1.27.5、redis 8.6.0（禁用自动更新和分析）。`port version` 为 2.10.7，`port search --name --line --regex` 对两个包分别返回 nginx 1.28.0、redis 7.4.2，数据库提示已有两周以上未更新。`port installed nginx redis` 仅列 redis @7.2.1_0，未标 active，两个原版检测用 bin 均不存在。目录版本、包是否已装、是否激活和是否能启动可在同一机器得到不同答案。所有操作均为查询；未运行 tap、sync/selfupdate、安装、卸载或升级。原版历史脚本及本机两个工具的结果未覆盖完整的 MacPorts 图形交互或 Linux/Windows 实机。

## 现有 Rust 和 NSH 边界

`src/components/VersionManager/{Index.tsx,Provider.ts}` 可接一个 Static controller 及一个固定配方命令来源。来源是页面内 signal，刷新按钮仅对应 Static，挂载时会进入 Static；已有 Homebrew 视图为固定配方动作，未读取上述库行。`src/modules/Nginx/Module.tsx` 在 Windows 不提供 brew，其他平台注册 nginx。Nginx 包动作退出后刷新 installations 与 Static，未取活动 Homebrew 目录。Redis 当前生产页没有 Versions，需通过模块注册接入第二消费者。

`crates/core/src/package_manager/{homebrew.rs,brew.sh}` 用可信模块声明的单配方和枚举动作，Unix 可从登录环境或平台 prefix 找 brew，Windows 返回 unsupported。`HomebrewCoordinator` 对变更要求 confirmation 并锁住活跃 PTY；`src/components/VersionManager/brew/Controller.ts` 支持重入现有终端、守护进程退出、表示命令成功后刷新不完整。这些代码未提供按行查目录、接受多 tap 身份、运行影响预检或 MacPorts 执行计划。不能以品牌名、任意字符串或可编辑的复制命令放宽 Rust 动作入口。`crates/platform/src/{discovery_env.rs,discovery.rs}` 已处理检测到的管理器身份、Cellar、扫描与缓存失效；安装扫描来源标签和可安装包的库目录有不同生命周期。

**裁定。** 只读来源与刷新可以进入独立实施；预检、变更操作、提权、SDKMAN 和未接入的模块依赖各自保留验收。调用方可使用同机真实来源验证，负例采用隔离管理器和可控响应顺序。两份范围与调查文档由同一 reviewer 起草，主清单由包负责人另行对照，后置验收需由非实施者检查。平台范围和首段逐项验收见[版本来源清单](../modules/version-sources.md)。
