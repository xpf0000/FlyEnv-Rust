# 搜索引擎侧栏追加独立前审

source_review，2026-12-30。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。任务 Rust 起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d。仅审源码与已有证据，没有启动或构建窗口。此次初核的 src/app/layout/Aside.tsx 与 start/ 快照一致，已有的 localizedLabel 变动应保留。下文尺寸均为逻辑像素，截图按 2 倍读取。

## 正式父链及外框

- 原版 src/main/configs/page.ts、ui/{PageOptions,WindowManager}.ts，src/render/App.vue:1–11、components/Native/TitleBar.vue、components/Main.vue:1–16。macOS hiddenInset，顶层透明拖动区高 24，固定定位不占文档流。ElConfigProvider→ElContainer#container.h-screen→Aside 与 router-view 横排。默认 1200×800、最小 800×600，工作区宽不足 1280 或高不足 800 对相应维乘 0.875。
- 新版 App.tsx:39–66、src/app/AppShell.tsx:22–64、layout/Main.tsx。窗口缩放、横排、24 拖动区和 960 断点可沿用。平台隐藏标题栏高 30 不应再在内容上加一次。右区首层标签 x 为侧栏宽度 + 14，y 为 20，卡片右侧留 22。核窄窗时须区分原版 style/index.scss:3092 的直接子 .top-tab 和当前模块的 .soft-index-panel，不要把直接子样式套给嵌套元素。
- 原版 Aside/Index.vue:891–965 在首次与 resize 检查 innerWidth，小于 960 强制收起且禁展开，959→960 后只解锁不自动展开。960 冷进为展开。收起悬停模块及设置显示右侧名称，离开或重新展开关闭。新版 AppShell.tsx 与 Aside.tsx 有对应手动切换、减少动效及禁用反馈。

## 位置规则

- 原版 src/render/components/Aside/Index.vue:1–143、212–219、490–519 和 style/index.scss:126–224、2372–2447、3043–3090，style/{light.scss:11–74,dark.scss:18–79,607–660}。顶栏 mt-3 占 12，.aside-inner > .top-tool 的 30 上内距覆盖 pt-2，非 Mac 内联覆盖为 11。浅色展开 mac 顶部总高 84，深色另加 1 底线 #242737。四个 30×30 控件按退出、日志、组服务、折叠排列，圆角 14，左边依次为 15、88⅓、161⅔、235，y42，图标中心 y57。折叠垂直间距8，x7.5，y42、80、118、156，总高 198，暗色 199。非 Mac 四个按钮位置和总高相应减 19。
- 顶部图标退出 16 水平镜像，日志 16，组控 24，折叠 24 内距1、展开 24 内距4。VueSvgIcon/use.vue:104–115 的 fa-flip-h 是 scale(-1,1)，fill 继承 currentColor。组控 .swith-power.on 绿色 #01cc74，禁用改光标，折叠禁用透明度四成且不出提示。顶部提示延迟 800ms，展开向下、收起向右。已逐字比对两仓 exit、log、switch、fold、expand、setup SVG 相同。
- el-scrollbar 包含 ul.top-menu，第一组 marginTop15 替 mt-5，后续各组 20。标题 x12 宽256，文字 x16、字号14 行高20，gap12，线条高1 右端 x268。标题下内边距12、外边距12，首组总高 59，其他 64。原版第一组浅色标题 y99、线中心约109、第一行 y143，暗色相应加1。跨组从上一组最后一行顶部到下一组第一行顶部为109，同组相邻45。搜索组作为第 g 组（从0开始）、前有 r 个可见行，组内第 i 行（从0开始）顶点为 顶部总高 + 59 + 64g + 45(r+i) - scrollTop。比如仅多一行启动组在前，则首个搜索行 y252/253。折叠没有分组高度，公式改为 顶部总高 + 45(r+i) - scrollTop。
- 展开行底色 x12 宽256 高45 半径6，横向内距15，图标容器 x27 宽38，名称 x65，右端开关 x213..253。Element Plus theme-chalk/src/switch.scss 默认外层 40×32，轨道 40×20，圆钮16，居中，禁用透明度0.6。Aside/ServiceSwitch.vue 禁用提示右侧400ms，无切页。折叠宽45、逐行45、无圆角，居中图标，隐藏标题、名称、开关。原版四组件 aside.vue 的 28 外框内距为 5/5/0/4，插件 30 内距6，故有效绘制边长 18/18/28/20 和18，中心展开 x41（插件42），收起22.5。新版各模块的 asideIcon.size 和 expandedEndPadding 已匹配。
- 设置固定在滚动区外面，主题覆盖去顶线。展开底部 8 空隙，加 45 行总计53，折叠 padding0 总计45。新版 Aside.tsx 还有固定 Activity 按钮，展开底部约54、折叠约86，缩短列表可视高度。原版无此第二行。
- 原版 core/type.ts:23–41、Aside/Index.vue:310–397。先 console、site、自定义组，再有可见项的其他类别，FTP、搜索引擎、对象存储相邻。同类自定义项放内置之前，内置与已启用插件按小写 typeFlag 排序，ES、Meili、可选 OpenSearch、Typesense、ZincSearch。Windows 隐藏 Typesense。Rust navigation.ts、core/AppModules.ts:113–137 按显示与平台过滤，非 console 依小写键排，内置与插件相符。同类自定义未硬性前插，若有正式自定义入口须另验，勿在搜索模块私改通用注册排序。

## 本次处置与实证边界

- 建议按原模板在共享 TitleBar.tsx 补上 12 外距、暗色底线、局部镜像和运行绿色。Aside.tsx 用可见分组顺序区分 59/64 头部，文字线条保持各自位置和主题，折叠行直角。可按现有主题结构局部适配。不要在某个分类或页面插额外头部或硬编码补偿。NSH List 会复用单元，首组标记保存在 NavRow，渲染点读 v()。保留行估算 45，复测深滚动和列表重新分组后的高度及 initialScrollIndex。无需改图标数据、全局平台行为和服务触发。
- Activity、独立终端入口、全局开关命中与配色、系统窗口按钮、初始滚动定位和全平台开放范围属于原有跨模块差异。保留现有能力并明确影响。可对侧栏局部实现原版样式，避免仅为一组更换全机 Toggle、删除 Activity、重做全局主题、窗口控制和服务生命周期。全局样式确需调整时另核其直接及代表性消费者。
- 已读 aside-path/composer-renderer.log 的 102 组几何，72 个浅色展开为 top-tool=(0,12,280,72)、module-type=(12,99,256,32)、首行=(12,143,256,45)，30 个中文暗色折叠为 top-tool=(0,12,45,187)、首行=(0,199,45,45)。旧 search-page.mjs 空 top-tool 仅剩上下内距，得到 y113/55，不可作入口基准。aside-harness 下替换原版 Aside 的 script、保留模板及样式可验证单行几何，不能独立证明排序、组控、真实开关及滚动。以 native/native-elasticsearch-{1200-en-light,800-zh-dark}-service.png 和 nav-reentry-offline 相邻行作只读像素核对，展开首行 y117、折叠 y186，图标约早12。相差26/27来自缺 mt-3、暗色1及首头少14，折叠相差12/13。
- tests/ui/verify-search-navigation.py:27–38、89–105 现只检查相邻45、开关无重叠、宽度及显隐。可补首组绝对 y、工具位置、启动组单行前置下跨组差109、开关独立、959→960 与新开 960、深滚动后切折叠。app.layout('id:nav-*') 对应按钮 x27/0，不是背景 x12。开关轨道与点击框分测。绝对值只限无滚动少量行，长列表测相对关系和末行可达。宽窗重新展开需等300ms动效稳定。真实动作另看 verify-search-consumers.py、verify-opensearch-plugin.py。
- 共享 Aside.tsx 已由 nginx.goal.aside VERIFIED 直接登记，兼及 DNS1、PHPJ5、SGB01。改后需复核 tests/ui/verify-nginx-nav.py、verify-php-sidebar.py 和受影响后审摘要，避免将其他模块的历史证据当新证。几何前审允许按上述规则实施，不声明跨平台实测或同态验收完成。
