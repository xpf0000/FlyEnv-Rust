# DNS Server · macOS

以 ../FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 src/render/components/DNS、src/fork/module/DNS/index.ts、src/shared/network.ts、siteRuntime、src/render/style/index.scss 390 起和原依赖 dns2、tangerine 为准。侧栏开关、托盘、服务页共用一个进程内服务所有者。无软件版本、安装、系统 DNS 写入或启动组扩展。

- DNS1 Module.ts、aside.vue、Index.vue。dnsServer 组顺序 15，dns2.svg，DNS Server，Service / Config File 两页，默认服务。侧栏图标 30，内边距 5，操作开关不导航。隐藏与运行态按原调用方判断。
- DNS2 service.vue、dns.ts。页面左右 18，顶部间隔 24，26px 的 DNS IP，运行中绿色。固定 bind 优先，多个地址可选，选项只影响显示及帮助；单地址为文本，帮助延时 800ms。卡片间距 30/20，头 13/12，启停、重启及清空，表头及行高 60，host、IP Address、TTL 三列，内存日志倒序只留 1000。
- DNS3 Config.vue、Conf。dns/dns.json 不存在时才按当前语言写初始内容和 dns.default.json。保留 resolveServer、resolveIP、bind 和未知字段。通用设置仅 bind，0.0.0.0 和本机地址，取消启用删除该键，更新防抖 500ms。文件冲突沿用公共修订检查。
- DNS4 启动先读 JSON，UDP 53 成功绑定才置运行中。模块持有 socket、查询任务和日志，重启先等停止成功，关停等待退出并释放端口；失败保留可恢复状态。仅销毁自身资源，绝不向宿主或端口占用者发信号。只在回环地址做实测。
- DNS5 规则合并 resolveIP、按分钟读取的 macOS hosts、即时站点名和别名。按 f328799d 和 network.ts 选择首选 IPv4，系统 hosts 回环映射与 FlyEnv 站点使用该地址。按 c2ca0e94 精确优先，通配符从完整名到最短后缀。修正原版误传通配符键为地址，删除站点后不保留旧映射。本地 TTL 60。上游依照 tangerine 的 HTTPS GET /dns-query?dns=…、A 记录、TTL、缓存与重试。失败空回答，成功逐个记录。
