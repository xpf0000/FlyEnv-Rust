# frpc 0.4.9 与 frps 0.3.1

原版 c39c72d，下列路径相对 plugins。7f60a15e 引入两个插件，26dc6d46 本地化客户端及共享流程，17206b68 改用宿主配置编辑器。只面向 macOS，测试只用临时目录、随机凭据、私有回环端口与自有进程。两个插件独立安装和回收。无真实远端、无系统开机项修改。

| 来源 | 迁移和验证 |
| --- | --- |
| frpc、frps 的 plugin.json 与 render/{Module.ts,aside.vue,Index.vue} | 官方包按 PH18 清单启用，networkTunnel 下 frps 76 和 frpc 77，托盘、分组、侧栏服务开关、版本检查。服务与版本在前，客户端追加代理、配置列表，再接两端共用的配置和日志。只显示 Static 和 GitHub Releases 链接。原版共享 ServiceManager、VersionManager、Conf、Log 卡及工具栏逐组件继承。 |
| frp-shared/service.ts 及两端 fork/index.ts | 只查模块自有 app/模块/三段版本/同名程序及新版受管布局，排序和定位，拒绝任意 bin。官方 fatedier/frp 稳定版本至少 0.52.0，darwin_arm64、darwin_amd64，API 100 项，严格核对资产名、URL、64 MiB、大小和有值的 SHA256，403/429 用 Atom 前十及 expanded_assets，允许部分成功。共享在途查询，同版本防并发，不串行阻塞不同版本，百分比发布前最多 99。临时目录只复制同名程序、0755、原子发布，保留现有下载缓存优化和取消、卸载身份重验、失败回收，绝不自行构建。 |
| frp-shared/files.ts、service.ts 的 launch、render/Logs.vue | 模块持有进程，受监督前台 -c 绝对配置路径，切配置仍可停，拒绝结束同名无关进程。早退保留当次诊断。普通页只显示模块.log，同时登记模块-start-error.log。插件停用、替换和退出先关准入再收下载、服务和临时文件。配置 0600，创建不覆盖，修改原子替换，禁止软链逃逸。 |
| frps/fork/{index,defaults}.ts、render/controller.ts | 按需合并首次创建，已有普通 frps.toml 不动。新建回环 7000 和 7500、24 字节 token 与 18 字节密码独立随机十六进制，admin、console 和禁色。合法 IP 和端口先探占用后释放，Go 模板交给真实程序。有稳定运行版本时在服务卡片头部工具栏左侧显示面板按钮，忙时防重。缺端口、无效地址分别反馈，通配映射回环、IPv6 方括号，证书和私钥同时存在才用 HTTPS，打开地址不得带凭据。 |
| frpc/fork/profiles.ts、config.ts、render/{ConfigList,Config}.vue | 串行化读改写，失败后继续。兼容旧 TOML 与 configs.json，验证状态顶层，按名排序、活动丢失优先 frpc.toml 再首项，无配置时按当前语言新建空 token 模板。只保留现有字符串备注。新增补扩展名、ASCII 规则、保留名、大小写防重、备注失败撤新文件。备注去两端空白、清除与无变化；切换、删除确认、至少一个、活动删除改首个、删除失败回滚状态并报告二次失败。列表编辑指定文件，离开重置。两端通用 Conf 使用 ini、toml，无常用、无加载默认。宿主保存备用文件也可能重启，旧修订拒绝，保留原始读取与冲突校验。 |
| frpc/fork/proxies.ts、render/Proxies.vue | 只编辑当前启动配置，写入重验目标。TCP/UDP 要远端端口，不允许域名。HTTP、HTTPS、tcpmux 必须有域名，去空白拒绝 URL，httpconnect，端口范围 1–65535，名称、IP 和证书成对校验。HTTPS 可选 https2http，IPv6 括号，选择证书和密钥含取消。只重写一个数组块，保留其他行、换行、未知字段、插件参数、hostHeaderRewrite，拒绝重名、歧义、未支持的插件改写和语义漂移，提供原文入口。 |
| frpc/render/controller.ts、frp-shared/renderer.ts | 列表加载各自合并，互斥写等待读完成，成功提示后仅对实际影响启动状态的变更重启，过渡中提示、失败保留落盘，最后只刷新相关列表并解锁。超时先读回，不重放已完成变更。证书选择、面板和私密调用防重复与迟到回写。 |
| frpc/tests/{config,profiles,lang}.test.ts | 七项现存断言覆盖引号注释和多行域名、IPv6 和证书路径、随机配置隔离、邻表及扩展字段、旧状态、并发失败后保留末项、双语校验和模板。追加真实两端启停、面板回环、变更重启、失败恢复、禁用卸载和原版同状态视觉核对。 |

未执行项目不作通过认定。对照独立提取及分项边界见 [前审](../reviews/frp-plugin-pre.md)。
