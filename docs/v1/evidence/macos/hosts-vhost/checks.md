# 站点 vhost 增量双向实测

使用本地提交 `9eee6cd816ded9fbf6f2a2483bb90d5676318672`。V01–V09 见[复现与结果](README.md)。原站点[行为记录](../hosts-main/behaviors.md)及[界面和系统记录](../hosts-main/checks.md)按未变化的范围复用，原修订号保留。

## 本次替换的专项证据

config.persist H08-template-revision 9eee6cd816ded9fbf6f2a2483bb90d5676318672 V01、V03、V06 模板全文保存、重开、新登记取新内容。原登记未被改写。单行旧模板原字节重开，替换文件或旧修订不能覆盖现文，模板读取错误可在原页重试。

config.effective H08-vhost-response 9eee6cd816ded9fbf6f2a2483bb90d5676318672 V02、V05、V06 四引擎按行编辑完整文档。分别更改监听与自定义响应，HTTP 和 HTTPS 均实测。错误文档可回读和修复，重新建立 AppContext 后四个 /hand 仍返回各自标识。

files.write H01-backup-files 9eee6cd816ded9fbf6f2a2483bb90d5676318672 V03、V07 同名异端口与独立 ID 的旧片段各自进入整份文件。再次导出保留旧档、最新文档及正确的域名旁件。重新导入不执行两份外来全文，源文件与原登记未被覆盖。

files.collision H01-import-snapshot 9eee6cd816ded9fbf6f2a2483bb90d5676318672 V03、V07 同 ID 孤立文件在预览前或预览与确认之间出现时均未被外来备份接管。外改、替换身份和软链接拒绝写入，旧版归档及新快照都只作为数据。

batch.mixed H01-batch-companions 9eee6cd816ded9fbf6f2a2483bb90d5676318672 V07 备份中 11 与 12 同名、13 独立。首轮仅生成第三个旁件、跳过两个有歧义的名称。重导时保留已修改旁件。三条记录均按 ID 读回各自的 index，未覆盖任何源文件。

## 完整文档与反例

PARITY module.hosts hosts.nginx-sites hosts.nginx-sites.forward 9eee6cd816ded9fbf6f2a2483bb90d5676318672 原版 HTTP、SSL 模板和三种生成结果逐字节一致。真实窗口保存专属 index，目标 HTTPS 返回自定义首页，同根相邻站保留旧首页。PHP-FPM 版本与文件中被选中的 include 一致。

PARITY module.hosts hosts.nginx-sites hosts.nginx-sites.reverse 9eee6cd816ded9fbf6f2a2483bb90d5676318672 同一文件改监听和根反代后，请求命中本地上游。非法指令先落盘并收到引擎错误，恢复配置、重新扫描和重启后 /hand 仍返回 nginx。登记仅大小写冲突时未读取或覆盖歧义文件。

PARITY module.hosts hosts.apache-sites hosts.apache-sites.forward 9eee6cd816ded9fbf6f2a2483bb90d5676318672 两份原版模板和三种登记生成逐字节一致。正式窗口修改 DirectoryIndex 后，只有对应 ID 的 HTTPS 首页改变。两种 PHP 小版本分别提供 FPM 响应，访问日志含真实 GET。

PARITY module.hosts hosts.apache-sites hosts.apache-sites.reverse 9eee6cd816ded9fbf6f2a2483bb90d5676318672 改监听并新增 Alias 后 HTTP 与 HTTPS 都返回 apache。保存错误配置能报告实际失败，修复后重开服务仍有自定义响应。旧登记未启用额外的 .htaccess 权限。

PARITY module.hosts hosts.caddy-family-http hosts.caddy-family-http.forward 9eee6cd816ded9fbf6f2a2483bb90d5676318672 核对两种 HTTP 原模板及新建样本。正式窗口分别修改 encode 并用响应验证。真实上游在添加、改名及切换后依次返回 first、first、second，清空后返回 404。

PARITY module.hosts hosts.caddy-family-http hosts.caddy-family-http.reverse 9eee6cd816ded9fbf6f2a2483bb90d5676318672 无登记端口的旧行可改为自定高端口。重复保存不会叠加规则，手写反代、额外域名、注释与不完整标记隔离。两个运行实例都可改端口、报告无效指令和恢复后重启。

PARITY module.hosts hosts.caddy-family-https hosts.caddy-family-https.forward 9eee6cd816ded9fbf6f2a2483bb90d5676318672 原版样本两引擎新建各含两段代理，普通编辑后各余一段。新版样本各有两段，实测 TLS 请求在改名、换上游和重复保存后均取得预期响应，旧上游计数不变。

PARITY module.hosts hosts.caddy-family-https hosts.caddy-family-https.reverse 9eee6cd816ded9fbf6f2a2483bb90d5676318672 分别故意删去 HTTPS 代理块，先观察 HTTP 为 first 且 HTTPS 为 404，再普通编辑，两个实例均恢复 HTTPS。移除登记规则时两个协议都回到 404，重开后仍为 404，未改系统信任。
