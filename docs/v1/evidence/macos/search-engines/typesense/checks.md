# Typesense 验收记录

macOS arm64 · 原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c · 新版起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加工作区变更。

## 复现

[数据目录、变量与共享命令](../README.md) · [正反向结论](parity.md)

```sh
python3 -B tests/ui/verify-search-engines.py --module typesense --full --interactions --screenshots-dir "$OUT"
python3 -B tests/ui/verify-typesense.py --server "$TS_NEW" "$TS_OLD" --screenshots-dir "$OUT"
```

[原版整窗](original.png) · [新版整窗](native.png)。2× 像素框 [40,290,82,80] 中实际墨迹为 21.5 × 20.5 → 21.5 × 20.5 点，横坐标一致。图中首行从 y=143 到 188，折叠暗色图从 199 到 244。原版使用 Aside/Index.vue 的四个工具、组标题、模块自身 aside 和底部设置模板。正式分组另测。运行态另见 [Vue](original-running.png) 与 [NSH](native-running.png) 同尺寸整窗，NSH 运行真实发行版。

## 结果

- `typesense.core.entry`　从搜索引擎点击 Typesense，无选中项先显示版本源，进入服务后控制目标和配置回读对应同一程序。API 57958 和 peer 57959 归同一子进程。30.2 和 29.1 分别写入文档并认证查询，重开后都能读到，停止释放两端口。首次安装后配置页和磁盘 server/typesense/typesense-server.ini 均读到 api-port = 8108，没有新增错误。
- `typesense.core.failure`　跨版本复用数据标记被拒绝。候选失败只撤销本次创建且仍为空的标记，旧目录及原文档保留。
- `typesense.core.scope`　固定原版 c39c72df 与起点 a8715b64 加已有改动，隔离配置与应用根。Typesense 的侧栏和共享服务表经过实窗，真实服务为 30.2 和 29.1。页面截图用可重复的程序探测夹具。
- `typesense.ui.frame`　1200、800、1480 点对照原版同状态整窗，覆盖英文浅色与中文深浅。侧栏 280 / 45 点。首行 y=143 / 198，深色各加 1。开关 40×32，同行点击区分离。本页另附两张原始 2× 服务截图，度量见本目录。
- `typesense.ui.controls`　双行和空表实窗，版本文字禁用，目录取消、备注编辑、移出后刷新和重开清除均已检查。路径菜单与右侧独立开关各自可用。
- `typesense.ui.extras`　四页，单一 INI 和共享日志。无服务网页、常用卡、文档外链和独立访问日志。更多只有环境变量、别名，行后没有额外服务按钮区。裁切路径立即显示完整内容，探测失败时同时保留红色路径、依赖提示与独立备注。延迟说明在第三行向下、第四行向上。在 Finder 对照实际安装目录，选择未变。菜单顺序相同，未验证行不能写 PATH 或别名。启动组按保存的策略处理版本失败，中文实测含旧 ZincSearch 成员。
- `typesense.interaction.nested`　进入更多菜单和别名新增，取消后回到列表。行备注编辑、Escape、重开和清空，用保存后的行文本核对。
- `typesense.files.write`　从 typesense-server.ini 编辑草稿，同目录与 Runtime-Export 下的 apache-custom.conf 均读回完整文本，导入源和原配置在另存后未变。
- `typesense.files.collision`　在现有 apache-custom.conf 上先取消替换，保留 existing=old。再次确认替换后得到更新草稿，最后明确保存才改动 typesense-server.ini。
- `typesense.panels.native`　限隔离进程的 AppKit 打开、另存各连续取消两次，再选 Runtime-Input.ini，核验各自下次文件夹。Finder 定位 typesense-server.ini 选中受测文件。添加扫描目录先取消，再在带隐藏子目录的隔离文件夹中选择，文件内容未改。
- `typesense.service.direct`　API 57958 和 peer 57959 归同一子进程。30.2 和 29.1 分别写入文档并认证查询，重开后都能读到，停止释放两端口。
- `typesense.service.transition`　实际启动中等待停止按钮重新可用，切版再停止。短命程序连续两次启动失败后恢复启动入口，原安装列表可继续操作。暂停已验证路径和属主的测试服务进程。等待 10 秒后显示一条错误。切离再返回，核对原进程 1688，创建于 Wed Dec 30 21:45:36 2026 +0800，监听 54005、54006。从侧栏重试后释放并保留选择，未遗留错误。
- `typesense.service.consumers`　启动组按 versionBin 启动后，侧栏停掉 PID 29059。侧栏再启得到 29352，未改动的快捷保存保留该进程和文件修改时间。将 56322 改为 56424 后保存。旧进程和旧端口回收，新端口和不变的第二个端口 56323 都归 29591。AppKit 托盘停止后该进程退出，选中程序保留。MCP 明确指定版本并重试安装，返回两份配置、一份日志。29.1 进程 96556 重启为 96746。请求版本 0.0.0 时拒绝启动和停止，重启后仍指向同一程序，停机返回未运行。
- `typesense.messages.error`　短命程序首次启动只出现一次 Operation failed。顶部区域内只有一个错误，未叠加旧通知。
- `typesense.messages.lifetime`　悬停 3.2 秒仍保留消息，关闭后再试。第二次移开后自动消失，不重复显示。失败后可以再操作相同行。
- `typesense.installations.first`　仅在沙盒 user.json 预置无关偏好。安装后未预建配置或指定版本，首次扫描与服务表自动选中 app/typesense/30.2/typesense-server，实查 1 个必备成员。
- `typesense.installations.coexist`　30.2 和 29.1 通过同一个缓存实窗冷扫，同时显示各自可控行。实际发行程序即便版本命令退出 1 仍可识别。
- `typesense.installations.path`　旧 user.json 只留 path 与 version，冷启动定位第二行。删除多余扫描目录后，选择、目录实体和无关设置保留。实际程序、桌面 app 下受管安装及自定义 probes 分开运行。bin 绝对路径用于行、目录、偏好与启停核验，更多可进入别名编辑。登录 PATH 和别名边界另由公共用例验证。
- `typesense.installations.rows`　按版本、路径、备注、环境变量、别名、服务和操作核对表头顺序。窄窗保留固定操作列，菜单内的别名与环境变量指向当前 bin。保存后重开，在隔离 Bash 和 Zsh 同时验证 PATH 与别名解析，移除后不遗留启动项。编辑旧路径备注后在 user.json 核实模块、版本、bin 和目录。显式导入备份后保存的四项键与备份逐字相同。
- `typesense.versions.catalog`　Static 与 Homebrew typesense/tap/typesense-server，未添加 MacPorts。实际 mac.arm 首次校验 9 个版本，第二次读取相同列表。
- `typesense.versions.change`　实窗分别经原包缓存和原版 URL 在线下载安装 30.2，刷新后可在服务表找到。移出、放回安装目录再重扫，原行在安装和卸载之间切换。慢目录响应后按相同 URL 回查本地状态，空表和错误均不会恢复旧行。版本目录的占位内容与原程序文件编号保持不变。两次取消保留文件，错误短语不删，正确 Force Delete 只移除当前安装。
- `typesense.static.initial`　该模块实际 StaticTable 可控字节帧，总量未知时，分别注入 0 和 1024 字节。两帧均显示 0%，填充宽度为零。
- `typesense.static.partial`　相同实窗表内 25% 时轨道为 281 点，填充为 70.5 点，完成后回到该行操作。数值来自可控传输。
- `typesense.static.cancel`　实窗离开再回到任务，缓存仍保留。取消在发布层实测，两行互不阻断、同一版本互斥，取消时不发布，重试成功。原版表内没有单行取消按钮。
- `typesense.packages.partial`　分别挂起 info 与 tap。前者未返回时可见加源提示，后者未返回时基础行可安装。@29 待信任，@28 读失败，无关同名 tap 未交给 brew info。
- `typesense.packages.trust`　取消初次提示后再进页面不自动加源，取消添加源不执行 tap，明确添加只执行一次，拒绝后重试 trust --formula 仅改变指定行，安装另行触发。
- `typesense.upgrade.preview`　共用 PackageCatalogUpgrade 与 BrewUpgradeDialog 在 macOS 运行 17 项。稳定版与 revision、未链接、路径冲突及退出后重新采样均走共用控制器。
- `typesense.config.persist`　既有主 INI 不补默认副本。对现有私有 INI 写入随机密钥，AppKit 另存结果只含 <stored-api-key>，保存回原文件核对密钥未丢失。原版管理根目录与旧私有配置均覆盖。导入后直接保存未改原文件。
- `typesense.config.effective`　[server] 与根配置均参与解析，--config 和 --log-dir 指向本次文件与受管日志目录。使用正确密钥可写入，错误和空凭据被拒绝。
- `typesense.logs.rotate`　log/typesense.log。追加后可见，新文件替换后刷新，取消不变，确认后仅清空当前文件，保留轮转前文本。
- `typesense.tasks.owner`　独立行持有发布任务。慢行期间刷新目录仍可回连，同版重复请求失败，另一版完成不受慢行取消影响。
- `typesense.tasks.partial`　一个版本取消后，另一版本保持已安装。MCP 重试已装版本时核验文件未被二次发布，删除前再次核对归属。
- `typesense.terminal.session`　在原页面启动受控安装，切到服务再返回，仍回连同一真实 PTY，完成后刷新。TerminalProviders 另验不同所有者隔离。
- `typesense.cache.restart`　两个程序连续四次 App.tsx 进程的探测增量依次是 [1,1]、[0,0]、[0,1]、[0,0]。只替换第二项，四次仍都显示两行。
- `typesense.wire.contract`　check-wire.py 从 contracts/version-transfers.json 生成 TransferWire.ts，合并模块契约。实测序列化版本目录、下载、按版本进度和停止请求。保留旧版单行接口，应用分发与 MCP 文件列表另测，得到两份配置、一份日志。
