# RoadRunner macOS 主清单

固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。对照 src/render/components/RoadRunner/{Module.ts,Index.vue,aside.vue,ProjectEdit.vue,project.ts}、LanguageProjects/Project.ts 和 src/fork/module/RoadRunner/index.ts。

- RR1 语言模块顺序 7，图标内边 4、侧栏 28，LanguageProjectASide。默认项目、Service 版本表和 Version Manager，仅 Static 指向 roadrunner-server/roadrunner/releases。isService/isTray 另核实际消费者。
- RR2 扫描 rr，roadrunner 目录、用户目录、系统路径及受管包，去重。在其父目录依次 --version、version，成功时合并两流，前缀 rr/roadrunner 或裸版本，允许 v 和 2 到 4 位数字段。无结果保留错误，成功缓存，保留 A8.6。
- RR3 原版 _fetchOnlineVersion 目录与官方 macOS 预编译包。校验 digest，处理包装目录、可执行位和 macOS 隔离，原版路径 app/roadrunner/版本/rr，收据卸载。复用下载队列及其暂存、取消和终态。
- RR4 按 Vue 顺序 PHP Worker（默认）、Existing Config、Laravel Octane、Fileserver、Custom。默认 3000，PHP 选择仅 Worker 与 Octane，PHP 项用 phpBin 或 path/bin/php。映射 roadRunnerPreset、ConfigPath、ConfigManaged、PHPBin、PHPVersion 五旧字段。rr serve -c 相对路径 -w .，Octane 127.0.0.1，命令转义及旧项目缺省推断按 project.ts。保留环境、配置和 sudo 入口。
- RR5 .rr.yaml、.rr.yml、rr.yaml、rr.yml、rr.json 顺序，新增识别 Existing，编辑及改路径同步 address。保存前按模板仅 Worker、Fileserver 创建缺失文件。已有文件仅改首 address，受管 Worker 才更新命令。非配置预设清除对应项。原版新增、编辑和快编通过 setDirEnv 再同步端口，单独启动不写配置，scripts/renderer-operation-boundaries-test.ts:448 锁定该步骤。Rust 保持项目所有权、文件授权、revision 冲突及失败中断。真实 rr 文件服务、换端口、重开、停止由 LanguageProjects 监管并按运行身份回收。
- RR6 核对 fork 独立 initConfig 的 .rr.yaml/.default、index.html 与 8080 及两个版本日志的实际可达性。检查托盘、启动组、MCP 和遗留数据，按实际调用链接入。

原版历史 eee73d52 引入编辑器，41722017 编辑器调整为格式差异，f84aed13 仅重排预设类型。另追注册与运行链历史。

[独立盲审与交叉复核](../reviews/roadrunner-pre.md)所列补充全部采纳。配置加号按用户明确动作立即写，普通保存时在既有项目校验和停止后写。启动组和托盘只消费项目。MCP 的独立服务以版本为单位，另行验证。保持三页，不能把 MCP 的独立服务放进项目开关。保留 963af8ee 的 OneEnv 和 b437993d 的缓存行为。旧字段显式预设优先，再按命令推断。未确认文件授权或版本变化时保留原文件，向用户显示错误。见[原版验收](../evidence/macos/original/roadrunner/README.md)。
