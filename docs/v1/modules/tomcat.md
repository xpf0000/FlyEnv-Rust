# NOW · module.tomcat · macOS arm64 · IN_PROGRESS

范围仅 Tomcat。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3。上一阶段生产代码 6e92ee02，测试和证据 103c23c2。本轮自 6608f812 接续。起点四份规则及任务文件字节核对未变。仅本地提交，未推送。其他平台 NOT_RUN。

## 进度

[前审](../reviews/tomcat-pre.md)冻结 10 条。[后审](../reviews/tomcat-post.md)分段复核，尚未整体签结。CLOSED 0。DELTA 7 为 navigation、discovery、installed-foreground-jvm、brew、config、catalina-log、consumers。NEW 3 为 static、base、site。[行为清单](../migration/tomcat.json)中 IN_PROGRESS 8，VERIFIED 2。20 项限定范围的方向断言 PASSED，日志和数据目录分别在 45ab3531 和 cc14ae39 签结，其余待独立后审。复用九组公共探针和起点已测双发行服务的有效部分。共享宿主只增加 Tomcat 面板声明与注册，另见[七项 L2 复核](../evidence/macos/tomcat-native-impact.md)。

[实机证据和重测触发](../evidence/macos/tomcat.md)含双版本、站点、JSP、WAR、SNI、MCP、组控、静态和 Homebrew 安卸。新增旧缓存损坏与取消、发行软链及重探、日志轮转及权限、二维码与配置原生面板、跨类型重名、窄窗固定列、隐藏窗口托盘停服、意外退出及运行中保存重启。末轮 AppKit 宿主 SHA-256 3aef5957cf7056bd9e2da2e58ec6d6903f8e51056ea73d942eacac8b634bbd0b。更早两次调试宿主启动崩溃复测通过，根因未定。

[版本选择](../evidence/macos/tomcat-discovery.md)、[静态包](../evidence/macos/tomcat-static.md) 和 [启动及停机](../evidence/macos/tomcat-readiness.md) 单独记录。旧 startup.sh 首选及备注不转换，外部目录每套安装重新选定，旧文件保留。Catalina 读失败保留错误、禁用清空，恢复后重读。启动核实进程和全部监听，不请求站点。可解压缺文件的缓存手动重试，截断包自动重下一次。

## 未闭合

- 默认迁移检查、架构 runtime 与 self-test、wire、Clippy、nsh check 已通过。目标检查 python3 scripts/check-migration.py --target module.tomcat --self-test 退出 1，缺 docs/v1/acceptance/module.tomcat.json。--plan 有 28 项基础检查，另需核对 interaction、files、panels、dependency、drawer、terminal、cache、wire 等条件。未用占位结果填报。
- 仍需处理无有效行和登录 PATH、正式窗口下载进度及停机超时、Brew 升级和授权失败、连续保存失败重试、意外退出提示语义、组控异常及 Onboarding、站点自定义日志命名与证书切换、跨版本 MCP 和其余视觉边界。详见各行为 open。进度四帧来自共享控件夹具，真实下载另证。
- 已授权明确选定外部目录建立归属、回环 HTTPS 和本站最新实际日志。站点保存后预览 hosts，失败保留记录且不重启。真机仅预览关闭，写入结果用隔离写入器。未改系统 hosts、PATH、证书或系统服务。Homebrew 授权已执行，Tomcat 与新增 JDK 已卸载，五项获准依赖升级保留，不重复安卸。

## 唯一下一动作

先核对 tests/ui/verify-tomcat-discovery.py 的登录环境、旧选择回退及无有效行，再交独立后审。当前构建与 UI 输出在 /tmp/tomcat-goal.ArlO5c，按 uiResults 区分失败和有效结果。
