# Apache 独立后审

审查者 /root/review，基线 c39c72df，增量 319b3221、aaed41f8、6dbbdd86。审查结论为这些代码未见未解决的高风险问题，整个目标仍未满足关闭条件。[实测与复现](../evidence/macos/apache-delta/README.md)

- apache.entry A1/A2/A3。原版与新版 800 英浅界面实际检查，保留字体阴影与检查入口差异，图标实绘由 54 调到 32 像素。顶层失败、意外退出与偏好路径见脚本。原版夹具只包含 Apache 一项。
- apache.packages B1/B2。初次版本夹具未匹配本机。补拍后 Brew 与 Port 行值、动作一致，索引过期提示只属于本机。PTY 实际连接，系统包变更仍未实测。
- apache.foreground-service S1/S2、apache.consumers M1/M2。双 httpd 进程、HTTP 与资源释放，MCP 单实例成功更新选择，组指定版本不改选择。Neo4j 类型错误仍在，不应记全绿。
- apache.proxy H1。首版检查 Host 子串可能误中 X-Forwarded-Host，修正并添加伪造地址后双引擎通过。HTTPS 上游只覆盖生成逻辑。
- apache.config C1/C2/C3。两版本文档分离，确认前后 bin、会话、草稿和公共控制器有效性检查。白名单导入与完整旧配置有差异。后审时系统选择器实测未齐。
- apache.logs E1。真实文件尾、追加、截断、rename 与新旧 API、兄弟文件均有反例，确认清空正确分流。后审时尚无实际清空对话框证据。

独立 /root/review 在 6dbbdd86 后补核 E2。两种日志实窗读取、手动刷新、轮转、取消和清空行为通过。Finder 未包括。commands 核实登录 shell 与别名命中。1bdcc116 后核实 #959 启动日志与三个子进程的缓存计数，退出状态按 supervisor 的 shell wait 适配，143 不是唯一的信号凭证。未发现高风险遗留。

/root/review 最后核对 1bdcc116 的 transition 延时实窗及真实 MacPorts 进出。服务工作包可关闭。真实服务、安装前后列表与取消通过，但 installed/removed 分属不同会话，两次 App 动作都是取消，无法替代应用内真实包变更和终端回连。版本工作包保持开放。

2026-12-23 独立 /root/review 复核默认文件 diff、真实双版本、损坏和符号链接、恢复截图，未见阻塞缺陷。指出热重建与旧 Clippy 路径，纠正后分别通过。续行改为先合并逻辑行，重复受管分隔符拒绝，新增单测。见[默认文件证据](../evidence/macos/apache-delta/README.md)。

独立 /root/review 核实 c39c72df 的 #resetConf 实际首建片段与两套 macOS 主文件及默认副本逐字节一致，启动前只读、读盘恢复与显式保存通过。其后修复两项兼容风险，SHA-256 历史用户改稿只带入缺失主文件，不替代安装来源的默认文件，安装版原有全局 Timeout 在私有服务中按末项取值。对应回归见[全文初始化](../evidence/macos/apache-delta/README.md)。
