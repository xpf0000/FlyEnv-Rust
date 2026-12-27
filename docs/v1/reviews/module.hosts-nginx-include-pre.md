# module.hosts · macOS 旧 Nginx 主配置自动接入前审

独立 reviewer `/root/review`。先从固定原版按正式入口列 A1–A7，再与主清单和现场归因对账。**允许进入限定实现**。本次仅补可确定来源的历史工厂主配置识别和同类默认恢复，不签后审，不重开其他目标。

## 起点和实际需求

- 继承[站点原计划](module.hosts-pre.md)首次起点 `793c0b0c920765683e463c1531a9408cc0525482`、[主界面](module.hosts-main-pre.md)和[四引擎](module.hosts-vhost-pre.md)已定范围。固定原版 `../FlyEnv` 为 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，工作区干净。Rust 起点 `42860e25c7cde910e2bc54b6238a401fa6054d66`。不增加重复 PARITY 计划。
- `/tmp/flyenv-auto-include.5auAZ4hG/start` SHA-256 为 `34e577879acb9d04cc7d13fc9d793ff351e3e3b7aa005a956f8de63afd88ce39`，`start.diff` 为 `a4fb5191872d5da8baab3aa3c33cee8424357c80aa7043f415c072221f2b124c`。原有 109 处跟踪修改及两项未跟踪文件单独保留。工作区已有迁移规则、协议、共享组件、站点加载态和其他模块修改不算本轮新增。
- 用户在登记后收到要求在 http 块添加 `include flyenv-sites.conf;` 的提示和 Apply to Nginx 按钮，询问原版为何无需手动配置。需要验证可识别的原版主配置能够自动加载登记。上轮用户允许**单站文档**自由手写，不构成覆盖自定义**主配置**或重新启用用户已关闭的引入项的权限。
- 主清单报告现场使用 ServerPaths::for_profile，原版默认副本是旧包替换路径后的正文，主文件为其 Electron 启动变体。此处据主窗口的归因指定隔离复现输入。独立核对了仓库历史、本轮起点和包内原始字节，未读取个人配置，未执行编译、界面或服务。

## 正向调用、历史和对应边界

**A1 · Nginx 缺文件与已有文件。** 原版 src/main/utils/ServerPath.ts 的 MakeServerDir 在非 Windows 调 SetupNginxConfig。NginxConf.ts:8–39 仅当 common/conf/nginx.conf 缺失才异步解包，按 NginxDir 和 BaseDir 下 vhost/nginx 替换两个占位符，写主文件和 .default。固定包行 67 在 http 内已有通配 include。60086a95 延迟导入，失败捕获没有新增用户补写步骤。fork/module/Nginx/index.ts:87–120、225–275 的 macOS 启动修正临时目录等，Windows 的 #initConfig 不适用。_fixConf 只在缺临时路径时实际写回，不能推定每次启动都重置用户选择。2a2442e2 已有五个临时路径和启动准备。

按 git 对象直接读取 zip 的 common/conf/nginx.conf，以下为正文 SHA-256。

| 原版提交与包 | 正文字节及摘要 | 差异 |
| --- | --- | --- |
| 6427e638 的 static/zip/nginx-common.zip，ade8411f 的 static/zip/macOS/nginx-common.zip | 1460，`9184fbd202ba5038af337086e32de58dac232d8d7fe8d8fe35532c80a1101374` | keepalive_timeout 65，通配 include 在行 65 |
| 924d7d10 及 c39c72df 的 macOS 同路径 | 1493，`c136a749edb71e018b8eb7629a81f7c508bbac5f8453228932335eea646b41c1` | 改为 120，新增 client_max_body_size 200m 和空行，其余相同 |

**A2 · 另三种主配置。** Apache/index.ts:62–103、224–234、347 按 md5(bin) 生成缺失配置和副本，附 IncludeOptional。已有配置可修 SRVROOT 和监听，未见普遍重插 IncludeOptional。Caddy/index.ts:40–107 先修站点缺件，缺 Caddyfile 时才由模板写 import 与副本。FrankenPHP/index.ts:73–124 取各语言模板并替换独立目录。Rust Apache runtime.rs:198–246 在受管运行文本拼入站点，Caddy runtime.rs:191–205 区分旧 Native 隐式接入与显式 import，FrankenPHP 复用。三者无该 Nginx 报错。沿用真实请求对照，不能因此增加强制写入。

**A3 · 先登记后应用。** 原版 fork/module/Host/index.ts 的 handleHost 在许可、同名同端口等校验后处理站点。新增生成 Caddy、FrankenPHP、Nginx、Apache，普通编辑 Apache、Nginx、Caddy、FrankenPHP，删除清理对应文件，再保存登记。render/util/Host.ts:13–29、54–81 成功回调先触发 reloadWebServer，再更新列表、触发 hosts 写入和成功提示。登记失败不按成功处理。原版未等待各服务完成，用户未要求吞掉 Rust 已能报告的运行失败。

**A4 · 服务选择。** render/util/Service.ts 依次向运行且无任务的 Apache、Nginx、Caddy、Tomcat 请求重启。只有未请求重启且新增后数组恰一项才按 Caddy、Nginx、Apache 安装优先级启动一种，再按数字版本启动匹配 PHP。045c01f7 对首站判断及匹配 PHP 有实际变更。编辑、删除和 Vhost.vue 手工保存不触发此首站选择。Rust 保留现有四 Web owner、已运行实例、Tomcat 直接联动和首站保护。自动接入不意味着启动所有服务或跨服务抢占。

## 反向核查和交换处置

**A5 · 实际提示与旧包漏判。** 起点 crates/modules/nginx/src/sites.rs:70–130 的 prepare_sites 在 Apply 遇非空受管内容、无已识别引用且不能自动升级时返回 siteInclude。Start 和 Check 在同类情况下可跳过站点。src/modules/Hosts/Module.tsx:205–244 的 applyError 会触发恢复询问且阻止首站，Page.tsx:203–211 条件展示重试。不能以去掉提示、仅改文字或假报 staged 代替真实生效。Rust files.rs 的新根已有原版通配 include，但原版目录与此处私有生成的 flyenv-sites.conf 不是同一个内容来源。保留原通配符、受管旁件及既有端口检查。

**A6 · 最小 ADAPT。** 只扩展 prepare.rs 的完整工厂候选。按当前受管根精确实例化上表两份正文，另核未启动、原版 _fixConf 的当前账号行、删除 #user 行及五个 temp_path 的确切输出，以及已有 Native 启动准备所产生的确切形式。不得按两条特征指令、任意用户名、任意路径或去空白近似匹配。原始 user root owner 仅作为历史输入，不新增 root 运行或权限。延续主文件原字节、修订、根、私有文件及同名检查。仅在原有受管引用仍启用时允许可确认的对应恢复稿带回一份引用。module.rs 的 default_text 读取会解码，须区分原始字节和解码后文本，尤其 BOM。恢复预览不写主文件和默认副本，手改副本不自动追加。

**A7 · 保护与范围。** a0e87215 引入私有 Nginx 站点应用，见[旧后审](host-sites-post.md)及[主配置前审](module.nginx-pre.md)。crates/application/tests/host_sites.rs:163–186、372–397 已明确拒绝 BOM、同名链接和主动删除引用，:1244–1288 验带引号的有效引用与默认恢复。caddy_mcp.rs:296–312 明确移除 import 后不得继续监听。保留这些反例、真实失败重试和已成功部分。当前按行识别不等同于完整配置解析，注释、嵌套、同行、多行、重复或其他路径都不能作为扩大工厂匹配或重复插入的依据。不修改已有用户策略、通用语法解析、生命周期、其他引擎策略、Helper 或 UI。

## 后审判据

1. 从两种真实历史包建立独立夹具，尤其以旧默认副本及 Electron 已启动主文件复现起点正式站点入口错误。记录登记已保留、原有监听、是否生成旁件和失败 UI。修复后同一输入应无补写提示、无失败重试，引用只一份，原通配、旧参数及默认副本不变。逐项区分原版未启动、Electron、Native 派生和新根。样本不能只由被测识别函数生成。
2. 首站无已运行引擎、已有 Nginx 运行中新增分别验证。以实际 Host 请求区分原监听、目标站和邻站，核对更新、删除、末站、重复应用、重新打开及停止。单验配置字符串、语法或站点列表不能证明服务载入。恢复默认先查预览无写入，再保存、启动并请求。验证 Apply、启动准备及检查的真实消费路径，没有额外启动或权限。
3. 主文件 BOM、手改一字、错误目录或账号、已有旁件且用户删除引用、外部同名链接、过期修订、只读失败与恢复保持原边界。错误可见，可恢复项能重试，失败不误报成功且不遗留阻止重试的半份文件。默认副本缺失或定制仍按旧入口处理。
4. 核对 Apache、Caddy、FrankenPHP 的既有真实站点对照及受管进程释放，明确复用证据和新实测。核查实际 diff、起点保护和失败记录后另行决定签结。无关工作包、正式签名分发与其他平台不在此审查中。
