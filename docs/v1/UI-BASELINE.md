# V1 共享界面独立前置调查

原版源码固定于 `../FlyEnv@c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，调查时其工作区干净。新版起点为 `b65459a60bd697b2a91b2546cc61fd67ab6df697`。下列观察来自用户提供的六张完整窗口图及相应源码；原生窗口同状态复拍、操作验收及实现后复审均为 **NOT_RUN**。本记录中的 CSS 尺寸是原版逻辑像素。

## 从 Vue 源码逐段迁移

先在固定提交定位正常路由和父模板，按原组件顺序打开子组件、插槽、setup/store、IPC 与共享 SCSS。把模板、状态和事件作为代码迁移的依据。先记录源文件和可复现状态，在实现和评审中逐项回查对应的 TSX、数据来源与实际操作。截图用于检查理解是否正确并验收结果，优先复用已有记录。

| 原版写法 | 在 NSH 中保留的语义 |
| --- | --- |
| template、slot、template 中的无容器分组 | 按源顺序转成 TSX 子节点、插槽参数和片段。保留标题、主体、滚动区和固定底栏各自的父节点 |
| Tailwind、scoped 样式、公共 SCSS 和 Element Plus | 同义类直接沿用。核对 Web 默认盒模型、字体继承、单位和控件默认内边距，补齐原生控件所需样式。flex 方向、层叠、hover 可见性和弹层定位按源规则验证 |
| v-if、v-show、v-for 和 key | 区分销毁重建与隐藏。按数据身份保留列表键、选择、排序、焦点、草稿和切页后的任务 |
| ref、reactive、computed、watch、v-model | 保持原来的所有者、初始值、双向更新、依赖和触发时机。用 signals、computed、effect 和 cleanup 表达对应行为 |
| 事件、IPC、文件和进程 | 逐个迁移键鼠、默认行为、冒泡、确认、失败与回收逻辑。原生控件处理输入，桥接和 Rust 实现系统动作，保留已有监管和缓存 |

审查时同时打开原模板和 TSX。先查源组件是否都有去向，再用相同输入验证操作顺序和系统结果，最后核对同状态截图。只有控件 API、平台约束、既定架构或已证实的旧缺陷等实际原因才改变实现，并写明对用户的影响。

## 从正式入口验收到内容区

刷新按钮沿用原版 `VersionManager/index.vue` 的加载反馈。加载开始时仅旋转刷新图标，使用 NSH 的 `animate-spin`，数据请求结束或离开对应来源时停止。启用减少动态效果时图标保持静止，按钮继续提供忙碌状态。写入或其他禁用状态单独控制。此改动不增加切页、行布局和内容出现的动画。

适用于通过主窗口或共享目录进入的模块。复用现有验收记录和脚本，在模块的迁移记录中补齐本次受影响的部分。

1. **先走一遍原版完整路径。** 从应用侧栏进入模块首页，再打开目标详情，回到首页。把影响这条路径的宿主外框、侧栏、工具栏、滚动容器、标题插槽和内容区列进前审。沿实际父子层级读样式优先级、主题与控件默认值。已有共享差异逐项记录是继承、在本次范围内修复，还是延期。若超出单模块授权，把差异和影响写进验收结论。
2. **把单次测量还原成规则。** 记录谁决定宽度、哪层提供内边距、断点依据窗口还是容器，以及列数、间距和折叠行为。原版源码明确固定的尺寸用固定断言。铺满空间的布局断言内容区边缘、等宽、列间距和换行位置。至少在有代表性的宽度下检查关系，涉及断点时覆盖断点两侧和一个明显更宽的窗口。首页网格用单项、满行和不足一行验证列宽与对齐。
3. **检查夹具的几何是否代表正式窗口。** 同状态包括逻辑尺寸、全局和模块侧栏状态、滚动位置、主题、语言、字体、数据及收藏或选中状态。记录夹具替代或省略的祖先和样式。若它会改变布局，优先在正式入口补测，或先核实受测容器的坐标和可用宽度。夹具仍可用于稳定复现业务与错误状态，其结论按可验证的范围使用。
4. **核对入口的呈现和动作。** 工具栏和标题插槽核对图标或文字、次序、位置、间距、收藏和折叠等状态，以及动作后的页面。检查原生图标按钮的辅助名称与键盘操作。顺手核对继承的额外入口是否属于本次范围。用户取消入口后，同步更新真实入口断言和旧证据的适用版本。
5. **首次交付前复核同状态整窗。** 把能复现差异的几何和动作写进真实入口测试，请后审核对完整窗口与断言是否覆盖同一范围。功能通过与整窗视觉通过分别记录。交付调试窗口时确认其加载当前构建，并停在用户要看的页面。

[加密／解密文本与工具箱复盘](reviews/tools-ui-retrospective.md)记录了这些检查分别对应的返工及现有验证。

## 参考图与对照条件

六图文件名均为本地 `ui-reference/flyenv-capturer-<编号>.webp`。均为 2048 × 1259 图像像素，macOS 外观、英文、浅色、侧栏展开。原始图像的逻辑窗口点数、设备缩放、后期缩放和字体偏好未知，不可从文件尺寸推定。下列编号逐对标明原版在前、新版在后。

- **Error Log**　1796914359 / 1796914348。原版有真实内容、行号、长行折行、颜色和右侧概览，底部左侧三个紧凑图标。新版处于空态，底栏展开刷新、复制、清空、搜索、自动滚动及文件路径。
- **Configuration / Common**　1796914315 / 1796914322。原版四列布局为 4 + 4 + 1，九个卡片各有独立开关与提示，部分禁用；底部三组操作。新版为单列九行、文字输入、逐行 Confirm，顶部切换，底部有保存、检查、搜索与路径。两者读取到的指令值和启用状态不同。
- **Version / Static**　1796914262 / 1796914244。原版 Static、Homebrew、MacPorts 后紧邻官网，右端刷新。两个已安装版本各有绿色勾与卸载文字。新版缺 MacPorts，默认展示搜索、下载地址、文字状态、下载按钮及页底取消后的任务条。已安装与已取消需分别复现。两列截图中 Nginx 开关状态、可见模块和滚动位置也不同。

## 窗口、侧栏和模块骨架

用户明确要求不处理或测试小于原版有效最小宽度的界面。主窗口常规默认 1200 × 800，最小 800 × 600。原版 src/main/configs/page.ts、ui/WindowManager.ts 和 ui/PageOptions.ts 按主屏工作区独立计算两个系数。宽度不足 1280 时宽度乘 0.875，最小宽度 700。高度不足 800 时高度乘 0.875。App.tsx 已对应。托盘、弹层及内容区按各自原版尺寸，不能把剩余内容宽度当成主窗口宽度。后文窄窗只指可达到的窗口尺寸。历史更窄的探针不作为验收要求。

macOS arm64 在隔离临时目录用 node --import tsx 运行 043533fa 的 scripts/window-page-options-test.ts 对 c39c72d 通过（693e9a97 防止重复缩放），现行 scripts/window-presentation-test.ts 36/36。原生窗口测试 ServiceTable、InstalledAlias、StaticVersions、ToolsQueryCopy 改用至少 800 宽，3、8、2、1 项通过。保留中文输入法、深色、同版本 CLI 选择、路径、复制、卸载和失败重试。

原版 `src/render/components/Aside/{Index,ServiceSwitch}.vue` 区分退出、查看应用日志、组服务、折叠侧栏四个顶部动作。设置固定在侧栏底部，模块组可滚动，分组横线、模块图标、当前页底色和服务开关分别传达结构、位置与运行状态。点名称导航、点开关改变服务状态应分别断言。原版 `src/render/style/{index,light,dark}.scss` 给出侧栏展开 280、折叠 45；主区边距 8/14/0，主内容内边距 20/8/20/0；顶部分段外框圆角 8、内边距 4、间隙 2、按钮高 28、字号 12，含悬停、选中、禁用、按下与键盘焦点态。深浅主题有独立表面、边框和阴影。折叠态顶部动作转为纵排，分组标题隐藏。

`Nginx/Index.vue` 的顺序是 Service、Version、Configuration、Error Log、Log。顶部分段固定在内容区之外，文档卡片填满剩余高度，正文独立滚动、工具条固定于卡片底部。新版由 `src/app/layout/`、`src/components/ModulePage/`、`src/components/UI/`、`src/theme/` 负责布局、控件与主题。业务画面只声明 Tab、字段、源与动作。验收固定同一组显隐和侧栏滚动位置，切换服务与页面分别记录结果。

## Error Log 与 Log

原版 `Nginx/Logs.vue` 选 access 或 error，并选择 Windows 或 Unix 的模块日志路径；`Log/index.vue`、`Log/setup.ts`、`Log/tool.vue` 负责共用 editor 和动作。以下原版路径均相对 `src/render/components/`，编辑器基类位于 `src/render/util/Editor.ts`。

- 编辑器只读、默认 ini 语法、软换行，字体、字号、行高和主题由 editor 设置提供。实图右侧有 minimap；长行折行应保留同一逻辑行号。核验跨行选择、复制、查找下一处、滚动以及长行，默认阅读面不被搜索框占据。
- 工具条从左至右为在文件管理器定位文件、重新读取、清空文件，hover 600 ms 显示上方提示。已有空文件显示空编辑器，文件缺失时用本地化 noLogs 内容并禁用文件动作。清空成功看文件长度及通知；写入失败保留内容并报错。两平台的失败分支在原版不同，Windows 有写文件回退。
- 在隔离目录写一份含多字节字符、长行及多级别的实际日志，同时提供空文件与缺失文件。切换 access/error，再追加、截断、轮转；确认读取的是当前文件，切页后旧订阅停止。原版 watcher 更新 editor，新版 `src/components/Log/` 的读取和滚动应保留增量及容量边界。已发生的复制与自动跟随属于可发现的增强入口，默认工具栏仍应满足三个原版操作。

## Configuration

- `Nginx/Config.vue` 提供指令顺序：keepalive_timeout、gzip、gzip_min_length、gzip_comp_level、client_max_body_size、server_names_hash_bucket_size、server_names_hash_max_size、client_header_buffer_size、client_body_buffer_size。实际启用与值从文档读出。gzip 用 off/on 下拉；每张卡片由 checkbox、可截断名称、帮助 tooltip、满宽字段组成。关掉后输入禁用。原版 `Conf/common.vue`、`commonItem.vue` 的两列基础网格在 lg、xl、2xl 分别为三、四、五列，间距 gap-4；滚动区撑满卡片，长名称应能辨认，帮助键盘可达。
- `Conf/index.vue` 页脚三组依次为源码/常用、定位/保存/加载默认、加载自定义/另存自定义，缺少默认配置时禁用对应操作。打开源文件是定位动作。加载默认及导入先更新编辑内容；导入限制 5 MiB，取消选择不改变草稿。另存写入选定文件。公共 Conf 管文档会话及草稿，模块定义指令与解析位置，原版 Common 编辑经 500 ms debounce 更新编辑器。切换视图、快速改值后立即保存或切页需覆盖最后一次输入。
- `Conf/setup.ts` 对未变化内容跳过保存；真实写入成功后更新状态，当前版本属于运行中的服务且空闲时延后请求重启，有失败重试上限。验收分别观察文件内容与原进程/新版监督策略的真实结果，写失败不能宣告已保存。原版正则处理会归一化换行；新版应覆盖 CRLF、注释、同名嵌套指令、外部冲突，保留已有安全解析与配置检查。窗口底部不应出现每条指令的额外提交步骤。

原版 Code 由 Conf/setup.ts 创建无软折行的 Monaco，Code 与 Common 切换使用 v-show 保留编辑器。同一源码、字号与窗口状态的 macOS AppKit 实拍已核对右侧缩略图、8 点卡片内边距、共享底栏动作、拖动、折叠及横向滚动保留。Native 使用原生编辑器滚动条，轨道位置与 Monaco 的独立右侧滚动条相差 14 点。Sticky Scroll 和语法渲染仍有差别。 [实拍与命令](evidence/macos/config-overview/README.md) · [独立复核](reviews/config-overview-post.md)

## Version / Static

- `VersionManager/index.vue` 按平台和模块能力选源，Nginx 在参考 macOS 上展示三种源。官网与刷新分居表头两端；加载时刷新禁用并提供反馈。Homebrew 和 MacPorts 使用各自的包目录、操作和终端。需区分系统未安装包管理器、查询失败和空结果。在共享 VersionManager 和源 provider 实现，源切换后迟到回调不能覆盖当前源。
- `VersionManager/static/index.vue` 使用自适应虚拟表、表头及行各高 59；Library 和无标题进度列平分弹性空间，Version 宽 200、Installed 与 Action 各 120 居中。Library 左留白 24，有链接图标、名称省略和 600 ms 命令提示。点击名称**复制命令**，外链由表头官网图标打开。版本有完整值提示。已安装显示勾，未安装留空；行末显示安装/卸载文字动作，下载时行内进度可见、动作忙碌禁用。
- 用相同版本目录、已安装/未安装组合和相同安装源对照，再独立测加载、确实为空、失败、下载中、取消重试、卸载、长列表滚动和更新后状态。切源再返回应与真实任务结果一致。历史 `325e4fbf`、`a9c8714d`、`cbdebb26` 涉及 Homebrew 查询失败、共享终端与旧版本清理；`scripts/homebrew-upgrade-ui-test.ts` 编译真实 Vue 组件并用注入 controller 测交互。此处只查阅源码，不能用该测试代替 MacPorts 或本机安装验收。

## 后置核验记录要求

每对新截图记录构建 SHA、系统、逻辑窗口宽高、显示缩放、语言、主题、字体、模块显隐、滚动位置、隔离数据来源、业务状态和动作前后。以默认窗、窄窗、大窗分别检查截断与换列；中英文、浅深色及系统主题切换使用同一数据。验证鼠标、键盘 Tab 顺序、快捷键、中文 IME 提交、tooltip、菜单返回焦点、长表滚动和错误通知。脱敏后再决定可公开的证据；用户参考原图仅留本地。原版及新版同状态原生窗口记录完成后，再按五个 Nginx 页和 Redis harness 填写运行证据及剩余差异。当前三组参考对照仅覆盖指定截图，无法据此判定 W1 通过。

## 固定提交的隔离组件运行

原版 Nginx 配置、非空/缺失/零字节日志和已有两个真实安装的静态表已从 c39c72d 的 Vue 源码在独立 Electron 中运行，采用与新版相同的文件、主题及窗口尺寸。配置宽窄列数一致；缺日志提示所在位置、零字节时缩略图、非空日志颜色/折行与窄窗静态列宽有可复查差异。完整原版 Launcher 的私人账户及系统服务边界尚待专用环境核验。见 [逐状态原版与新版截图和复现命令](evidence/macos/original/README.md)。

## 先验证原版布局，再接入公共组件

以[原版项目表实拍](evidence/macos/original/bun-deno/README.md)和[同数据复审](reviews/bun-deno-visual.md)为例。1200 × 800 英文浅色，右侧卡片 x294 y88，884 × 692。卡头高 59，搜索框 170 × 24，表头 53，项目行约 49，服务行约 53，Static 行 59。空态也有七列表头。原版项目表的 940 点是内容最小宽，不是改用纵向布局的阈值。保留七列和行操作，宽度不足时保证最右侧操作可达。复拍覆盖空表、停止、运行、悬停、菜单和编辑，核对真实按键与进程结果。项目和服务的交互断言见[补充前审](reviews/project-and-service-rows-pre.md)。

## Ruby、Perl 和公共安装行

原版固定 c39c72d，先运行[前审探针](reviews/ruby-perl-visual-pre.md)。再按真实窗口输入复拍[原版](evidence/macos/original/ruby-perl/)与[原生](evidence/macos/ruby-perl/)，1200 × 800，2×，浅色英文。比较右侧主区，原版左侧预留 280 点。项目行按 ID 独占菜单并验证滚动后的悬停、点击、运行与停止状态。Version 小号来源选择器、地球、刷新、表头和列内容按真实表格校正。差异与覆盖范围见[独立复核](reviews/ruby-perl-visual.md)。[PATH、别名原版图](evidence/macos/original/path-alias/)由同一探针加 --alias-dialogs 复拍，应用数据与 IPC 均隔离。

## 已安装行环境与别名

[原版实拍和测量](evidence/macos/original/path-alias/)先于实现。[AppKit 实拍](evidence/macos/path-alias/)及[差异](reviews/path-alias-post.md)对应英文浅色 1200 × 800，比较悬停、已托管勾、外部勾、列表、输入和删除确认。原版渲染器留空侧栏，路径来自不同临时目录，比较范围仅为表及弹层。键盘焦点与无焦点应分开比对。

## Composer 与 Maven

[原版 12 个状态](evidence/macos/original/composer/measurements.md)取自 PHP 和 Java 对应第四标签。版本管理器只有一个卡头，不叠加来源控件。Composer 列表的 PHP 列及系统 PHP 默认选项以实拍为准。

[Composer 与 Maven 正常窗口](evidence/macos/composer.md)经空表重入与长路径复测，标题和来源布局修订见[后审](reviews/composer-post.md)。PHP 仍须恢复原版项目、服务、版本管理、Composer、新建项目顺序。共享目录组件按[原版实际宽度与关闭时序](evidence/macos/original/custom-path/measurements.md)调整。Homebrew 升级、清理与终端按[原版 16 个状态](evidence/macos/original/homebrew-upgrade/measurements.md)联验。

## 语言项目直接迁移

- [原版 Vue 运行与布局](evidence/macos/original/lang-projects/README.md)和[原生窗口](evidence/macos/language-project-list.md)。原版 c39c72d，应用从 736b010 加本包改动构建。LanguageProjects/index.vue、sort.vue 直接映射 Projects、ProjectRow、ProjectLinks、QuickProject 和 ProjectMenu。桌面 macOS 2×，英文浅色 1200×800 和中文深色 900×800，保持默认字体和原版侧栏宽度。七列实际宽 940，横向滚动后才能操作最后一列。排序弹层 98×265，滑杆高 200；原生阴影和文字裁切略有差异。操作、数据、额外系统版本和未验输入见[复核](reviews/language-project-list-post.md)。
- Node 项目第三操作打开 [package.vue 对照](evidence/macos/node-package-updates.md)，6405f6d。相同侧栏和窗口设置，宽度 75%，头部高 55，两张卡片分别保留脚本执行和单表依赖选择。原版仅有主状态截图，其余以源码和交互实测为准。
- [项目抽屉](evidence/macos/language-project-editor.md)从 ProjectEdit.vue 迁移，原版 550 右侧面板和 55 高标题栏，分组与输入顺序一致。颜色来自 light.scss、dark.scss 和 Element Plus 暗色变量。窗口中断言 8 组同态尺寸并检查 16 张额外状态，系统选择器与输入法另验。
- [.NET](evidence/macos/dotnet.md) 复用 Vue 七列项目与六列服务，保留两个 VSCode 入口和重复 SDK 频道。MacPorts 空态居中，缺管理器时显示原版说明与链接。
- [Rust](evidence/macos/rust.md) 按 `Rust/Index.vue` 和 `rustup.vue` 迁移七列项目、六列服务及第四个 Rustup 标签。复用 Static 目录，Rustup 版本与目标的搜索、空态和操作分支保留原版顺序。中英文卡头、前三行和两类搜索均从 [固定原版实拍](evidence/macos/original/rust-pages/README.md) 复核。
- [ClickHouse](evidence/macos/clickhouse.md) 继承运行后出现的 CH-UI、四页顺序、服务七列及缺安装空态。配置和日志选择器保留原版卡头，编辑区用 8 点内边距和 69 点底栏，日志的三个工具按钮为 52 点。卸载态和端口冲突从实际模块测试。[原版](evidence/macos/original/clickhouse/README.md) · [后审](reviews/clickhouse-post.md)
- [Temporal 与 Temporal CLI](evidence/macos/temporal.md) 按原版 Vue 转写两套四页。Temporal 有配置和日志选择器及独立 Web UI 失败重试，CLI 配置和日志无卡头，运行后外开内置 UI。原版主窗口语言加载器实证 No Data、暂无数据，三个新版模块空态已复拍。配置缩略图、通知位置及共享 Static 按钮位置的差异仍按共享 UI 跟踪。[原版](evidence/macos/original/temporal/README.md) · [后审](reviews/temporal-post.md)
- [Gradle](evidence/macos/gradle.md) 依照 Index.vue 拆分服务与版本标签，ServiceManager/base.vue 保留六列，版本来源有 Static、Homebrew、MacPorts 和 SDKMAN。SDKMAN 按 sdkman/index.vue 的 150、120、120 固定列及自适应首列恢复 Maven 与 Gradle，共用版本页刷新。
- [Zig](evidence/macos/zig.md) 依照 Index.vue 三个标签复用七列项目、六列服务、Static / Homebrew / MacPorts。版本表和管理器表头均用「是否安装」，勾的辅助说明保留「已安装」。原版与原生的同数据对照、真实包操作分开核验。
- [Erlang](evidence/macos/erlang.md)直接沿用原版三页。ServiceManager/base.vue 的六列在 900×800 中文和 1200×800 英文都保留。环境、别名和备注来自私有 profile，版本表使用是否安装表头。区分 OTP 包号和 ERTS 模拟器版本。
