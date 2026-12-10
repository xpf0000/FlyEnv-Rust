# 模块显示、设置分组与首次选择独立前审

行为编号 `settings.module-visibility`、`startup.module-onboarding`；独立审查 visual。

visual 独立调查原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。分析入口包括 Setup/Module、ModuleShowHide、ModuleOnboarding、App.vue、Aside/Index.vue、Tray/App.vue，以及 StartupGroup/Module、StartupGroupRunner、Module/Module 与主进程 ConfigManager。以下记录先于同实施方的清单对照。

## 模块与组

- Settings 的 Module 页使用当前 OS 的平台注册结果。console、site 在前，后接自定义分类及其他内置分类。类别内按 typeFlag 排序；缺少 moduleType 的内置项归 other。三列卡片在 2xl 变四列。单卡显示名称和开关，插件可显示其标记及版本。新增/编辑自定义、许可证提示与插件安装是不同操作。
- `showItem[id] !== false` 即可见。组开关表示组内**至少一项**可见，包括该组的自定义项；部分选中时点击会全部关闭。先逐项 await 内置成员的 guard，全部允许才批量改标记并保存一次；单项、组各有在途保护。独立的纯自定义组有自己的保存路径。切换当前页面失效后 Aside 导航到首个当前可见项，Settings 自身总可达。新注册与其他平台项须保留现有标记；用户可以在隐藏了所有业务模块后回到设置。
- 原版普通内置模块存在实际副作用。Module/Module.ts 的 watchShowHide 在显示时 fetchInstalled，隐藏且已发现安装时调用该模块的 stop；PHP 的可见性还与 php-fpm 联动。自定义服务走 ModuleCustomer.watchShowHide，单卡保存后也可能请求 stop。新架构若承诺隐藏 Nginx 后原 PID 继续受监管，这是一项明确的产品差异，须以实际 HTTP/PID、后台 monitor、重新显示与退出回收验收。分类显隐、注销、停止服务应有各自清楚的操作边界。
- 原版普通单项和组先改 renderer 状态再调用 saveConfig；finally 解忙，调用方 catch 也可能吞掉错误，未发现相同路径的事务性回滚。新版应等待持久化 ACK 后发布导航和状态；保存失败可重试、组内无部分可见性提交，保留独立已完成的真实动作。异步保存、注销/新注册及晚到的读回均不能覆盖较新设置，未知键也应保留。

## 首次选择

- ConfigManager 在创建默认配置前检查既有 user.json。无旧文件的默认 onboarding 版本为 0；既有文件无此字段时以当前版本 1 接续。已有明确低版本时走升级门。与安装软件、Nginx initialized 标记或目录是否存在无关。新建后未完成就退出，重开仍应进入门。旧用户和已完成用户不重复出现。
- 原版首屏为不可通过 Esc、遮罩或关闭叉跳过的对话框。默认选 PHP，八种可多选的 PHP、Node.js、Java、Python、Go、.NET、Ruby、Rust 预设按各自模块求并集，再固定加入 startup-group、hosts、tools。只对当前平台支持的 flags 逐项设值，保留未知/其他平台旧键。全可见与预设不同。自定义只持久化完成版本并打开 Settings→Module，保留既有显隐。空预设仍有基础模块。程序按支持集给出计数和各预设模块名称，不能把后端未迁移能力展示为可用。
- App.vue 的 gate 等数据目录可用与引导完成，再初始化模块、扫描可见服务；没有可扫描服务仍能就绪。保存成功后才更新内存的标记和显隐；失败停在原选择、保留选择值并允许重试。自定义跳转的准备即使失败也在 finally 放行初始化。带旧版本的普通整份配置保存不能回滚已确认的显隐与引导标记，也不能吞掉同个 patch 内无关设置。
- 证据来自历史 debcf0db、63ede0ed、08840d25、334b174e、61bc71c2 和 057a18bb。后者的 tests 包含旧 renderer 快照、失败 IPC、过时覆盖、平台旗标以及导航异常。885e2c2b 后该综合脚本已从 pin 删除。

## StartupGroup 隐藏和旁路

- StartupGroup/Module.ts 只给 startup-group 注册异步显隐 guard。显示立即允许；隐藏时若 runner 正忙，直接提示并拒绝。否则先确认，取消维持当前显示。确认后调用 stopForHide(all groups)，包含非默认组；每组内逆序，按成员键（服务的 module + versionPath，项目的 module + projectId）跨组去重。先查全体成员状态，有正在执行的成员或新开始的 runner 时不执行停止。空组队列允许通过。原版组配置独立持久化，隐藏不删组和成员。
- 真实 adapter 停止逐项执行；已经停止或正执行项会跳过、不可解析项记 invalid。某项失败仍尝试其余可停项。最后再次查询，任何失败或残余 running/executing 都拒绝隐藏并给出具体成员结果；已成功停下的成员保持真实结果。只有 invalid/skipped 且无剩余运行，可显示警告后隐藏。重复隐藏、旧选择、确认期间启动的成员、停止成功但最终设置落盘失败，均需按实际执行/保存边界分别报告。有真实成员前不得报告已停或已清理。
- 侧栏全局开关与自动启动依据启动组可见性和实际默认组来选择默认组或旧的一键启停。旧路径只含参与组控、可见且受管理的服务。Windows 后台原版传 interactive=false 避免弹 UAC，macOS/Linux 等 helper 就绪；显隐切换不能悄然变成后台启动、提权或单个模块 toggle。
- 原版确有其他入口。Tray 列表按持久化 groups 生成；Tray/App.vue 仅检查列表非空。按 ID 的 startupGroupDo 直接 find/execute；它与默认组入口的可见性判断不同。Router 静态 / 默认跳 /startup-group，还有动态路由、插件入口、自定义模块、可能的旧窗口/命令。若新版承诺“隐藏后的组不可执行”，需在真实统一派发 owner 封住这些旁路并标为刻意增强，不能以隐藏侧栏按钮充当验证。恢复显示须保留原组数据。处理插件/自定义的来源与许可时勿把显隐当授权判断。

## 独立验证

macOS arm64 在临时目录用对应 git archive 的源码和脚本执行，复用 ../FlyEnv 已装 tsx，无个人数据或真实系统服务操作。

| 原版版本 | 实际执行 | 结果 |
| --- | --- | --- |
| 057a18bb | tsx scripts/module-onboarding-test.ts | 退出 0。Vue 模板、语言键、平台预设、保存失败、启动门和主进程过期快照断言通过。 |
| 30c799ab | tsx scripts/startup-group-test.ts | 退出 0，输出 startup group tests passed。该历史脚本依赖 pin 后移除的 compare-versions，临时目录内按该版 yarn.lock 的 SHA-512 核验 6.1.1 后重跑。覆盖 member-busy、关停队列/部分失败/反查、守卫、默认/旧入口，以模拟成员运行。 |
| c39c72d | tsx scripts/startup-group-runner-test.ts | 退出 0，输出 Startup group runner tests passed。该版较窄脚本只直接验证开始时失败后的继续/停止策略。 |

尚待与实施者核对首段范围，并在 macOS 用真实受管进程、全新/旧数据根、失败后的再启动、不同平台注册表、动态注册、当前页回退和侧栏/旁路分别取证。Windows/Linux 的实际窗口与服务、真实 StartupGroup/Tray/插件・自定义模块均按其 owner 分别追踪。

## 首段前审结论

已对照 [实施清单](../modules/module-visibility.md) 并与主实施者核对实际边界。**通过内置模块及设置分组显隐首段前审。** 本段交付 Settings 正常入口、按注册平台显示、单项及分类原子提交、保存失败重试、冷重启持久化、隐藏当前页后的导航，以及隐藏普通运行服务后由原 owner 继续监管的真实操作。原版 watchShowHide 在隐藏时发起停止；本版选择保留监管，后审需同一 PID、真实 HTTP/退出回收证据。startup-group 暂无真实 runner 时只处理导航显隐，不报告任何成员已停。首启门、托盘按 ID 命令、实际组收尾及插件・自定义操作各有后续 owner；首段通过不构成其实现验收。无须等待上述子段才能着手本段。

## 首次选择子段前审结论

已对照主清单、原版 `057a18bb` 实际回归及当前 AppShell、Bootstrap、Rust visibility/settings 文件所有者。**首次引导子段的实施前审通过。** 本段需用下列可直接验证的输入与结果收尾。

1. Rust 在同一可见性文件及同一锁内提交完成版本与当前平台的 flags patch。只有 Custom 模式才只写完成版本。两窗口先后提交不同选择时，后到的旧引导请求必须观察首份已确认事务，不覆写它。旧 renderer 的普通显隐写请求/迟到读回也不能覆盖 ACK 之后的选择。显式同版本的新设置修改照常生效。普通外观保存只更新外观。未知键、其他平台项及将来版本号须保留。
2. 仅含既有合法 settings.json 或旧版 module-visibility.json 的数据根按 1 兼容接续。文件中的显式 0 优先于存在任一旧文件。不存在、读错或无权限应有区分。新根如果在完成前写外观或普通可见性数据，要让退出后仍能识别为未完成，不能被下一次启动误归为旧用户。读取/写入失败均保留原选择及原页；修复故障后在原页重试。不因关闭窗口提升完成标记。
3. 引导期间只显示允许的入口。AppShell 下的 Main/Aside、当前页挂载、initialize、monitor/tick、命令/终端恢复等不能在弹窗背后打开 Nginx/Redis。用真实全新根实查两个模块目录与进程在显示、取消关闭或失败阶段仍未创建；已有独立 A8.6 包管理器环境预热继续按原有预算执行。已保存 ACK 后只初始化一次。Custom 先指向 Settings→Module，再允许业务初始化，若导航准备失败应报告并恢复可操作状态。
4. 以两个独立新根走不同选择后分别冷重启，另测旧显隐格式、只有外观、显式 0 + 外观、无可扫描模块、读取损坏/挂起或重复提交。验证默认 PHP、多选或空选择、全显示、自定义四种行为，基础三项与平台交集、可见计数及未来动态模块信息。补宽窄与键盘/焦点、Esc/点击遮罩不视作同意。Windows/Linux 的真实 UI 仍需相应平台取证。

原子 ACK 与已确认选择、失败留在原页、可重复启动是首段真实准入项。保留未实现模块的迁移状态；独立 StartupGroup/Tray 生命周期仍归对应包。
