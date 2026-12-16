# 原版插件市场对照（macOS）

固定 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。在隔离 Electron 窗口内运行原版 `src/render/components/Setup/Index.vue`、`Setup/Plugins/index.vue` 和 `Setup/Plugins/controller.ts`，沿用原版样式、Tailwind、语言包与 Element Plus。窗口保留侧栏占位。其他设置面板没有加载，授权确认后只核对选中了许可证标签。

## 对照范围

英文浅色 1200×800、中文深色 900×800，各 27 个状态，PNG 为两倍像素。每个窗口通过 54 次隔离请求，检查调用顺序及监听释放。状态名见 [verify.py](verify.py)。

- 官方列表覆盖加载、空态、刷新失败、未授权及确认、安装失败、重装、更新过程与结果、API 不兼容。
- 已安装列表覆盖空态、开关忙碌、禁用、热同步失败后的重启确认和保留提示、卸载确认及结果、混合来源。
- 第三方来源覆盖空态、添加失败、添加中、来源列表、第三方插件、首次信任确认、安装后和删除中。同一来源第二个插件复用确认。
- [布局记录](shots/layout.jsonl)含窗口、控件坐标和文本。[请求记录](shots/renderer.log)保留两次运行的合成参数与回执。[SHA-256](shots/sha256.txt)覆盖全部截图，检查无重复。

所有数据取自合成样本。通过内存 IPC、模拟授权与热同步隔离主进程，阻止外部网络和导航。每种语言有意注入两次热同步失败，验证取消重启后保留已完成的安装，以及确认重启时的调用。未连接真实账号、下载或执行插件，也未实际重启应用。这些截图只用于原版渲染对照。

## 控制器回归

`tests/parity/plugin-market/controller.cjs` 从固定提交读取并转译控制器，驱动可控响应和模拟计时器。断言版本排序、语言回退、读取合并、强制刷新后丢弃旧成功及旧错误、来源 URL 和插件 ID 的操作互斥、不同插件并行、API 门槛、同源确认、热同步失败恢复、两分钟与十分钟超时及迟到回调。刷新竞态通过控制器状态核实，无额外重复截图。

历史脚本 `scripts/plugin-market-ui-test.ts` 在目标提交已删除，引用的 Mailpit 页面也已移除。测试单独核对脚本哈希，并将其文件读取指向仍保留该脚本的历史提交 `043533fa41973ca81e9bb3863a99314fb637bbe3`。历史脚本只验证该历史快照。

## 复现

在本仓库根目录执行。前两项需相邻的 `../FlyEnv` 包含上述提交和已安装的 Node 依赖。完整拍摄还需要 macOS 图形会话及 Electron，使用临时目录并覆盖此处同名证据。

```sh
sh tests/parity/plugin-market/run.sh
node tests/parity/plugin-market/controller.cjs
python3 -B docs/v1/evidence/macos/original/plugin-market/verify.py
```

本次完整拍摄、控制器和历史断言、离线校验均通过。仅复核现有证据时可单独运行最后一条命令。
