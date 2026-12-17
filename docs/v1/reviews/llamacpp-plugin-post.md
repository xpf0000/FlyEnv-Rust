# llama.cpp 官方插件与服务入口后审 · macOS arm64

独立 reviewer `llama_integration_review` 从 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `plugins/llamacpp/render/{Index.vue,aside.vue,controller.ts,launchController.ts}`、共享 ServiceManager、运行时 fork 和历史测试追踪用户操作。在 FlyEnv-Rust `43a773f1` 的工作树审查[迁移范围](../modules/llamacpp-plugin.md)中的 LCP01–03、LCP05–07、LCP19–20、LCP28–32 相关入口。其余子工作包需各自的回归证据。[独立前审](llamacpp-plugin-pre.md) · [原版视觉与交互证据](../evidence/macos/original/llamacpp-plugin/README.md)

## 源码复核

- LCP01。应用在启动时读取本地插件目录。宿主根据有效安装记录、官方来源和归档 manifest 核准原生 adapter，报告 `executable` 后才加入 AI 侧栏。macOS arm64 原生模块以 `llama-cpp`、`asideIndex: 70` 注册，无托盘。侧栏、启动组和服务表复用同一安装列表及子进程所有者。包停用或卸载调用宿主回收，正常 Stop 也保留对已加载所有者的访问，便于在目录记录异常时停止原进程。[宿主授权与撤销](../../../crates/application/src/plugins/services.rs) · [前端注册](../../../src/plugins/Registry.tsx) · [正常模块](../../../plugins/llama-cpp/render/Module.tsx)
- LCP02、LCP20。五页顺序与原版一致，设置页按保留挂载接入。切出设置和侧栏导航共用草稿确认，配置及关联进入指定模型，查看仓库进入模型库。`AppModules.navigate` 丢弃被较新导航替代的结果。低频的可见性恢复、外部包撤销仍可直接改变 `activeId`，本轮的草稿导航结论限常用页签、侧栏和设置入口。[页面导航](../../../plugins/llama-cpp/render/Module.tsx) · [草稿确认](../../../plugins/llama-cpp/render/settings/Controller.ts) · [应用导航](../../../src/core/AppModules.ts)
- LCP03、LCP29、LCP31。初稿使健康运行本身禁用服务模型选择器，原版的 `running` 表示操作中，`run` 才表示在线。复核时，在线选择可以进入确认，忙或过渡状态禁用。切换前带运行代次与 bin 重验，停止状态有运行时则先预检新模型。启动状态现在同时使用代次、阶段与 PID 判断变化，修复在 Starting 观察过一次就跳过 Running 的问题。后端在同一组锁中取得状态与快照，观察请求核对启动代次。展示端点保留实际监听地址，通配地址的回环转换只供内部观测。恢复上次启动要求已无子进程且目标是该运行时。[服务工具栏](../../../plugins/llama-cpp/render/ServiceTools.tsx) · [状态与切换](../../../plugins/llama-cpp/render/Module.tsx) · [Rust 启动操作](../../../plugins/llama-cpp/fork/src/operations.rs) · [运行快照](../../../plugins/llama-cpp/fork/src/service.rs)
- LCP05–07、LCP30。卸载先核对用户确认时的运行时身份，再停止使用同一目录的子进程。启动失败且清理失败时保留子进程所有权供 Stop 重试，启动冲突、停止或清理失败均会中断后续启动或替换。前置端口检查在停止旧服务前进行，失败恢复以已无自有子进程为前提。同 macOS arm64 Metal 的旧 manifest 可进入发现与预检。Windows 锁重试和其他平台运行时属于本轮范围之外。[运行时所有者](../../../plugins/llama-cpp/fork/src/lib.rs) · [进程与日志生命周期](../../../plugins/llama-cpp/fork/src/service.rs) · [运行时身份](../../../plugins/llama-cpp/fork/src/runtime.rs)
- LCP19。仅首次缺少 V2 时先扫描自身默认根，为已经存在的可运行主文件建档并在无有效旧选择时取首项。空根写默认值及空选择，已有空 V2 时后续发现或下载不自动选服务模型。损坏的 V2 传播读取错误并保留原文件。原版存储回归覆盖首次持久化、真实存储读取失败、非法 V2 留存及旧值迁移。新版复核限受管目录和显式提供数据的迁移函数。[初始化入口](../../../plugins/llama-cpp/fork/src/operations.rs) · [V2 读取与迁移](../../../plugins/llama-cpp/fork/src/profiles.rs)

## 待复核的行为和视觉

- LCP28。首轮复核发现设置页“保存并启用／重启”跨预检、保存和实际执行三个请求。服务草稿预检未固定所选模型，保存回包里的选择可能已被另一入口修改。原版 `tests/controller.test.ts` 的 `service apply persists the admitted snapshot even if the editor changes during preflight` 验证不可变输入。应检查防止预检期间换模型、换运行时或服务代次的回归，保留已保存而进程切换未完成的结果。[设置 Apply](../../../plugins/llama-cpp/render/settings/Controller.ts) · [宿主路由](../../../plugins/llama-cpp/fork/src/operations.rs)
- LCP02–03。服务页以公共 ModulePage 和 ServiceManager 承载原版结构。源码仍有可观察差异，公共主标签使用有间隔的 tab 样式，原版为相连的单选组。NSH 弹层从触发器起点对齐，原版为 `bottom` 居中。NSH 模型选择器忙时禁用，原版另显示加载状态。NSH 用带 tooltip 的 Button 表达原版非操作标签。应以相同语言、主题、尺寸和流程复核布局与焦点。待验英文 1200×800、中文 900×800、有效最小宽度 800，以及运行中切换确认、切换忙、端点差异、无配置与草稿离页状态。[模块页](../../../src/components/ModulePage/Index.tsx) · [服务工具栏](../../../plugins/llama-cpp/render/ServiceTools.tsx) · [原版截图目录](../evidence/macos/original/llamacpp-plugin/shots/)

## 独立实测边界

- 本轮独立运行平台为 Darwin arm64。用 Python `hashlib.sha256` 读取相邻原版仓库的 `dist/plugins-release/llama-cpp-0.2.11.flyenv-plugin`，摘要为 `918c1f29e69bc6a2ef0aabfe82b294796c989ad87d77c916ae70bbf2d74248c3`。用 `LC_ALL=C /usr/bin/tar -xOf` 读取包内 `llama-cpp/plugin.json`，与本仓 `official.json` 逐字节一致。两个声明的 `.mjs` 入口均有实际内容。归档读取使用 libarchive 的 7z 支持。[编译时比对的 manifest](../../../plugins/llama-cpp/official.json)
- 阅读并对照了原版 `controller.test.ts` 的应用失败、竞争请求与迟到状态，`storage.test.ts` 的初始存储和损坏记录，`runtime-install.test.ts` 的备份恢复，`fork.test.ts` 的启动快照依附。未在此独立审查重跑这些历史测试或其他模块。应用本机测试脚本使用真实归档的 manifest、临时合成安装记录及不可运行占位入口，以正常侧栏接入已知 adapter。正常窗口结果由当前实跑证据提供。完整归档经市场、许可、下载、解包及宿主事务安装的端到端结果，以及复拍视觉结论，仍待独立证据。[正常窗口复现脚本](../../../tests/ui/verify-llama-plugin.py) · [生产安装事务](../../../crates/application/src/plugins/changes.rs)

## 实现后的复验

- LCP01。应用层使用真实 0.2.11 归档完成回环市场安装、核准、读取设置和服务、停用、重开、同版本重装及移除。业务设置跨停用和重装保留。由主代理执行，独立 reviewer 核查过归档身份。[市场实测](../evidence/macos/llamacpp-plugin/market.log)
- LCP28。预检现在固定运行时、已选模型和配置输入。保存后的启动请求验证预检所选模型、各自修订及可用时的进程代次与运行状态。新 Node 回归在预检后改变选中的模型，仍使用原模型的确认身份，按部分成功保留已保存结果。真实 Rust 启停回归另验证代次过期与停止后拒绝旧切换。[回归命令](../evidence/macos/llamacpp-plugin.md)
- LCP02–03、LCP08、LCP22、LCP32。主窗口的英中两组基础流程完成。[独立视觉后审](llamacpp-plugin-visual.md)记录截图的实测差异及同数据重拍缺口。完整视觉验收继续保留。
