# 单目标验收机制回归

基线 a84a6db8，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。macOS arm64，NSH 0.8.1。验证对象是[公共验收流程](../../../migration/README.md#单目标验收)。未迁移新模块，未据此更新业务验收状态。

- 独立前审 /root/review 查出原检查允许空断言、失败断言和其他平台替代 macOS。保留历史检查，在新增目标关闭时检查适用性、具体观察、独立复核和实机记录。对已有五条库存结论不追溯改写。显式 `python3 scripts/check-migration.py --target Qdrant` 以缺少 module.qdrant.json 验收索引退出 1，符合负例预期。
- `python3 scripts/check-migration.py --self-test` 通过 20 项，覆盖旧三种断言格式、分包归属、独立复核、失效夹具、失败重试和错误观测。174 条库存均可生成计划和草稿，未执行其他目标的业务流程。
- `python3 scripts/check-migration.py --probe nginx --output "$D/nginx.json"` 以同时声明 Static、包管理、配置、日志及终端的注册作为公共套件选择样本。首次 PackageCatalog 第 2 项等待 Homebrew was not found. 超时，窗口实际为 Homebrew 链接、is not found 和帮助面板。其余 7 套继续执行并通过，合并退出 1。对照 08a17160 及 ManagerTable，改为检查缺失页、官网链接、提示、帮助和安装按钮，刷新后缺失页消失。原命令追加 `--only PackageCatalog` 通过 5 项。合计 28 项，核对[最终回执](shared-probes.json)中 8 个命令、退出码及直接夹具摘要。工作树原有 ManagerTable 版本展示修改不在本次提交内。
- `python3 -B tests/ui/verify-qdrant-delta.py "$Q" "$D" direct` 和末参 download 使用隔离副本，素材见 [Qdrant 记录](../qdrant-delta.md)。取消无副作用，确认后 PID 17626 在 51817 读回点 42，替换快照后单一中文顶层消息。下载 0 B 空条到 3% 后取消，无安装发布。两项退出 0。
- 独立后审 /root/post 初审指出拆分 provider 漏判 Static、跨包前缀误收、条件探针未核实及夹具变更未失效。调整后复核通过。更早的临时 Qdrant 组件回执只计算测试文件摘要，不用作新格式通过依据。
