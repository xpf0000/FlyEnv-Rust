# NOW · module.tomcat · COMPLETE — Tomcat macOS V1

仅 Tomcat。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3，代码及验收提交 0149d594a42727ae883eb194a8d399050f6b3aa2。其后只同步本页和全局状态。四份起点规则与任务文件未纳入提交。仅本地，未推送。环境为 macOS arm64、AppKit 开发宿主、Apache Tomcat 9.0.120 与 10.1.63、JDK 21 与 25。其他平台 NOT_RUN。

## 范围与结论

[独立前审](../reviews/tomcat-pre.md)冻结 CLOSED 0、DELTA 7（导航、发现、前台 JVM、Homebrew、配置、Catalina 日志、直接消费者）、NEW 3（静态包、数据目录、站点）。[行为清单](../migration/tomcat.json)逐条链接独立后审，10 项 VERIFIED，20 条双向断言和 [37 条目标场景](../acceptance/module.tomcat.json) 通过。六组不适用及理由随索引保留。[证据与重测依据](../evidence/macos/tomcat-gate.md)记录冻结宿主、最终 TSX 文件标识和各次验证范围。

- L1 实测双版本 JSP、WAR、Rewrite、回环 HTTPS 与 SNI、配置重启与失败恢复、目录归属、日志轮转与权限、静态包与 Homebrew 安卸、组控、托盘及 MCP。后审修复图标裁切、空态与多余菜单、站点开关文字、子域折叠、备注、快编重名与排序。末轮补测隔离 zsh 的 PATH 及别名。
- L2 复用九组有效组件探针，补 TerminalProviders。核对[七项原生面板影响](../evidence/macos/tomcat-native-impact.md)、[共享下载](../reviews/tomcat-download-impact.md)和[配方查询](../evidence/macos/tomcat-brew-impact.md)。新增六个 Tomcat 专属操作，保留 documentTarget。wire 82 个类型及 613 个模块方法，架构 runtime 和 self-test、nsh check、Clippy、默认迁移检查及 `python3 scripts/check-migration.py --target module.tomcat --self-test` 通过（43 项自检）。末次 ohmyrust audit 为 0 错误、217 警告。
- [用户决定及实测边界](../evidence/macos/tomcat.md)包括每套安装重新指定外部目录，旧文件保留，startup.sh 偏好和备注不转换。启动只核实归属与监听，意外退出只同步状态。站点日志只识别本站默认日期轮转和原版无日期文件，保留自定义配置。站点保存后预览 hosts，失败保留记录且跳过重启。实机未写系统 hosts、PATH、证书信任或系统服务。写入失败和配方升级使用隔离夹具。授权安装的 tomcat@10 与新增 openjdk 已卸载，glib、xorgproto、libx11、libxrender、harfbuzz 升级保留。
- 已知现象包括早期调试宿主启动崩溃，定向重试通过，原因未定。[Java 预设重开](../evidence/macos/tomcat-navigation.md)在进入 Tomcat 前已有 Fail，隐藏 Tomcat 仍出现。关闭后进入无新增提示。保存提示覆盖 web.xml 标签，关闭后可切换。共用另存面板默认名 apache-custom.conf。[站点排序](../evidence/macos/tomcat-site.md)实测三行，未量长表滚动距离。

## 唯一下一动作

本目标关闭，停止。没有自动开始的下一目标。
