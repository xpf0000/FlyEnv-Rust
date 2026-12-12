# Composer 后审，macOS arm64

原版 c39c72d，[主清单 CP1–9](../modules/composer.md)与[正常窗口、实测命令](../evidence/macos/composer.md)。后端 cp_back_post 和视觉 cp_visual_post 独立查差异、日志与实图，修订后复核。结论只覆盖以下已验部分。

- CP2、CP7。原版文件探测接受 0644。共用命令发现曾跳过这种 PHAR，改为仅文件提供者选择 Documents，普通命令仍检查执行位。受管区的同名假链接曾抢占真实 PATH 来源，先排除链接再去重并核收据。负例及修订后外部来源断言通过。缓存热读、重开、改写和坏值修复由 composer_discovery 覆盖。签名与目录测试通过，CP7 全局代理、Finder 等仍待联验。
- CP4–6。绑定来自模块声明，按已安装行解析独立 CLI，拒绝指向 FPM 的同 inode、替换链接和跨模块伪造。系统分支保留旧序列化，改名保持 ID。一次重开碰到 inUse，重复运行 12 次未再现。另用克隆的锁描述符稳定复现同一错误，事务结束显式释放后 15 个命令环境和 8 个扫描测试通过。没有改变服务租约，未断言原偶发错误必为继承描述符。
- CP1、CP3。初稿从 Static 或 Homebrew 切回 Local 不会重新读取空结果。独立审查后仅空表重入强制刷新，既有非空结果保留。原版与原生截图的来源起点 Composer 456 与 455，Maven 431 与 430。标题和目录图标起点差不超过 1 点。实际长 CLI 路径修订后每项单行。Static 左栏、版本列、粗体标题和 59 行高已修正，官网图标和最右两列仍差约 6 点。中文深色等状态需继续同图验收。保留原生隔离配置提示和确认。PHP 父页暂未达到原版标签，目录首读及保存时序按 CD1–4 跟进。备注身份仍缺原版四元键。
- CP8 只验证读取和切换，升级和清理按 BU1–8。CP9 消费者未验。未作整模块通过结论。
- fmt、Clippy、NSH check、项目类型、架构运行时与反例、调度和命令环境测试通过。协议自测匹配 49 DTO/枚举、162 模块方法。NSH InstalledAlias、InstalledRows、PackageCatalog、StaticVersions 分别通过 8、3、5、2 项。Redis 窗口的 PONG、并行 Nginx HTTP 200、日志与回收通过。verify-workflow.py 的离线配置段通过，下载 1.28.0 显示 Error 等待卸载入口超时。独立 GET GitHub 该文件 30 秒未接收字节，同源两个版本再试均连接超时。保留待复跑。ohmyrust audit 退出 2，95 错误、69 警告，与修改前数量一致，未清零。
