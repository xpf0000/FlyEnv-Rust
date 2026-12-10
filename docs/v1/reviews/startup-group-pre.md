# Startup Group 原版独立前审

基线为 FlyEnv 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。本次读取注册、编辑器、存储、实际模块适配、侧栏与托盘，并在 macOS arm64 执行该提交的 TypeScript。以下结论用于审查正式多服务组。

## 注册、编辑与持久化

- `src/render/components/StartupGroup/Module.ts` 将 `startup-group` 注册到 Console，侧栏顺序为 1，`isService=false`、`isTray=false`。现代托盘另由同目录的 `tray.ts` 投影可见的启动组。
- `GroupEditor.vue` 支持名称、描述、颜色、成员顺序，以及“启动失败后继续”。名称去掉首尾空白，须有内容；新组默认不继续。编辑器根据最新候选筛除失效项。普通服务同模块只能选一个已安装版本，PHP-FPM 有单独的多实例规则；语言类可以选多个服务项目。同端口等冲突有提示。
- `class/StartupGroupManager.ts` 通过异步 Storage 写入 localForage 键 `flyenv-startup-groups`。值为 `groups` 和可选的 `defaultStartupGroupId`。每组独立保存 ID、名称、说明、颜色、成员列表、失败策略与创建/更新时间。原版支持空组；默认组必须非空。删除默认组或清空其成员会清除默认引用。
- `class/StartupGroupStore.ts` 共享首次加载，旧读取错误会归一为空配置，保存成功后才更新内存。拖动组必须提交完整且无重复的组 ID，原顺序无须保存。原版异步写入没有全局写队列。`Index.vue` 提供删除确认、运行期间的编辑约束，并按授权状态限制新建第二个组。

## 目标与动作

| 条目 | 原版解析及实际操作 |
| --- | --- |
| 服务版本 | `type.ts` 保存成员 ID、模块、versionPath、versionBin。逻辑键取模块加 versionPath；运行时从该模块实际安装清单按 versionPath 找目标。状态取目标的 run/running，调用该目标 start(interactive) 或 stop(interactive)。 |
| 语言项目 | 注册项目需具备服务属性，启动时核对项目 ID、目录路径和目录存在。状态取项目的 isRun/running，动作走项目的 start(false,false,interactive) 和 stop(false,interactive)。Node 的语言运行时行不能代替已登记的服务项目。 |
| 候选准备 | `class/StartupGroupRuntime.ts`、`class/StartupGroupCandidate.ts` 只加载涉及的源，同源去重后并行获取。PHP-FPM 借用 PHP 安装清单。已经登记的路径失效后应保留“失效”反馈。 |

## 执行、侧栏与托盘

1. `class/StartupGroupRunner.ts` 为执行中的组和单项共用互斥状态。每一步重新解析成员、读取状态，启动按保存顺序逐项等待，停止逆序逐项等待。成员失效记 invalid，已达到目标或正在处理记 skipped，检查或执行抛错记 failed。适配器返回 false 或错误字符串也会传回失败。
2. 默认启动遇到 failed 后将余下条目标为 not-run，已经启动的成员保持运行。开启“失败后继续”才能越过该失败。invalid 和 skipped 继续处理其余成员。停止时即使一个成员失败也继续处理其余项。finally 释放执行状态。组级执行期间不能插入其他组或单成员动作。
3. `class/StartupGroup.ts`、`class/StartupGroupManager.ts` 和 `GroupCard.vue` 区分无效、执行中、全部停止、全部运行和部分运行。混合状态下，只要任一成员运行，切换动作就是停止。现代托盘同样使用实际成员状态，并按全局执行状态和空组禁用操作。
4. `src/render/components/Aside/groupService.ts` 和同目录 `Index.vue` 只把可见且有有效默认组的组控路由到命名组；其余走历史可见服务集合，跳过显式退出组控的模块。手动点击传交互意图，自动启动不允许弹授权提示。自动流程等待异步准备后再次核对默认 ID。
5. 隐藏启动组前会检查全局执行状态并要求确认。对各组逆序收集的目标跨组去重；若有执行中成员则拒绝。依次停止后再检查剩余运行/执行中状态，停止失败会阻止隐藏；失效和已跳过成员另有反馈。

## 历史与实测

| 证据 | 结果 |
| --- | --- |
| `25d01d47`、`24cc9c45`、`d6a87d55` | 存储迁出通用设置、补组生命周期、收紧刷新/停止次序。 |
| `04b8930c`、`bcf273fd`、`957526ab` | 托盘相关接线与启动失败继续策略。 |
| 固定提交的 `node_modules/.bin/tsx scripts/startup-group-runner-test.ts` | 退出码 0。 |
| 隔离运行固定提交的原始 Store、Group、Runner，向成员接口注入受控状态与失败 | 退出码 0。实测顺序、逆序、互斥、skipped/invalid/failed/not-run、手动/自动交互标志、默认组和持久化写失败。未在用户机器启动或停止日常服务。 |
| 历史 `043533fa` 的 `scripts/startup-group-test.ts` | 旧综合脚本后来被 `885e2c2b` 删除。独立归档运行在第 1133 行的历史源码文本匹配失败，因此未计作通过。 |

首段原版证据覆盖命名组及其成员分派。现代托盘、隐藏时批量回收、自动启动/交互授权、许可数量、PHP-FPM、语言项目和旧集合路由各有独立入口，验收需逐项对应。真实多进程、未知 PID 保留、重启后持久化以及其他桌面平台仍需在移植后的产品验证。
