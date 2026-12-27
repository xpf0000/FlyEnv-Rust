# 站点虚拟主机 · 四种引擎

## 本次范围

在 macOS arm64 的站点模块内核对 Nginx、Apache、Caddy 和 FrankenPHP。原版基线 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，本次从 `98beb1cd7fd5fdffeb1e383da76070e2bd1dcbfb` 继续，原工作包起点及前审保留。只调整站点文档、模板、直接读取文档的引擎和必要的公共编辑器能力。未改 Helper、DNS、系统 hosts、全局设置与其他模块的产品入口。

[增量前审](../reviews/module.hosts-vhost-pre.md)与[独立后审](../reviews/module.hosts-vhost-post.md)按正式调用链核对。[证据和复现](../evidence/macos/hosts-vhost/README.md)包含原版固定样本、同状态画面、故障反例、真实响应与补验原因。[验收索引](../acceptance/module.hosts.json)保留原业务编号。

## 原版和当前入口

| 场景 | 原版源码 | 新版去向和可观察结果 |
| --- | --- | --- |
| 站点行菜单 | `src/render/components/Host/ListTable.vue`、`Vhost.vue` | `SiteRows.tsx` 和 `SiteVhost.tsx`。按安装与显示状态列 Nginx、Caddy、Apache、FrankenPHP。四个入口各指向该行 ID 的整份文件。 |
| 单站抽屉 | `Host/Vhost.vue`、`src/render/util/Editor.ts` | 右侧 75% 宽度。关闭图标和通用标题在 55 点顶栏。INI 高亮、不自动折行、行号和概览。60 点底栏只保留相连的定位和保存按钮。支持未改内容保存及 Cmd+S。遮罩不关闭，退出释放快捷键。沿用未保存关闭确认与读失败重试。 |
| 更多中的模板 | `Host/VhostTmpl/edit.vue`、`src/fork/module/Host/Host.ts` | 原有 Nginx、Apache 和 Caddy 各 HTTP、SSL 两项，模板可恢复原版全文。FrankenPHP 使用独立模板来源，单站可编辑。 |
| 生成与更新 | `src/fork/module/{Nginx,Apache,Caddy,FrankenPHP}/Host.ts`、`Host/index.ts` | `store/vhost/{templates,render,edit,proxy,batch}.rs`。8 份原模板、注释和占位符。建站及 park 生成四份配置和重写文件。普通修改只换登记字段所对应的旧值。SSL 状态切换或 Nginx、Apache、FrankenPHP 缺件时重建，只有 Caddy 缺失时单独补齐。 |
| 标识与文件 | `Host/vhostName.ts` 及 #700 | 文件按登记 ID 分开，同名域名可使用不同端口。索引、保存、Finder、服务应用及删除使用同一归属。保留登记修订、文件路径、版本和文件身份检查。 |
| 应用 | 原版单站保存和服务重载 | `hosts.ext.saveSiteVhost` 先保存，再走受管 Web 服务应用。未启动的服务保留配置，运行中由真实引擎校验。失败时保留可修复的原文，反馈实际应用错误，原有服务恢复机制仍生效。模板保存不主动重载。 |

## 两项用户决定

用户指定四个引擎与原版对齐，并明确手工保存“完全对齐原版, 不需要保护的阻止.”。保存入口接受完整配置，允许自行设置监听、站点目录、证书、处理器和脚本。旧的指令白名单只服务于旧片段和备份识别。服务本身仍按启动用户权限运行，受管实例的探活、日志归属和 TLS 凭据处理仍由各自服务负责。手写配置可改变访问范围和服务行为，只应使用可信内容。保存成功和实际应用成功分开报告。

用户另指定修复 Caddy 和 FrankenPHP 的普通编辑缺陷。原版新建逐段生成，更新对整份文件匹配代理标记，移除后只在第一次出现服务指令处插入。固定原版两协议样本在普通编辑后都只剩一个代理区。新版在各自所属的站点块中查找 `#PWS-REVERSE-PROXY-BEGIN#` 和 `#PWS-REVERSE-PROXY-END#`，按段替换、补齐或移除。重复保存保持稳定。缺少整个托管块时可补回。只有一端标记残留时保留该段原文，避免吞掉另一协议及手写内容。登记字段改名不能改掉注释、手写上游地址或其他站点。Nginx、Apache 保持各自原版插入点。

## 归属、兼容与失败

- 数据目录下的 `hosts/VhostTemplate/<engine>[SSL].vhost` 和 `hosts/vhost/<engine>/<id>.conf` 分别保存模板及完整站点文档。Nginx 的生成路径为 `hosts/vhost/rewrite/<id>.conf`。外部通配符导入路径和已有重写交换文件保持独立。仅查看已有目标不补写旁件。缺失目标首次打开会补缺，同站手写文件保持不变。
- 旧版 Rust 的 `hosts/vhost/managed/<engine>/<id>.conf`、`flyenvVhost` 保存过短片段。迁入时保留合法的 index、DirectoryIndex 或 encode，原片段不覆盖。模板读取、保存、重开和定位按原字节，旧单行语法只在生成时展开。未实体化的旧登记在运行时按内置模板和原快照解析，后改的模板不会悄悄改动这些站点。旧登记缺失 Apache 文档时沿用 Options None 和 AllowOverride None，以免普通导入或读取启用项目中的 .htaccess 和符号链接。正式新建和显式重建按原版模板生成。
- 两个 ID 仅大小写不同时，macOS 不共用文件。保留登记的独立编辑，虚拟主机编辑器报告冲突，运行与备份避开有歧义的文件。导入预览和确认均检查遗留同 ID 文件。备份附件仍仅 Nginx、Apache 和重写三类。旧归档与当前文件并存时，用 `flyenvArchivedVhost` 保留旧档，`flyenvSavedVhost` 保存最新版本，按 ID 固定在 JSON，附件选最新版本。外来完整配置只归档，不能按手写授权自动执行。
- 站点写操作沿用原互斥锁。登记批量写入后任一文件或 host.json 失败，逆向回滚本批仍匹配修订的文件，保留并发外改。文件落盘后引擎拒绝的内容可以重开修正。服务重载、回退、退出及进程回收由对应服务持有。
- 运行时适配限于既有受管环境。本次验收使用回环高端口、受管日志、PHP-FPM 实际套接字和 TLS 快照。后续 macOS Nginx 默认 80、443 已[按用户确认改为 IPv4 通配监听](../evidence/macos/hosts-nginx-include/README.md)。保留默认脚本源码防护。Apache 补足原配置使用的 combined 日志格式及已安装模块。Nginx 根代理存在时不重复添加默认 `location /`。缺少登记端口时按完整站点头识别停用段，手工指定的端口仍可生效。
- 公共编辑器的底栏、整文档高亮和未改内容保存由站点显式启用。日志逐行及其他配置页面的默认行为沿用原契约。无新增桥接方法、外部依赖、服务授权或额外运行时网络请求。

## 当前验收结论

冻结生产提交 `39f92ae6`，测试提交 `d3f6bf4b` 和 `9eee6cd8`。最终实窗使用四个独立引擎。Caddy 和 FrankenPHP 的 HTTP 端口是 50455、50456，HTTPS 端口是 50547、50548。Nginx 用 50654 至 50656，Apache 用 50657 和 50658。保存、实际访问及关闭后监听回收均已核实。真实服务路径和[独立后审](../reviews/module.hosts-vhost-post.md)使用相同的产品代码。

`python3 -B scripts/check-migration.py --target module.hosts --self-test` 通过，含 53 个门禁自测。9 个行为和 39 条断言已核对。未改其他模块的签署，默认全仓迁移检查仍在 `module.apache/apache.foreground-service` 处停止。FrankenPHP 1.12.2 的进程异常、原生控件差异及未验平台见[实测 V05、V09](../evidence/macos/hosts-vhost/README.md)。结论仅覆盖本机 macOS arm64 站点。
