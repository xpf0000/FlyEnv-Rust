# OpenSearch 验收记录

macOS arm64 · 原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c · 新版起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d 加工作区变更。

## 复现

[数据目录、变量与共享命令](../README.md) · [正反向结论](parity.md)

```sh
python3 -B tests/ui/verify-opensearch-plugin.py --screenshots-dir "$OUT"
cargo test --offline --locked -p flyenv-application --lib approved_opensearch_package_and_host_lifecycle -- --ignored --nocapture
```

同状态图采用原插件 0.1.1 和本机受限 wrapper。真实服务与面板另由宿主测试执行。

## 结果

- `opensearch.core.entry`　从搜索引擎点击 OpenSearch，无选中项先显示版本源，进入服务后控制目标和配置回读对应同一程序。正式宿主经官方 0.1.1 包启动 3.9.0，真实 JVM 87677 监听 59905 和 59906。面板 87801 在 5602 复用，独立停止及主服务联停均释放标记和端口。
- `opensearch.core.failure`　TLS 集群打开 Dashboards 得到原版限制提示，仍可控制主服务。真实 3.9.0 配对成功，旧代请求无法重新打开。
- `opensearch.core.scope`　固定原版 c39c72df 与起点 a8715b64 加已有改动，隔离配置与应用根。OpenSearch 的侧栏和共享服务表经过实窗，真实服务为 3.9.0。页面截图用可重复的程序探测夹具。
- `opensearch.ui.frame`　1200、900、800、1480 点对照原版同状态整窗，覆盖英文浅色与中文深浅。侧栏 280 / 45 点。首行 y=143 / 198，深色各加 1。开关 40×32，同行点击区分离。插件行位于 Meilisearch 与 Typesense 之间。
- `opensearch.ui.controls`　停止、启动中、运行和 TLS 错误实窗。运行时开发模式可点，TLS 按钮禁用。路径菜单与右侧独立开关各自可用。
- `opensearch.ui.extras`　插件启用后四页，三份文件在同一配置页内切换。常用和签发仅属 YML，面板仅在运行时显示。更多只有环境变量、别名，行后没有额外服务按钮区。裁切路径立即显示完整内容，探测失败时同时保留红色路径、依赖提示与独立备注。延迟说明在第三行向下、第四行向上。在 Finder 对照实际安装目录，选择未变。菜单顺序相同，未验证行不能写 PATH 或别名。启动组按保存的策略处理版本失败，中文实测含旧 ZincSearch 成员。
- `opensearch.interaction.nested`　点开开发模式，取消与确认重启分别核对启动次数。清空 CA 条目后不能签发。
- `opensearch.files.write`　从 opensearch.yml 编辑草稿，同目录与 Runtime-Export 下的 apache-custom.yml 均读回完整文本，导入源和原配置在另存后未变。
- `opensearch.files.collision`　在现有 apache-custom.yml 上先取消替换，保留 existing=old。再次确认替换后得到更新草稿，最后明确保存才改动 opensearch.yml。
- `opensearch.panels.native`　限隔离进程的 AppKit 打开、另存各连续取消两次，再选 Runtime-Input.ini，核验各自下次文件夹。Finder 定位 opensearch.yml 选中受测文件。添加扫描目录先取消，再在带隐藏子目录的隔离文件夹中选择，文件内容未改。未安装时显示 No Logs，三个工具禁用，重新扫描后恢复。CA 两栏接受无扩展名文件。往返 JVM 配置保留常用视图和选择。离开配置再回来恢复默认 CA。
- `opensearch.service.direct`　正式宿主经官方 0.1.1 包启动 3.9.0，真实 JVM 87677 监听 59905 和 59906。面板 87801 在 5602 复用，独立停止及主服务联停均释放标记和端口。
- `opensearch.service.transition`　忙态不显示面板入口，运行后显示。失败操作解锁，独立停止面板不影响后端。由隔离的测试 wrapper 收到第一条 TERM 后保持，重试时记录第二条并退出。等待 10 秒后显示一条错误。切离再返回，核对原进程 2844，创建于 Wed Dec 30 21:46:34 2026 +0800，校验专属启动记录和两次信号回执，不模拟监听端口。从侧栏重试后释放并保留选择，未遗留错误。
- `opensearch.service.consumers`　启动组按 versionBin 启动后，侧栏停掉 PID 31689。侧栏再启得到 31797，未改动的快捷保存保留该进程和文件修改时间。修改 node.name 保存后，隔离 wrapper 只多启动一次，PID 为 31878。AppKit 托盘停止后该进程退出，选中程序保留。该插件不在内置 MCP 白名单。
- `opensearch.messages.error`　实际点击不受支持的 TLS 面板，中英文均显示对应错误一次。顶部区域内只有一个错误，未叠加旧通知。
- `opensearch.messages.lifetime`　悬停 3.2 秒仍保留消息，关闭后再试。第二次移开后自动消失，不重复显示。停用开发模式的管理员提醒与成功提示分别处理。
- `opensearch.installations.first`　空预选先进入版本管理。未点击版本文字或启动前，切到服务已自动选择 2.19.0，持久化选择与启动器路径相符。
- `opensearch.installations.coexist`　2.19.0 和 2.18.0 通过同一个缓存实窗冷扫，同时显示各自可控行。安装标志和运行状态分开，未启动的行不会显示停止。
- `opensearch.installations.path`　旧 user.json 只留 path 与 version，冷启动定位第二行。删除多余扫描目录后，选择、目录实体和无关设置保留。官方 Homebrew 安装与隔离 wrapper 分别核对，真实 PID 与安装目录相符。登录 PATH 和别名边界另由公共用例验证。
- `opensearch.installations.rows`　按版本、路径、备注、环境变量、别名、服务和操作核对表头顺序。窄窗保留固定操作列，菜单内的别名与环境变量指向当前 bin。保存后重开，在隔离 Bash 和 Zsh 同时验证 PATH 与别名解析，移除后不遗留启动项。编辑旧路径备注后在 user.json 核实模块、版本、bin 和目录。显式导入备份后保存的四项键与备份逐字相同。
- `opensearch.versions.catalog`　仅 Homebrew opensearch，无 Static 或 MacPorts。无管理器和隔离可用管理器均覆盖。
- `opensearch.versions.change`　隔离 brew 真实 PTY 执行，取消安装零执行，确认后重读到卸载。取消卸载后仍在，确认后恢复安装行。
- `opensearch.packages.partial`　该来源只列单一配方，实窗核验可用行。公共 PackageCatalog 和 Rust 混合输入保留已验证行，失败和未授权项不可直接安装。
- `opensearch.packages.trust`　单一官方配方没有添加 tap 流程。终端记录只操作 opensearch，取消卸载未执行命令。
- `opensearch.upgrade.preview`　共用 PackageCatalogUpgrade 与 BrewUpgradeDialog 在 macOS 运行 17 项。稳定版与 revision、未链接、路径冲突及退出后重新采样均走共用控制器。
- `opensearch.config.persist`　三个文件分别读取，开发模式写回 YAML。取消重启时 PID 不变，确认后 PID 更换，签发完成的内容回到源码页可读。导入后直接保存未改原文件。
- `opensearch.config.effective`　真实 JVM 配置及启动目录由宿主确认。TLS 使用分开的 CA、节点、管理员证书，旧文备份可读，无根私钥副本。
- `opensearch.logs.rotate`　path.logs 下按 cluster.name 选中的 local-search.log。追加后可见，新文件替换后刷新，取消不变，确认后仅清空当前文件，保留轮转前文本。
- `opensearch.tasks.owner`　面板任务绑定版本、bin、PID 和 generation。同代重复打开复用面板，停止清理后旧代打开被拒绝。
- `opensearch.tasks.partial`　签发失败只清理本次写入，已有证书和备份保留。面板失败不误停主服务。
- `opensearch.terminal.session`　在原页面启动受控安装，切到服务再返回，仍回连同一真实 PTY，完成后刷新。TerminalProviders 另验不同所有者隔离。
- `opensearch.cache.restart`　两个程序连续四次 App.tsx 进程的探测增量依次是 [1,1]、[0,0]、[0,1]、[0,0]。只替换第二项，四次仍都显示两行。
- `opensearch.wire.contract`　官方安装前未注册，启用可调用，停用后 status 和 terminal.catalogOpen 均被拒绝。旧代失效由宿主实测。
