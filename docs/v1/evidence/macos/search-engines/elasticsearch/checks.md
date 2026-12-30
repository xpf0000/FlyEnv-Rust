# Elasticsearch 验收记录

macOS arm64 · 原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c · 新版起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加工作区变更。

## 复现

[数据目录、变量与共享命令](../README.md) · [正反向结论](parity.md)

```sh
python3 -B tests/ui/verify-search-engines.py --module elasticsearch --full --interactions --screenshots-dir "$OUT"
python3 -B tests/ui/verify-elasticsearch.py --elasticsearch "$ES_NEW" "$ES_OLD" --screenshots-dir "$OUT"
```

[原版整窗](original.png) · [新版整窗](native.png)。2× 像素框 [40,290,82,80] 中实际墨迹为 16.5 × 18 → 17 × 18 点，横坐标一致。图中首行从 y=143 到 188，折叠暗色图从 199 到 244。原版使用 Aside/Index.vue 的四个工具、组标题、模块自身 aside 和底部设置模板。正式分组另测。运行态另见 [Vue](original-running.png) 与 [NSH](native-running.png) 同尺寸整窗，NSH 运行真实发行版。

## 结果

- `elasticsearch.core.entry`　从搜索引擎点击 Elasticsearch，无选中项先显示版本源，进入服务后控制目标和配置回读对应同一程序。发行启动器前台存活五秒，8.19.27 两次启动的 JVM 为 92926 和 93255，9.6.0 为 93624 和 94268。两个 TLS 端口停止后释放，重开可读各自索引。首次安装后配置页和磁盘 app/elasticsearch/v8.19.27/config/elasticsearch.yml 均读到 Elasticsearch Configuration，没有新增错误。
- `elasticsearch.core.failure`　损坏的 JDK 和非法归属不能成为可启动的发行版。真实开发节点候选失败后保留已写入的索引。
- `elasticsearch.core.scope`　固定原版 c39c72df 与起点 a8715b64 加已有改动，隔离配置与应用根。Elasticsearch 的侧栏和共享服务表经过实窗，真实服务为 9.6.0 和 8.19.27。页面截图用可重复的程序探测夹具。
- `elasticsearch.ui.frame`　1200、800、1480 点对照原版同状态整窗，覆盖英文浅色与中文深浅。侧栏 280 / 45 点。首行 y=143 / 198，深色各加 1。开关 40×32，同行点击区分离。本页另附两张原始 2× 服务截图，度量见本目录。
- `elasticsearch.ui.controls`　双行和空表实窗，版本文字禁用，目录取消、备注编辑、移出后刷新和重开清除均已检查。路径菜单与右侧独立开关各自可用。
- `elasticsearch.ui.extras`　六页，三个单独的源码顶签，没有常用、默认、服务网页或 Homebrew。更多只有环境变量、别名，行后没有额外服务按钮区。裁切路径立即显示完整内容，探测失败时同时保留红色路径、依赖提示与独立备注。延迟说明在第三行向下、第四行向上。在 Finder 对照实际安装目录，选择未变。菜单顺序相同，未验证行不能写 PATH 或别名。启动组按保存的策略处理版本失败，中文实测含旧 ZincSearch 成员。
- `elasticsearch.interaction.nested`　进入更多菜单和别名新增，取消后回到列表。行备注编辑、Escape、重开和清空，用保存后的行文本核对。
- `elasticsearch.files.write`　从 elasticsearch.yml 编辑草稿，同目录与 Runtime-Export 下的 apache-custom.yml 均读回完整文本，导入源和原配置在另存后未变。
- `elasticsearch.files.collision`　在现有 apache-custom.yml 上先取消替换，保留 existing=old。再次确认替换后得到更新草稿，最后明确保存才改动 elasticsearch.yml。
- `elasticsearch.panels.native`　限隔离进程的 AppKit 打开、另存各连续取消两次，再选 Runtime-Input.ini，核验各自下次文件夹。Finder 定位 elasticsearch.yml 选中受测文件。添加扫描目录先取消，再在带隐藏子目录的隔离文件夹中选择，文件内容未改。
- `elasticsearch.service.direct`　发行启动器前台存活五秒，8.19.27 两次启动的 JVM 为 92926 和 93255，9.6.0 为 93624 和 94268。两个 TLS 端口停止后释放，重开可读各自索引。
- `elasticsearch.service.transition`　实际启动中等待停止按钮重新可用，切版再停止。短命程序连续两次启动失败后恢复启动入口，原安装列表可继续操作。暂停已验证路径和属主的测试服务进程。等待 60 秒后显示一条错误。切离再返回，核对原进程 3366，创建于 Wed Dec 30 21:47:05 2026 +0800，监听 54170、54171。从侧栏重试后释放并保留选择，未遗留错误。
- `elasticsearch.service.consumers`　启动组按 versionBin 启动后，侧栏停掉 PID 27209。侧栏再启得到 28191，未改动的快捷保存保留该进程和文件修改时间。将 56203 改为 56293 后保存。旧进程和旧端口回收，新端口和不变的第二个端口 56204 都归 28466。AppKit 托盘停止后该进程退出，选中程序保留。MCP 明确指定版本并重试安装，返回三份配置、四份日志。8.19.27 进程 97087 重启为 97991。请求版本 0.0.0 时拒绝启动和停止，重启后仍指向同一程序，停机返回未运行。
- `elasticsearch.messages.error`　短命程序首次启动只出现一次 Operation failed。顶部区域内只有一个错误，未叠加旧通知。
- `elasticsearch.messages.lifetime`　悬停 3.2 秒仍保留消息，关闭后再试。第二次移开后自动消失，不重复显示。失败后可以再操作相同行。
- `elasticsearch.installations.first`　仅在沙盒 user.json 预置无关偏好。安装后未预建配置或指定版本，首次扫描与服务表自动选中 app/elasticsearch/v8.19.27/bin/elasticsearch，实查 7 个必备成员。
- `elasticsearch.installations.coexist`　9.4.4 和 8.19.27 通过同一个缓存实窗冷扫，同时显示各自可控行。安装标志和运行状态分开，未启动的行不会显示停止。
- `elasticsearch.installations.path`　旧 user.json 只留 path 与 version，冷启动定位第二行。删除多余扫描目录后，选择、目录实体和无关设置保留。实际程序、桌面 app 下受管安装及自定义 probes 分开运行。bin 绝对路径用于行、目录、偏好与启停核验，更多可进入别名编辑。登录 PATH 和别名边界另由公共用例验证。
- `elasticsearch.installations.rows`　按版本、路径、备注、环境变量、别名、服务和操作核对表头顺序。窄窗保留固定操作列，菜单内的别名与环境变量指向当前 bin。保存后重开，在隔离 Bash 和 Zsh 同时验证 PATH 与别名解析，移除后不遗留启动项。编辑旧路径备注后在 user.json 核实模块、版本、bin 和目录。显式导入备份后保存的四项键与备份逐字相同。
- `elasticsearch.versions.catalog`　仅 Static，官网指向 elastic/elasticsearch。实际 mac.arm 首次校验 10 个版本，第二次读取相同列表。
- `elasticsearch.versions.change`　实窗分别经原包缓存和原版 URL 在线下载安装 8.19.27，刷新后可在服务表找到。移出、放回安装目录再重扫，原行在安装和卸载之间切换。慢目录响应后按相同 URL 回查本地状态，空表和错误均不会恢复旧行。版本目录的占位内容与原程序文件编号保持不变。两次取消保留文件，错误短语不删，正确 Force Delete 只移除当前安装。
- `elasticsearch.static.initial`　该模块实际 StaticTable 可控字节帧，总量未知时，分别注入 0 和 1024 字节。两帧均显示 0%，填充宽度为零。
- `elasticsearch.static.partial`　相同实窗表内 25% 时轨道为 281 点，填充为 70.5 点，完成后回到该行操作。数值来自可控传输。
- `elasticsearch.static.cancel`　实窗离开再回到任务，缓存仍保留。取消在发布层实测，两行互不阻断、同一版本互斥，取消时不发布，重试成功。原版表内没有单行取消按钮。
- `elasticsearch.config.persist`　按安装切换 elasticsearch.yml、jvm.options 与 log4j2.properties，受保护的安全设置不能通过嵌套键降级。仅在移走整个 config 后出现私有节点入口，先取消核对 profiles 为空，再确认核对新模板。导入后直接保存未改原文件。
- `elasticsearch.config.effective`　发行版的 ES_HOME 和 ES_PATH_CONF 指向当前目录及其 config。8.19.27 与 9.6.0 分别在 60504 与 60619 提供认证 HTTPS，transport 另占一端口。
- `elasticsearch.logs.rotate`　R/logs/elasticsearch.log。追加后可见，新文件替换后刷新，取消不变，确认后仅清空当前文件，保留轮转前文本。
- `elasticsearch.tasks.owner`　独立行持有发布任务。慢行期间刷新目录仍可回连，同版重复请求失败，另一版完成不受慢行取消影响。
- `elasticsearch.tasks.partial`　一个版本取消后，另一版本保持已安装。MCP 重试已装版本时核验文件未被二次发布，删除前再次核对归属。
- `elasticsearch.cache.restart`　两个程序连续四次 App.tsx 进程的探测增量依次是 [1,1]、[0,0]、[0,1]、[0,0]。只替换第二项，四次仍都显示两行。
- `elasticsearch.wire.contract`　check-wire.py 从 contracts/version-transfers.json 生成 TransferWire.ts，合并模块契约。实测序列化版本目录、下载、按版本进度和停止请求。保留旧版单行接口，应用分发与 MCP 文件列表另测，得到三份配置、四份日志。
