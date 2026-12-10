# IN_PROGRESS

起点为 A8.6。原版注册及产品入口清单已列出 174 项，其中 71 个内置模块、38 个工具和 14 条插件目录记录。入口数不能作为行为完成度。迁移记录门禁及 7 组正负例已在本机通过，远端 CI 未执行。

本轮已独立核对六张参考图、三条公共 UI 生产路径及历史修复。Nginx 常用字段、静态版本表与共享日志阅读器均处于实施和验证阶段。常用字段后审发现 URL 片段会导致误插入重复指令、禁用值在保存时丢失、暂态空值可能写盘，已修订。macOS 原生配置字段保存、替换草稿、重载以及独立磁盘全文比对已通过；1200×800 pt 窗口实际为三列。静态表正在修复安装标记与实际可执行文件脱节的问题。

恢复时先读 tracker、各条目 acceptance 和 reviews，再检查 git status、最近提交、运行中的测试。前置审查通过只覆盖对应的小工作包。后续尚有公共 Conf 工具栏、完整共享 UI、正式 Redis、其余 W2–W9、发行与跨平台验收。没有 V1 发行候选。

本机先按 README 将 rustup 加入 PATH，再运行 `python3 scripts/check-migration.py --self-test`、`node --experimental-transform-types tests/architecture/nginx-common.mjs`。运行 `python3 scripts/verify-workflow.py --common-fields-only --screenshots-dir /tmp/flyenv-v1-conf-images`，脚本自建隔离数据根。首次使用系统 rustc 1.86 执行 nsh check 未能编译 NSH 0.8.1；rustup stable 为 1.100.1。
