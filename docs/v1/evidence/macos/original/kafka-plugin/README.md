# Kafka 原版 macOS 窗口基准

2026-12-16 在 macOS 上采集 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。英文浅色 1200×800 和中文深色 900×800 各 25 个状态。原图位于 [shots](shots/)，文件名含语言、宽度、主题和状态。[布局记录](shots/layout.jsonl) 保存原版 CSS 坐标及可见控件，[调用记录](shots/receipts.jsonl) 保存合成数据、IPC 顺序、文件读取和监听器释放情况。

## 覆盖和限制

- 实际装载 `plugins/kafka/render` 的 Index、aside、Topics、Config、Logs、store、policy 和本地词典。复用原版 AppModuleSetup、ServiceSwitch、ServiceManager、VersionManager 的静态版本表、Conf、Log、Monaco、Element Plus 及原版样式。侧栏仅挂载 Kafka 项，其他分组和整窗导航未参与对照。服务列表 setup、存储、路由、文件、IPC 和安装目录均由夹具提供。
- 服务列表使用 Kafka 4.0.0，静态版本表另含未安装的 3.9.0。Java 列排除 11.0.20，按版本降序列出 21.0.4、17.0.9，默认绑定 21，再改为 17。实测运行和切换状态禁用选择框。仅保留 Java 11 时显示安装入口。用原版 manager 清除绑定后验证未绑定空态，恢复候选后重新绑定 21。
- 主题页覆盖未选版本、未绑定 Java、空表、加载、列表、新增空名校验、两分区新增、删除取消与确认、刷新失败时保留旧表。配置页使用与原版 KRaft 默认格式一致的本地 properties 文本。日志依次撤去 server.log、启动错误、启动输出，最后核对空态和工具禁用。
- `cb2cc12d` 修复打开插件时安装状态加载，夹具使用已加载列表，不覆盖真实首次扫描。`89f834c4` 换用公共 ServiceSwitch，此处挂载该组件。未执行 KRaft 测试、安装、服务启动、Java 或 Kafka 命令。消息与配置均为本地合成数据，采集不能证明后端可用。
- Vite 从临时归档读取源码，仅借用相邻原版 checkout 已安装依赖。构建在 macOS 沙盒内禁网，Electron 复用隔离分区，仅允许临时渲染包和 data URL，拒绝系统权限、外部导航和新窗口。完成后删除临时目录。

## 删除后的原版行为

`Topics.vue` 的 removeTopic 将 fetching 置为 true 后调用 fetchTopics，后者在 fetching 为 true 时立即返回。原版成功提示出现时，夹具只剩 3 条主题，表格仍含已删除的 billing.events 共 4 行。采集脚本断言此时最后一次 IPC 是 deleteTopic。点击刷新后才收到新的 fetchTopics，表格变成 3 行。对照 [删除成功](shots/original-zh-900-dark-kafka-plugin-topic-deleted-stale.png) 和 [手动刷新](shots/original-zh-900-dark-kafka-plugin-topic-deleted-refreshed.png)。

## 复核

在仓库根运行以下命令。第一条离线校验现有 50 张 PNG 的尺寸、唯一性、SHA-256、布局和调用记录。重新采集需要相邻原版 Git 仓库和其现有 Electron 依赖，使用单独目录避免覆盖历史截图。

```sh
python3 -B docs/v1/evidence/macos/original/kafka-plugin/verify.py
shots="$(mktemp -d)"
python3 -B tests/parity/kafka-plugin-window/probe.py --screenshots-dir "$shots"
python3 -B docs/v1/evidence/macos/original/kafka-plugin/verify.py "$shots"
```
