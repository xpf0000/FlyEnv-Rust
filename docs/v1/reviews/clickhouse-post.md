# ClickHouse 独立后审

固定原版 FlyEnv 4.21.2 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。后审检查新版模块、桥接、测试调用链、隔离真机结果及 AppKit 复拍。原版实际 Vue、静态源、生命周期、CH-UI 与历史用例见 `docs/v1/modules/clickhouse.md`、`docs/v1/reviews/clickhouse-pre.md` 和 `docs/v1/evidence/macos/original/clickhouse/`。新版使用 `clickhouse-native4` 的 20 图。未打开或引用旧 UI3 的伴随日志或截图。

## 双语界面

- **CH1 服务。** 英文浅色 1200×800、中文深色 900×800，均为 2×。新版与原版右卡左侧分别是 x294、x59，卡片顶部 y78。服务已安装、停止和运行两种状态均复核。七列及两个运行操作保留，新版表头和行分隔约提前 1 pt。普通运行和停止不再显示额外状态底栏，桌面现有运行行仍保留停止、重启和按行操作。原版 CH-UI 图标像素包围盒在英文 x437–452.5、y100–115.5，新版约右 1.5 pt、上 0.5 pt，绿色由 #01cc74 改为共享 #01c569。原版运行夹具在第一行，新版英文实跑是第三行且含一个受管安装，不能按纵坐标逐条对齐。
- **CH2 版本。** Static 与官方发布页保留，Homebrew、MacPorts 未加入页面来源。Static y196 开始首行、每行 59 pt，原版 y197。UI4 从正常窗口安装了真实 `26.3.77.6-lts` 后，末行出现绿色已装勾及 Uninstall，正常 bridge 和 GUI 同时复核。原版截图的勾位于不同版本的首行，安装身份对齐可从实际版本判断。绿色勾横坐标由原版 x983–998 变为 x989–1004。
- **CH3 XML。** `config.xml` 和 `users.xml` 与原版逐页核对。编辑器左上角英文 (303,148.5)，中文 (68,148.5)，相同。右侧 inset 8 pt。原版编辑区下边 y701.5，新版 y702。底栏从 y710 至 y779，两者 69 pt，配置五个共用文件动作同序。原版 Monaco 与新版原生编辑器背景分别 #1e1e1e、#1c1c1c。原版 fixture XML、路径与运行版不同，首次默认画面以 `en-clickhouse-config-initial.png` 对照。换成真实文件、滚动和光标变化不作为布局差异。
- **CH3 日志。** 同样的 8 pt inset、x303/x68、y148.5 和 69 pt 底栏，保留打开、刷新、清空三个动作。原版英文三个按钮左缘 x315 / 379 / 443，宽 52 pt。UI4 为 x315 / 375 / 435、48 pt，从 y729 开始。UI6 将日志按钮统一修正为 52 pt，真实三按钮边缘英文与原版 x315 / 379 / 443 对齐，中文 x80 / 144 / 208 对齐，仍处于 69 pt 底栏。最新 UI6 无面板启动的普通全套共 24 步通过。日志卡面深色为原版 #282b3d 和新版共享 #242635。原版服务器和启动日志是短模拟文本，新版窗口显示实际服务日志；两者文字密度、换行及 minimap 内容不可直接逐像素对比。UI4 六路入口均成功进入，共 25 个窗口步骤通过。[UI6 日志](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-ui6.log)
- **CH1、CH5 特殊状态。** UI5 共 28 个步骤通过。未安装时正常入口落到仅含 Static 的版本页，进入空服务表仍保留七列。原版空表提示 No Data，新版共享提示附 Browse versions。英文真实占用端口 3488 时出现可关闭错误，释放后再次点 CH-UI，轮询回环得到 HTTP 200。原版错误通知位于上方，新版使用右下共享通知。面板从未启动时的 No Logs 与三个禁用工具两端一致。主审单独使用 CUA 观察到预期回环地址的 CH-UI 浏览器标签。后端认证与桌面打开浏览器分别验证。面板启动后的日志可能出现一次性设置码，未纳入图包。[UI5 日志](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-ui5.log)

## 真机与桥接

- **CH2 真实发行件。** ClickHouse `26.3.77.6-lts` 官方 macOS arm64 裸二进制在线转移 170,941,781 B，SHA-256 `3e7aad1eb247b637646bc0ee7f1ea5e250942bd498319fd0f01f235255394738`，实际执行 `clickhouse --version` 后发布。缓存流程零资产转移并通过同一发布摘要。配置、数据和包目录互相独立。运行中卸载专项用错误收据先拒绝并保持活 PID，再用当前有效收据停止服务并删除安装树，缓存、XML 数据和数据目录的测试文件均保留。[在线日志](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-online.log) · [运行中卸载](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-active-removal.log)
- **CH4 双引擎。** 隔离运行 `26.3.77.6-lts` 和 `26.11.19.9-stable`。AppKit 使用第一版创建 MergeTree 并写入，使用第二版及应用重新打开后读回相同记录。后端真进程测试验证保留第一次运行的 PID 和记录，直至修复被占端口完成切换。启动服务由正常 HTTP `/ping` 和两个回环端口的进程归属控制。业务 SQL 断言实际使用原生 ClickHouse client，经 TCP；原版启动 XML 的 HTTP 查询另有参考，不能作为新版主动 SQL 用例。[AppKit](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-ui4.log) · [后端](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-live.log)
- **CH5 面板认证。** 真 CH-UI v2.35.0 官方包在临时目录使用缓存、私有 YAML 和 SQLite，从监听端口发现名为 FlyEnv ClickHouse 的连接。错误的 ClickHouse 口令收到 HTTP 401，正确口令拿到会话后探测 session 为已认证。切换数据库后旧 PID 停止，端口 3488 关闭。CH-UI 选取 `desktop --host 127.0.0.1 --no-browser`，后端在发布回环 URL 前查验自有 IPv4 监听。本轮认证为真实 HTTP API 请求，没有完成浏览器登录的视觉复查。外部下载项遵循其上游 Community、Pro 的许可证边界。[认证日志](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-auth.log)
- **CH6。** 新版普通桥接和架构契约过关，原版通用 MCP 入口会查询安装/服务/文档。原版没有专用 SQL MCP 页，宿主联验归 W8。[桥接日志](/tmp/flyenv-phb.BObkFnex/clickhouse-gate-wire2.log)

## 留待关闭或单独验收

- **CH4 晚期失败恢复缺口。** 已证实原实例在停机前的端口预检失败时仍运行。当前 `service.rs` 通过预检后关闭原实例和它的 CH-UI，再启动候选。若候选实际执行失败、文件在停机间隙被替换或端口在预检后被抢，当前未恢复旧实例。原版固定提交也在停止旧版本后启动候选，并在失败时返回异常。已验结论为预检保留原 PID。源码中候选启动异常走停止与错误发布路径，晚期失败未在此轮触发。跨版本晚期失败回滚和数据回滚仍未完成。面板占用错误后的重试属于独立状态。
- CH2 真包从缓存和在线安装与活实例卸载均已执行；发布过程中断、缓存损坏、真实 Homebrew/MacPorts 包发现和外部安装卸载保护组合仍需按专项证据记录。CH3 日志六路达到正常前端，未声称实点清空系统日志、跨出私有配置目录写入、或原版文件选择器均已验收。Intel Mac 实机未测。


复核收录由 `dotnet_review` 完成，产品正常页快照、运行命令与散列见 [macOS 证据](../evidence/macos/clickhouse.md)。60 点空表内容区已复拍。后续用原版主窗口同一语言加载器和 ElConfigProvider 复验英文 `No Data`、中文 `暂无数据`，并从普通 AppKit 窗口复跑确认。
