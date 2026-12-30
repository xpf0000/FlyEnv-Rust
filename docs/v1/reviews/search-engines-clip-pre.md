# OpenSearch 卡片投影与文件组选区独立前审

source_review，2026-12-30。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。只读原版源码、其 Element Plus 2.14.4、临时目录 original-opensearch 与 docs/v1/evidence/macos/original/opensearch-plugin/shots 的 PNG 和 layout.jsonl。未读当前实现及本轮方案，未起应用。更正上次单凭两层 el-card 推断的外投影结论。**配置页外卡的所有外投影都被父级裁掉，内卡阴影可见。日志、版本、服务三页保留外投影。**

## 层级和裁切

以 W、H 表示窗口宽高，L=侧栏宽度+14，R=W−22，B=H−20。以下区间采用左闭右开，单位为逻辑像素。外卡矩形为 [L,R) × [78,B)。原版 plugins/opensearch/render/Index.vue:2–9 使用 soft-index-panel，直属顶签后是 main-block。src/render/style/index.scss:226–325 给后者 overflow:hidden 和 padding 20/8/20/0，故裁切区 [L,R+8) × [58,H)。

1. 服务与版本直接放 el-card.version-manager。日志由 Logs.vue:2–9 的普通 .module-config 包裹 el-card，wrapper 不裁切。三者可向上和向下各扩展至多20、向右至多8，左侧完全不外溢。卡片自身 overflow:hidden 限制子内容，不会消掉自己的投影。服务与版本头高59，版本来源是小号 Homebrew 按钮，y97 高22。日志无卡头，底栏高69，仅一层卡，无配置页的内卡。
2. Config.vue:2–16 外面另套 .module-config.h-full.overflow-hidden.flex.flex-col。其 DOM 与外卡完全等大，四边外投影被这个父级裁掉。外框圆角及 1 像素边仍在。外 el-card__header 左上为 (L+1,79)，高61.5，底线包含在内。外层 el-card__body 位于 [L+1,R−1) × [140.5,B−1)，padding 8、overflow:hidden。见 style/index.scss:331–365、2812–2832。
3. file 为真时挂载 Conf/index.vue:2–11，普通 .module-config 不裁切，内卡 [L+9,R−9) × [148.5,B−9)，四周各有8可见投影空间，至外卡 body 边界为止。内卡阴影不能盖过外卡头和外边线。内层编辑器左上 (L+18,157.5)，内层底栏 [B−79,B−10) 高69。file 为空只保留外卡及选择组，不能造一层空的内投影。无文件分支依据模板，所取配置图均有内卡。
4. 原版 el-card 的 is-always-shadow 均保留。Element Plus theme-chalk/src/card.scss、common/var.scss、dark/var.scss 及 FlyEnv style/theme/light-tokens.scss、style/dark.scss 给出半径4、边色 #e8f0f8 / #414243、底色白 / #282b3d、阴影 0 2 12 #1573e61f / 0 0 12 #000000b8。最终能否看到阴影取决于以上祖先裁切，不能把 CSS 属性直接当作整窗效果。

## 文件选择组

- 文件依次 opensearch.yml、jvm.options、log4j2.properties。56 组配置 DOM 的按钮均从 (L+13,95.5) 起，高30，宽 134.3515625、106.7578125、143.734375，合计384.84375，无间隙。800/900 折叠状态首项 x72，1200/1480 展开时 x307。组外轮廓约为 [L+12,L+398.84375) × [94.5,126.5)，两端外角4，中间直角。在原图 y101 的左右边线约为 L+12 和 L+398。
- Element Plus theme-chalk/src/{radio-group,radio-button}.scss 使用普通连体控件，内边距8/15，字号14、主字重500，outline 1 不增加布局尺寸。活动项白字，浅 #1573e6、暗 #409eff。选中非首项时 -1px 0 0 的接缝补色没有模糊。未选面白 / #282b3d，文字 #193252 / #cfd3dc，边 #d9e5f2 / #4c4d4f。暗色下 dark/css-vars.scss:35–40 将卡内 --el-fill-color-blank 指向 --el-card-bg-color。键盘焦点另有轮廓。
- style/index.scss:251–313 的阴影和分隔只作用于 .soft-index-panel > .el-radio-group。最上方服务、版本、配置、日志顶签 y20 高38，按钮 y25 高28、外框和按钮圆角8、间隔2，浅色容器与活动项各有投影，暗色都无。宽度 ≤960 时仅该直属顶签额外向右偏移20，不影响文件组、Homebrew 或底栏。

## 116 帧交叉核验

四组每组29张，分别为 800×600、900×800 中文暗色，1200×800 英文浅色及 1480×800 中文浅色。layout.jsonl 的 viewport 第三维虽为2，PNG IHDR 宽高与逻辑宽高相等，按实图1倍读点。116组含配置56、服务与版本合计52、日志8。配置中 dev-on-restart、dev-off-restart 合计8帧有遮罩，单列，不参与下表的常态色值。余48张配置与60张单卡各自在同主题下结果一致。

| 截图采样点 | 配置页浅 / 暗 | 服务、版本、日志浅 / 暗 |
|---|---|---|
| 上方 (R−92,74) | #f4f8fd / #1d2033 | #eff5fc / #171928 |
| 右侧 (R+3,363) | #f4f8fd / #1d2033 | #ecf3fc / #171928 |
| 下方 (R−92,B+4) | #f4f8fd / #1d2033 | #eaf2fc / #181b2a |
| 左侧 (L−4,363) | #f4f8fd / #1d2033 | #f4f8fd / #1d2033 |
| 内影 (L+7,363) 和 (R−8,363) | #f3f8fe / #1b1d2b | #ffffff / #282b3d |

复测应查方向、裁切边界、矩形和邻域渐变。原图有半像素位置及缩放，紧贴边框一两个像素存在抗锯齿，不应据此误认外投影。单卡右侧从 R+8 起回到画布，建议附测 R+10 以外点作参考。证据是原版组件隔离窗和 DOM，不能证明新窗口已达标。
