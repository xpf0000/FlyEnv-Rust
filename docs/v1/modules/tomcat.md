# NOW · module.tomcat · macOS arm64 · BUDGET_LIMITED

范围仅 Tomcat。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3。生产代码 6e92ee02fe78fedff7b793957d397deb2a2a8e18，测试和证据 103c23c2ed9506e0a0fc585a3f99001f9cb5d83d。起点四份规则及任务文件字节核对未变。仅本地提交，未推送。其他平台 NOT_RUN。

## 进度

[前审](../reviews/tomcat-pre.md)冻结 10 条。[后审](../reviews/tomcat-post.md)分段复核，尚未整体签结。CLOSED 0。DELTA 7 为 navigation、discovery、installed-foreground-jvm、brew、config、catalina-log、consumers。NEW 3 为 static、base、site。[行为清单](../migration/tomcat.json)中 IMPLEMENTED 1，IN_PROGRESS 9，VERIFIED 0。20 项限定范围的方向断言 PASSED，10 项来源及未决列表仍待签结。复用九组公共探针和起点已测双发行服务的有效部分。共享宿主只增加 Tomcat 面板声明与注册，另见[七项 L2 复核](../evidence/macos/tomcat-native-impact.md)。

[实机证据和重测触发](../evidence/macos/tomcat.md)含双版本、站点、JSP、WAR、SNI、MCP、组控、静态和 Homebrew 安卸。新增旧缓存损坏与取消、发行软链及重探、日志轮转及权限、二维码与配置原生面板、跨类型重名、窄窗固定列、隐藏窗口托盘停服、意外退出及运行中保存重启。末轮 AppKit 宿主 SHA-256 3aef5957cf7056bd9e2da2e58ec6d6903f8e51056ea73d942eacac8b634bbd0b。更早两次调试宿主启动崩溃复测通过，根因未定。跨多轮上下文压缩，本轮在文件和行操作工作包后保存恢复点。清理重建缓存后 df -H 约 51 GB 可用，保留宿主与源码。下一次构建会重建依赖。

## 未闭合

- 默认迁移检查、架构 runtime 与 self-test、wire、Clippy、nsh check 已通过。目标检查 python3 scripts/check-migration.py --target module.tomcat --self-test 退出 1，缺 docs/v1/acceptance/module.tomcat.json。--plan 有 28 项基础检查，另需核对 interaction、files、panels、dependency、drawer、terminal、cache、wire 等条件。未用占位结果填报。
- tomcat.catalina-log 的 owner 为 LogView / LogProvider。原版 Log/setup.ts → Fn.ts:310 的 macOS 非 hosts 读取失败仅重试普通读取，仍失败显示空值。此前提问误将函数名当成提权行为，已更正。Rust 起点明确报错、禁用清空并在权限恢复后自动重读。保留其确认及身份保护，尚未将显示差异认定为用户签收。不要新增提权请求。
- 仍需处理旧选择与目录偏好、无有效行和登录 PATH、跨进程缓存、静态来源与缺 bin 包、Brew 升级和授权失败、连续保存失败重试、意外退出提示语义、组控异常及 Onboarding、站点自定义日志命名与证书切换、跨版本 MCP 和其余视觉边界。详见各行为 open。进度四帧来自共享控件夹具，真实下载另证。
- 已授权明确选定外部目录建立归属、回环 HTTPS 和本站最新实际日志。站点保存后预览 hosts，失败保留记录且不重启。真机仅预览关闭，写入结果用隔离写入器。未改系统 hosts、PATH、证书或系统服务。Homebrew 授权已执行，Tomcat 与新增 JDK 已卸载，五项获准依赖升级保留，不重复安卸。

## 唯一下一动作

先由主 Agent 收口 tomcat.catalina-log 的读失败展示差异。在相同原版提交核实普通读取失败后的空值行为与 Rust 起点保护边界，依据用户决定或适用强制条款落实来源并交独立后审。既有英文和中文拒读、恢复、轮转与清空断言不因恢复而重跑。只有行为变更后才针对受影响分支运行 `JAVA_HOME=$(/usr/libexec/java_home) python3 -B tests/ui/verify-tomcat-documents.py --distributions TOMCAT9 TOMCAT10 --locale zh-CN --screenshots-dir OUTPUT`。两目录为已校验的 9.0.120 与 10.1.63，见实机证据。
