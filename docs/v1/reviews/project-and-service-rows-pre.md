# 服务表和语言项目表独立前审

**APPROVED**。审查人 `/root/bun_deno_pre`，原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，独立工作树起点 `1e24edc8379a02a107ac3297f991b6b4fc190720`。先独立发送 S1–S3、P1–P3，再核对主审回传清单。仅审 macOS 的公共行交互和真实消费者边界。以下组件路径相对原版 `src/render/components/`。批准进入实现，未评价完成度。

## service.installed-table

- **S1 · REUSE · 表头和身份**。`ServiceManager/index.vue`、`setup.ts`、`VersionErrorTips.vue`。标题、24 px 自定义目录按钮、模块 tool-left、刷新，取数时遮罩且刷新旋转禁用。目录变更后重新取数。版本 140、路径自适应、备注 140、可选 column 默认 220、环境变量 100、别名 120、服务 110、操作 100，末两列固定在右侧。英文列头含 Remark、Env、Alias、Action。版本文字和路径按版本与路径同时匹配标蓝，长文本省略。点版本只发 onVersionClick，在内置与插件消费端未找到订阅。点路径打开目录，缺版本行路径红色，悬停 600 ms 看错误或缺省提示，前三行向下，其余向上。双击备注单元或点悬停铅笔进入可清空输入，限 200 字，失焦或 Enter 提交，Esc 取消。`src/render/util/InstalledVersionNote.ts` 的键为模块、版本、标准化程序和目录，值去首尾空白，空值删除。`core/Module/Module.ts` 同步本模块已安装键，允许关闭裁剪。核对同版不同路径、重开及异步提交时的编辑身份。
- **S2 · REUSE / ADAPT · 服务控制**。`src/render/style/index.scss` 的 `.el-button.status` 与 `.service-table tr:hover` 一起决定可见性。停止状态的当前行常显 play，其他停止行只在整行悬停时显示。运行行常显绿色 stop2 与重启图标 icon_refresh，忙行只显示加载。状态图标 22 px，常规悬停橙色，禁用灰色。`versionRunning` 仅在独占模块启动中或任一行操作中锁全列，同时在按钮和处理器拦截。其余模块只挡本行。缺版本或目录时处理器拒绝，缺版本启动图标置灰。请求交由 `core/Module/{Module,ModuleInstalledItem}.ts` 监管，保留同实例合并、独占切换等待和失败超时收尾。字符串错误反馈给用户。MySQL 另有组控后续动作，须核对失败不会误触发依赖操作。`ServiceManager/base.vue` 没有该服务列，PHP-FPM 的专用表也不能按公共表推断。
- **S3 · REUSE · 环境和更多**。`ServiceManager/EXT/{index.vue,store.ts}` 按 bin 显示写入忙态与去重，应用设置蓝色、外部设置警示色、未设置只在行悬停时显示。环境和别名列头有 600 ms 提示，别名按 bin 取名并逗号连接。菜单出现前查询 PATH，查询合并、20 秒超时和 60 秒冷却。保存成功但刷新失败要保留已知改动并警告。常显 22 px more1，先放模块 action，再放 PATH 与别名，macOS 的 PostgreSQL 追加扩展。没有公共删除项。MySQL 和 MariaDB 注入管理入口，FrankenPHP 注入打开目录并提供 PHP、Caddy 列内容。Neo4j 和支持 macOS 的 `plugins/kafka/render/Index.vue` 使用 160 px Java 列，运行或忙时禁选。Qdrant 等 Web 入口由模块注入工具区并按各自条件显示。

## language.project-rows

- **P1 · REUSE · 列头与行**。`LanguageProjects/index.vue` 始终定义七列，空表保留表头。标题旁可清空搜索，去首尾空白后对路径、备注和版本做区分大小写的包含匹配。未激活且本模块完整列表已有三项时，新增和 header-actions 均换成授权锁，转设置的许可证页。路径自适应、链接 300、端口 100、版本 160、备注自适应、服务 110、操作 110。英文用 Links、Comment、Operation。点路径打开目录。版本直接显示 binVersion，系统版可为空。空备注且非忙仅在行悬停时提示双击，有内容则悬停 800 ms 看全文。非服务项目留空链接、端口和服务格。服务项目可在停机时打开主链接，运行时标绿。`+N` 点击展开有效附加链接，拦截冒泡与双击，末项说明添加端口不负责启动和 HTTP 可用性。`ports.ts` 只为有效存储数字生成回环链接，损坏项显示可聚焦警告，非法主端口标无效，打开附加项时再查该行成员。
- **P2 · REUSE / ADAPT · 操作**。仅服务项目且未删除中、未快编时有控制。停止行无 current 样式，整行悬停显启动，运行常显停止及重启，忙态只替换本行控制。`ProjectItem.ts` 持有项目启停，重启先确认停止成功。更多入口常显，依次打开目录、默认编辑、operation 插槽、在终端运行、项目环境设置、复制路径、日志、配置文件、用 Terminal、VSCode、PhpStorm、WebStorm、Sublime 打开、openin 插槽、排序、删除。终端运行仅服务项目可见，运行中或忙时禁用。打开 Terminal 只定位目录。项目环境设置由 `config.vue` 编辑 `.flyenv`，区别于有配置项才显示的 ConfigViewer。LogViewer 包含项目标准输出、错误和自定义日志。Nodejs/projects 注入 package.json，Flutter 隐藏默认编辑、提供专属编辑与头部新建。Java、GoLang、Python、Ruby、Rust 各自追加 IntelliJ、GoLand、PyCharm、RubyMine、RustRover，DotNet 插槽再次引用 VSCode。`sort.vue` 以 ID 定位完整列表，200 px 竖向滑杆，越高越靠前，单项禁用，关闭后有变化才保存。删除需确认且停止成功后才移除登记。
- **P3 · REUSE / ADAPT · 快编**。非忙行双击按 ID 创建副本，服务主端口用数字输入模式的文本框，链接格显示预览或短横线。运行中但未忙的行也可快编。系统版本或同模块有效的版本与完整程序路径，PHP 优先 phpBin 再回退 bin/php。行外点击或端口、备注 change 触发提交，端口 Esc 取消。未改变或等价端口不写入。主附端口为 1 至 65535 整数且互不重复，非法保留草稿并仅首次提示，改动时清除错误。保留附加项。仅运行中更换程序或主端口需重启，备注免重启。切换程序及 RoadRunner、Swoole CLI 的专属处理会同步目录环境。卸载时释放文档和表体监听。
- **共用弹层**。两表的 more1 使用 Element Plus 默认悬停触发、深色、left-start、无箭头，`src/render/core/directive/PoperFix/index.ts` 对触底弹层向上调整并留 10 px。核对末行、鼠标移入菜单、键盘焦点、点击附加链接与行双击互不干扰。

## 对照、历史与待验

主清单覆盖上述六组，接受补入锁定头部插槽、附加链接防双击、空备注提示、竖向排序、非服务空格、忙态和项目环境入口。主审保留现有显式版本选择、键盘可达与监管边界，分别追踪已接入和待实现项。原版快编提交按路径重找，先写后调用 stop 并忽略 false，筛选删除把表格索引传给完整列表。新版按项目身份复核，停止失败拦截覆盖和重启。必须复测同路径不同项目、筛选后删除、旧草稿和失败重试。

- `git log -- <路径>`、`git log -S <符号> --all -- <路径>`、`git show` 核实 9f8dd196 的备注键、292a6cb0 的启动互锁与 f84aed13 的独占限制。885e2c2b 删除前的 `043533fa:scripts/module-lifecycle-single-flight-test.ts` 检查切换等待、原生禁用和处理器防重入，其早期正则未包含最新的本行忙态检查。同期 `neo4j-renderer-test.ts` 仍要求 220，1b99fa25 已将 Neo4j 显式宽度改为 160。保留行为断言并以固定实现为准。
- 现存 `scripts/renderer-operation-boundaries-test.ts` 核对 PATH 读取时限和项目目录环境调用链。bae40f9f 的 `scripts/language-project-ports-test.ts` 覆盖坏存档无改动退出、无效编辑保留及单次报错、Esc 取消、等值免写、备注免重启、主端口变化保留附加项并停启、拒绝非成员链接及 PID 停止边界。
- 以上为源码和断言审阅，未运行原版脚本、原生窗口或系统服务。后审需按相同主题、语言、数据、运行状态及 1200 × 800 窗口对照空表、当前与非当前行、悬停、忙态、错误提示、菜单、快编、中文输入与焦点，并用隔离数据验证持久化和服务终态。
