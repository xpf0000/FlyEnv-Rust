# NOW · module.tomcat · macOS arm64 · BUDGET_LIMITED

仅 Tomcat。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 起点 75bc79e825d7acd012b64262f401c29daf0287f3，代码 043082b443b4ebbdd58c55cfd2ef6242616393f6。保留原有规则、任务书和未跟踪双向任务文件。未推送。其他平台 NOT_RUN。

## 当前阶段

独立[前审](../reviews/tomcat-pre.md)固定 10 条，[增量后审](../reviews/tomcat-post.md)未签结。CLOSED 0。DELTA 7 条为 navigation、discovery、installed-foreground-jvm、brew、config、catalina-log、consumers。NEW 3 条为 static、base、site。[行为清单](../migration/tomcat.json)登记 20 项范围有限的正反向实测通过，完整行为 VERIFIED 0/10。原服务实测和九组共享探针仅复用已覆盖部分。未将批准的局部差异扩大到整条行为。10 项来源仍未完整核定。

[实机证据](../evidence/macos/tomcat.md)含运行命令、重测触发及冻结标识。第 11 轮宿主 SHA-256 0c4a77d0c04e2fe2e21a0641939492c2eafc4d394de5104cf5c6d5b8c57e8f03，站点 7 段、启动组和侧栏 10 段。其后只改受管日志目录属性和二维码导出路径，单元与真实站点集成已补验，最终保存面板和目标冻结未验。调试宿主有两次启动崩溃，独立复测通过但根因未定。未复用作废的热重载窗口。

## 未闭合

- 目标命令 python3 scripts/check-migration.py --target module.tomcat --self-test 退出 1，缺 docs/v1/acceptance/module.tomcat.json。默认检查通过。--plan 显示 28 项基础检查，另需按入口核对 interaction、files、panels、dependency、drawer、terminal、cache、wire 等条件。不得将部分实测作为整组签收。
- 静态缓存名和损坏回退、真实下载取消、Brew 升级与授权失败、扫描失败行和冷热性能、旧目录偏好、配置冲突与面板、日志轮转清空、组切换失败、托盘、Onboarding、中英和窄宽主题均有缺口。逐项见清单 open 和后审。
- 目录归属和回环高端口保护保留。站点保存后预览 hosts，仅同步成功再重启。真机仅验预览关闭，失败、警告和成功用隔离写入器。未获真实 hosts 写入授权。Homebrew 本次授权已执行，不应重复。访问日志按 ID 隔离并读取最新日期文件，原版无日期路径的差异未签收。手写 prefix、suffix 可能不匹配。原版缺 projectPort 的链接仍不可用。二维码 PNG 建议文件名与原版不同。
- 上下文已多轮压缩，磁盘剩约 420 MiB，未再扩大构建或清理范围。为释放空间曾清理 15 个可重建 Cargo 测试二进制，后续另清理本轮 5 个过期或已跑完的测试二进制。未修改用户源文件、系统 hosts、系统 PATH、系统证书或系统服务。

## 唯一下一动作

tomcat.site，owner 为 Tomcat 站点行和原生保存面板。恢复构建空间后先在隔离 AppKit 窗口补验并解决二维码保存建议名，核对取消、目标 PNG 及源文件保护。以 tests/ui/verify-tomcat-sites.py 的 url-qr-image 为进入点，按 verify-tomcat-picker.py 限定测试 PID 和临时根。运行 JAVA_HOME=$(/usr/libexec/java_home) python3 tests/ui/verify-tomcat-sites.py --distribution TOMCAT10 --screenshots-dir OUTPUT，TOMCAT10 为校验过的 10.1.63 解包目录。延续当前基线，只补受影响的断言。
