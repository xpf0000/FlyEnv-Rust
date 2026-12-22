# module.apache · macOS arm64 · c39c72dfa6bbfcd61c65fae29231b99460e8bc7c

独立 /root/review 先查原版再与主清单交换，核实 B/C/E 可实施。起点 df29e2b2，原版 master 干净，新版 main ahead 66，已有 Brew、Tools、词典样式及文档等未提交工作，Apache 无直接 diff。

- A DELTA Module.ts、aside.vue、Index.vue 的 30px 图标、webServer/1、组与 tray、首次 checkVersion 和五页。复用 lazyService，首次有效行回填，失败行不选。
- B NEW Index.vue 未传 hasStatic，VersionManager 默认 false，zip 仅 exe。保留 ApacheLounge，Brew httpd 和 Port apache 数字后缀、描述及 apachectl 存在判定。CatalogOperations 持有不可变来源和行目标，TerminalSessions 按 PTY id 跨页恢复、取消和退出刷新，失败不重做安装。只验隔离命令，系统包变更需授权。已扫描真实 httpd 优先，不能把 apachectl 脚本当成可监管的前台服务。
- C/E NEW Config.vue 五项与双日志。924d7d10 初始化 Timeout 120，缺项 UI 60。DocumentController 按 bin 保留草稿，修订冲突及失败不写，候选 -t 通过再原子保存，运行代次另行重启。沿用私有模板、高端口和按需模块，不能执行不受控 Include 或覆盖旧稿。原版 -V、MD5 主/默认与自定义指令兼容需单列。
- D DELTA #959 3b57f05c 仅本次退出信息、96a8f0bf 权限、#504 fa912968 日志，沿用 OwnedService 同实例回执和端口预检，终态按代次通知。缓存与占用反例见 apache-service.md，变更实际配置后补验服务。
- F/G 沿用 apache-host-sites.md 的 #700 站点身份、双日志、TLS/PHP，补查反代、模板、ba4cb5c2/03e31d89 MCP 和启动消费者。AI AH00072 禁止误杀其他监听者。Windows service、Linux envvars 和非 arm64 不在本轮。
