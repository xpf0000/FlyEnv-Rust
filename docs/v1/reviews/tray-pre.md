# 托盘与主窗口前审

业务基线固定于原版 c39c72d。托盘的菜单、状态和窗口生命周期由几个消费者共同维护，需用同一份运行状态和相同的退出路径迁移。

| 原版入口与历史 | 迁移验收 |
| --- | --- |
| `src/main/ui/TrayManager.ts::menuChange`、`src/render/tray/App.vue`，历史 76fc1b98、bcf273fd | Classic 与 Modern 均显示默认控制、按保存顺序排列的具名启动组、可见服务、显示主窗口和退出。Classic 计数超过 15 个控制时移入 More，分隔线不计数，主窗口和退出一直在第一层。 |
| `src/render/components/Aside/Index.vue::trayStore`、`trayIsRunning`，历史 fc51bfce | 控制项反映可见性和忙碌态。图标反映所有受管服务，包括在默认组之外运行的服务。具名组为空或操作中时禁止再次启动。仅生成菜单不得预扫描每一个未使用的模块。 |
| `src/render/components/StartupGroup/tray.ts`、`StartupGroupManager.setGroupEnabled` | 点击具名组运行该组，不能从当前业务页读取另一版本或另一项目。关闭仍经过组的逆序停机，错误保留每个成员结果。显式托盘点击继承交互式权限意图。 |
| `src/main/ui/WindowManager.ts::handleWindowClose`、`src/main/configs/page.ts`、`Application::handleTrayAction` | 主窗口关闭时隐藏，仍然可以从托盘恢复；实际退出复用有确认的应用退出和进程回收。窗口恢复不能丢失现有草稿。 |
| 1702b06a、69dc3eb1、bd9e0c9a、9ad5b4dc | 原版 Modern 窗口从图标定位，缺少图标坐标时用光标，需适配显示器各边缘及桌面空间。Classic 由系统放置菜单。主窗口恢复包含原版 Dock 与显示器规则。 |

macOS arm64 对固定原版运行 `./node_modules/.bin/tsx scripts/window-presentation-test.ts` 与 `./node_modules/.bin/tsx scripts/startup-group-runner-test.ts`，均退出 0。窗口 36 条回归覆盖取消未完成的 show、显示器移除与负坐标、缩放、全屏及托盘窗口保护。

首段接 NSH 系统原生 Classic 菜单，以现有 AppModules、启动组控制器和应用退出为唯一运行入口。再验证默认 Modern 样式及首选项、多显示器和其他平台。主窗口原生恢复首先使用当前 NSH Window API 的焦点能力。
