# 搜索引擎卡片与顶签补充前审

source_review。固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Element Plus 2.14.4。只读原版、任务开始时的工作区副本、当时的原版和原生窗口截图，另抽查 OpenSearch 两套参考目录已有图片。未读本轮主清单与工作代码，未操作窗口。按下列原版范围实施，验收仍需实际新图。尺寸单位为逻辑像素。

## 依据与范围

- 原版 src/render/components/{Elasticsearch,MeiliSearch,Typesense,ZincSearch}/Index.vue 与 plugins/opensearch/render/Index.vue 的直接子 el-radio-group 和 main-block 一致。样式见 src/render/style/index.scss:226–365、2656–2685、3092–3104，theme/light-tokens.scss，dark.scss:1–10、85–112。卡片默认始终投影，见 element-plus/es/components/card/src/card.vue_vue_type_script_setup_true_lang.mjs 和 theme-chalk/src/{card.scss,common/var.scss,dark/var.scss}。
- ServiceManager、VersionManager 的 index.vue 都用 el-card.version-manager，服务和 Brew 用普通表，Static 用 el-table-v2。Conf/index.vue 和各自 Logs.vue 都是 module-config 直系卡片。Meili 常用项 Conf/commonItem.vue 另有内卡。OpenSearch Config.vue 外卡的三文件按钮是二级连体组，选中文件后才嵌套 Conf 卡。版本源也是连体小按钮，不能套顶签样式。

## 保留与修正

- 原版及 native 现有卡片 x=侧栏宽度+14，右缘 R=窗宽−22，y=78，底=窗高−20。顶签 y20 高38，窄窗宽度 ≤960 时仅顶签向右20。外框和内部按钮圆角均8，框内距4、缝2、按钮高28、横向12、12号字重400。浅色画布 #f4f8fd、顶签 #f8fbff、选中 #1573e6，暗色依次 #1d2033、#32364a、#409eff。保留现有背景与尺寸。
- 顶签浅色外框 #d9e5f2，暗色白10%叠加为 #464a5c。非活动文字按主文字60%，截图约 #718296 / #9da2af，非统一次文字。悬停90%加 primary-light-9，禁用占位色45%，按下0.98，键盘焦点2外框偏移1。仅浅色有容器 0 2 8 #1573e61f 和活动项 0 2 6 #1573e64d 两层阴影，native 现缺。任务开始时的工作区副本 的 src/components/UI/Fields.tsx:78–95 已有 elevated，见 src/modules/Setup/Layout.tsx:18。
- 外卡半径4，1 像素边和头尾线为 #e8f0f8 / #414243，卡面 #fff / #282b3d，投影 0 2 12 #1573e61f / 0 0 12 #000000b8。可抽取 任务开始时的 src/components/SiteTable.tsx:44–50 与 src/theme/tokens.json 已有 site-shadow 参数，避免引入业务模块依赖。原 main-block 裁切左侧全部和右侧超出8的阴影，不能因加阴影移动正文。当前外卡阴影缺失，转角约6，卡边和表线混用了 #d9e5f2 / #404458。
- 服务、版本卡头高59，y79–138，内距14/12。服务和 Brew 表头约53.2 高、字重600，Static 表头和行59高、表头700。表头 #6f84a3 / #a3a6ad，表线 #edf3fa / #363637。暗色标题及 Static 正文 #e5eaf3，普通表正文 #cfd3dc，当前项 #409eff。native 暗标题和正文 #e3e4e9，表头 #b4b6c4。勿统一改为同一种深色文字或增加表头底色。
- 配置和日志正文8内距，底栏高69，边线同卡边。夹具两主题源码区均 #1e1e1e，与指定 vs-dark 一致，无需按卡面覆盖独立编辑器主题。Meili 常用内卡已有阴影，核半径和内分隔，分组线用表线颜色，避免重复投影。OpenSearch 外卡与 Conf 内框相距9，二者原本各有阴影，已存图中两框可见，内卡阴影仍缺。只对本次入口按原版层级采用公共样式，保留无外卡的嵌入和抽屉。不要全局替换 UI/styles.ts 的 panel、outline、border 或 foreground。

## 可复核采样

独立读取 ES 服务、Static、tab2–5 和 Meili 服务、Static、Brew、tab2、tab3、Common。1200 英浅、1480 中浅、800 中暗，共36对。原图读 2× 逻辑坐标，native 有 VX2771-4K-HD ICC，先按 任务开始时的 tests/ui/verify-helper-selection.py:20 归一至 sRGB。以下各组重复一致，原生抗锯齿和模糊算法宜看变化趋势，勿强求逐点完全相等。

| 采样 | 原版浅 / 暗 | 当前 native 浅 / 暗 |
|---|---|---|
| 顶签左+36，y18 | #eff5fc / #1d2033 | #f4f8fd / #1d2033 |
| R−114，y76 | #ecf3fc / #141724 | #f4f8fd / #1d2033 |
| R−114，y78 | #e8f0f8 / #414243 | #d9e5f2 / #404458 |
| R−114，窗高−20 | #e2edfb / #121421 | #f4f8fd / #1d2033 |

另抽查 Meili 服务 y325 的 R、R+7、R+8，暗色依次 #121421、#1a1d2f、#1d2033。原版左缘外1始终为画布。OpenSearch 样图为 1×，另按实际像素尺寸查看，不混入前述统计。Typesense、ZincSearch 本次按相同固定源码和公共调用链审查，未列入36对统计。
