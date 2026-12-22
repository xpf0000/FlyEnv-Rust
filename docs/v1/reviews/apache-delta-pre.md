# module.apache · macOS arm64 · c39c72dfa6bbfcd61c65fae29231b99460e8bc7c

独立 /root/review 先查原版再与主清单交换，核实 B/C/E 可实施。起点 df29e2b2，原版 master 干净，新版 main ahead 66，已有 Brew、Tools、词典样式及文档等未提交工作，Apache 无直接 diff。

- A DELTA Module.ts、aside.vue、Index.vue 的 30px 图标、webServer/1、组与 tray、首次 checkVersion 和五页。复用 lazyService，首次有效行回填，失败行不选。
- B NEW Index.vue 未传 hasStatic，VersionManager 默认 false，zip 仅 exe。保留 ApacheLounge，Brew httpd 和 Port apache 数字后缀、描述及 apachectl 存在判定。CatalogOperations 持有不可变来源和行目标，TerminalSessions 按 PTY id 跨页恢复、取消和退出刷新，失败不重做安装。只验隔离命令，系统包变更需授权。已扫描真实 httpd 优先，不能把 apachectl 脚本当成可监管的前台服务。
- C/E NEW Config.vue 五项与双日志。924d7d10 初始化 Timeout 120，缺项 UI 60。DocumentController 按 bin 保留草稿，修订冲突及失败不写，候选 -t 通过再原子保存，运行代次另行重启。沿用私有模板、高端口和按需模块，不能执行不受控 Include 或覆盖旧稿。原版 -V、MD5 主/默认与自定义指令兼容需单列。
- D DELTA #959 3b57f05c 仅本次退出信息、96a8f0bf 权限、#504 fa912968 日志，沿用 OwnedService 同实例回执和端口预检，终态按代次通知。缓存与占用反例见 apache-service.md，变更实际配置后补验服务。
- F/G 沿用 apache-host-sites.md 的 #700 站点身份、双日志、TLS/PHP，补查反代、模板、ba4cb5c2/03e31d89 MCP 和启动消费者。AI AH00072 禁止误杀其他监听者。Windows service、Linux envvars 和非 arm64 不在本轮。

## 增量核实

独立 /root/review 核实 apache.foreground-service、apache.entry、apache.packages、apache.config、apache.logs、apache.proxy、apache.consumers。Host.ts a46ac8a3 按数组顺序生成 ProxyPass 与 ProxyPassReverse。原版首个模板匹配仅覆盖一个 vhost，适配为 HTTP/HTTPS vhost 都生成，按需加载 proxy_http 和 headers，清除伪造 XFF 并保留 Host，HTTPS 上游验链。限绝对路径及无凭据 HTTP(S) 地址。错误在渲染或检查阶段失败，站点保存与运行配置应用沿用分步重试。

旧主配置与默认副本通过选择器显式导入，拒绝块错配、续行、重复根设置。确认显示实际合并值，只取五项，保留当前 Listen 和 LogLevel，不载入 Include、模块或旧路径。异步回调核对版本、文档会话和输入变化。旧 API 不带 expectedId 仍兼容，正常日志页传物理身份，改名轮转拒绝错误对象。同 inode 续写不换代。

#959 追加前审由 /root/review 确认。scripts/service-start-diagnostics-test.ts 要求静默失败仍有退出状态、本次多字节错误恰一次、无历史内容。复用文件身份验证，在 start_group 前取偏移，同一描述符取尾，读取失败不覆盖原错误。共享输出日志不声称仅含 stderr。

## 2026-12-23 默认文件纠偏

独立 /root/review 从 c39c72df 的 Apache/Config.vue、Conf/setup.ts、Apache/index.ts #resetConf 查明 Unix 按 bin 生成主文件与 .default.conf，来源为 -V 指向的安装配置，恢复只改编辑器。fecb9e1f 仅返回常量，实窗数据根只有一份 .conf。ADAPT 由 Apache provider 在 files 锁内核实选中版本并补齐缺失文件，不拿用户稿生成默认。以私有路径、按需模块、受管站点和高端口替代外部指令。默认读取失败不能覆盖主文件，显式保存仍须校验修订和 -t。

## 用户要求按原版完整处理默认文件

起点 acc0ffc4。独立 /root/review 核对 c39c72df 的 main/utils/NginxConf.ts、Conf/setup.ts、Apache/Config.vue、Apache/index.ts。建目录不建档，未启动时显示原版只读缺失文案。首次 _startServer → #resetConf 由 bin -V 取得 SERVER_CONFIG_FILE，相对 version.path，复制全文并定点改写，md5(bin) 双文件写完才处理监听。924d7d10 加 Timeout 120。已有主通常不补副本，Define SRVROOT 分支重写两份。Apache 文件锁负责初始化与修订，原安装文件只读。单独比对原版写出字节，运行仍隔离，外部 Include 不进入受管进程。
