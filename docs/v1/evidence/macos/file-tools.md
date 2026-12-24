# 配置和模块日志工具条 · macOS arm64

Rust 起点 8d23452e，代码 47e2f7cb。原版 c39c72df 的 src/render/components/Conf/{index,drawer,tool}.vue 复用文件按钮组，Log/tool.vue 提供打开、刷新和清空，编辑器负责查找。本轮用户要求“搜索也是用图标按钮”“不要有些模块显示搜索和刷新，有些不显示”。据此覆盖旧版按钮可见性，保留编辑器、文件操作和确认流程。

公共 Configuration 和 LogView 都使用 FileSearchRefresh。配置常用设置搜索会转到源码，刷新调用文档加载。无内容可搜时禁用搜索，允许重读的文档仍可重试。模块日志左侧打开、清空，右侧搜索和刷新。无日志时右组仍显示且禁用。独立应用日志窗口保留旧布局。

## 实窗和回归

- 隔离 FLYENV_POC_HOME，英文浅色，PATH 含 FrankenPHP 1.12.2。App.tsx 进入 FrankenPHP，打开[配置](file-tools/config.png)，缩至 [800×600](file-tools/compact.png) 点放大镜，出现 config-find。临时目录 frankenphp/frankenphp-1.12.2-start-out.log 写入一行测试文本，[日志](file-tools/log.png)显示该行且仅一个刷新按钮，点击搜索出现 log-search。这组截图核对布局，启动输出另见[模块证据](frankenphp-native.md)。
- nsh check、nsh test tests/ui/FileSearchRefresh.test.tsx --target macos 两例、python3 scripts/check-architecture.py 通过。
- python3 scripts/check-migration.py --probe module.frankenphp 选 ConfigActionsReview、ConfigScrollbar、LogReader 通过。同一无目标参数的 ConfigScrollbar 命令与输入摘要共用一次结果，更新九份已有回执。另跑 module.nginx 的 NginxUpgrade、module.apache 的 ApacheDefaults 通过。没有重复执行其他服务的安装与启动。
- python3 -Bu tests/ui/verify-nginx-default.py 初次未响应确认，增加取消保留 173、确认恢复 120 后复跑通过。python3 -Bu tests/ui/verify-node-npmrc.py --lang en --screenshots-dir /tmp/ft-node-ui 首轮工具条位置偏高，修正留白后原位置断言与冲突保护通过。打包版、其他平台本次未跑。

[独立后审和影响范围](../../reviews/file-tools-post.md)

## 查找浮层修复 · d0655d2c

起点 26d0367f。用户在 Nginx 配置页打开查找后，行号移至右侧，正文不可见。原版 Conf 的 Monaco 查找工具浮在编辑器上。NSH 显式 display flex 默认横排，旧查找栏与编辑器争用宽度。独立前审 /root/pre 核实该原因。按用户要求在共享配置编辑区域右上角绝对定位两行查找、替换控件，最大宽度 420 pt，受编辑区域宽度限制。保留日志工具条、快捷键、草稿和文件逻辑。

- macOS arm64 隔离 App.tsx 英文浅色。[Nginx](find-overlay/nginx.png) 点击搜索并键入 worker，两次命中，正文和行号可见。[缩至 800×600](find-overlay/compact.png) 后关闭。进入 [FrankenPHP](find-overlay/frankenphp.png) 按 Cmd+F 也能打开浮层。
- nsh test tests/ui/FileSearchRefresh.test.tsx --target macos 先在旧代码复现，查找期间拿不到编辑器布局。修复后两例通过。检查编辑器开关前后横坐标、宽度，打开时纵坐标、高度、缩略图位置和查找浮层右边缘。nsh test tests/ui/EditorCommands.test.tsx --target macos 通过，含 Nginx 查找、全部替换与计数。nsh check 和 python3 scripts/check-architecture.py 通过。
- 复跑 ConfigActionsReview、ConfigScrollbar、NginxUpgrade 与 ApacheDefaults 通过。按上述同命令同输入原则复用公共滚动条结果。

## 日志查找对齐配置 · f7a9f7e3

起点 cebf57e2。独立前审 /root/pre 确认原版 c39c72df 的 Log/setup.ts 与 Conf/setup.ts 都用 Monaco，日志只读折行。用户要求日志搜索与配置一致。两者现在共用 EditorFindPanel，右上角显示查找框、上一个、下一个、计数与关闭。配置保留替换，日志第二行保留可选路径、复制全文与自动滚动，长路径悬停可看全文。独立应用日志的快捷键也打开此浮层，仍由滚动位置控制跟随，底栏入口不变。

macOS arm64，隔离 App.tsx 英文浅色。对照 [FrankenPHP 配置](log-find/config.png) 和 [日志](log-find/log.png)。使用临时 1.12.2 标准输出文件写入 20 条包含 session 的测试行。首次追加后正文更新，计数仍是 20。NSH 外部更新 value 不触发搜索结果事件，更新日志时重新向原生编辑器提交当前查询。复跑 [800×600](log-find/compact.png) 显示 21 次匹配，上下跳转、关闭、Cmd+F 重开均通过。这组测试未启动服务。

- nsh test tests/ui/FileSearchRefresh.test.tsx --target macos 旧实现高度从 481 降到 432，修复后两项通过。查找页位置与编辑器几何、无替换按钮、刷新至空文件后 0 次和追加后 1 次均通过。
- 更新 Elasticsearch、Meilisearch、Memcached 和 MySQL 家族的窗口脚本选择器，Python 语法检查通过。本次未运行这四套服务工作流。
- nsh check、EditorCommands、ConfigActionsReview、ConfigScrollbar、LogReader、NginxUpgrade、ApacheDefaults 和架构检查通过。沿用上述共享回执规则。

## 单行日志查找与默认跟随 · 30699dee

起点 23656c8c。用户要求去掉搜索内的自动滚动和复制路径，默认自动滚动。去掉整行路径、复制全文、跟随开关，清空确认仍核对路径与游标。独立前审 /root/pre 与主审对照 c39c72df，普通 Log/setup.ts 调用 setValue，明确的底部跟随逻辑位于 AppLog/log.vue。依据本轮要求共享该逻辑，首次显示最新内容，向上翻阅时暂停，回底恢复。配置替换仍可用。

macOS arm64 隔离 App.tsx，临时 FrankenPHP 1.12.2 标准输出文件。[搜索浮层](log-follow/log.png) 打开时可见第 160 条，追加后显示第 200 条。上翻至首行，追加 40 条后停留首行，回到底部看到第 240 条，再追加 40 条并按 Cmd+F，[仍可见第 280 条](log-follow/resumed.png)。独立应用日志运行 python3 -Bu tests/ui/verify-app-log-follow.py，OCR 首行依次为 142、4、4、182、222。

nsh check、FileSearchRefresh 两例、EditorCommands、LogReader 五例、NginxUpgrade、架构检查通过。旧搜索面板高 86 pt，当前单行 50 pt。软换行测试先确认尾部再回顶拖动，单长行首次断言使用窗口绝对坐标而失败，按轨道相对位置修正后通过。九份同命令同输入的 LogReader 共用此次运行结果。此前的双行日志截图仅供历史对照。
