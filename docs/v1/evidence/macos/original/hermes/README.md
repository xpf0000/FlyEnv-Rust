# Hermes 原版窗口基准

在 FlyEnv-Rust 根目录运行 `sh docs/v1/evidence/macos/original/hermes/run.sh` 复拍并校验，或用 `python3 -B docs/v1/evidence/macos/original/hermes/verify.py` 单独核验。复拍需要 macOS、2× 显示和相邻原仓已安装的 Electron 依赖。

使用 tests/parity/original-renderer 中的 Composer 宿主及固定提交 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 git archive。APFS 克隆依赖，退出清理临时目录。隐藏窗口挂载真实 Hermes 侧栏与 Index、Service、Config、Logs、Sessions、Skills、SkillsInstalled、SkillsAll、SkillView、SkillInspect，复用原版全局样式、Element Plus 语言上下文、词典、Monaco 与 XTerm 组件。侧栏仅放 Hermes。Providers.vue 在该版本的 Index.vue 没有入口。命令组中的模型及认证按钮仍按 command.json 展示。

## 实测范围

英文浅色 1200×800 和中文深色 900×800 各 58 帧。编辑器沿用独立 vs-dark 主题。每个窗口包括以下状态。

- 服务初始加载、未安装、安装及完成、已安装、命令组展开和折叠、带参数输入、执行及结束、网关启动中、运行和失败。分组展开覆盖 12 个分类的全部命令。
- config.yaml、.env、SOUL.md 三种文件及 gateway、hermes 两个日志。
- 会话列表、名称过滤、空结果、加载、删除确认及任务。技能列表、加载、分类过滤、空结果、内置与 Hub 及本地三种菜单、重置及卸载确认、启用反馈、技能文件的分栏、代码和预览。
- 七种在线来源、翻页、每页条数、搜索与空结果、在线菜单、检查抽屉和安装任务。

## 隔离及差异

所有文件与监听均为内存数据，Markdown 预览使用 markdown-it 处理固定文本。宿主拦截网络和导航。IPC 仅记录并返回测试数据，外链及目录打开操作仅记录目标。XTerm 使用真实组件和内存输出，宿主禁用 GPU 后采用 DOM 渲染，未启动 PTY、执行指令、访问真实账号或变更服务。在线表格只放三条示例数据，分页使用模拟总数，校验覆盖页码和来源参数。未实测真实安装、文件写入、Markdown 扩展渲染或后端时序。

英文展开侧栏点击一次运行中的开关，原版 v-model 与 change 各触发一次 stopGateway。中文折叠后开关不可见，从服务表单停止只触发一次。两次操作均留在 shots/renderer.log。布局和可见文案在 shots/layout.jsonl，PNG 摘要在 shots/sha256.txt。
