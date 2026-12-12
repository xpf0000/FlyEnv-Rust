# Settings → About 本地信息与链接后审

settings.about-local · 独立后审 visual。

**macOS arm64 通过。** 2026-12-12，macOS 15.0.1。审查者 visual。固定原版 `c39c72d`、原生首版 `eac1b1f`、视觉修订 `fb5ad51`。打开页面时能读取本地构建版本，三个项目链接均可由 macOS 辅助功能识别。首版官网链接错位及英文正文丢失换行的情况已在修订版两种窗口中复验。现有六张 ui-reference 图片涵盖其他页面，关于页的依据来自固定原版的实际渲染。

| 相同窗口条件 | 固定原版卡片 | 原生首版窗口 | 原生修订窗口 |
| --- | --- | --- | --- |
| 1200×800pt，英文、浅色 | [原版实拍，1768×1050px](../evidence/macos/original/original-about-light.png) | [首版实拍，2400×1600px](../evidence/macos/about/initial-light.png) | [修订实拍，2400×1600px](../evidence/macos/about/revised-light.png) |
| 860×640pt，简体中文、深色 | [原版实拍，1558×1000px](../evidence/macos/original/original-about-dark.png) | [首版实拍，1720×1280px](../evidence/macos/about/initial-dark.png) | [修订实拍，1720×1280px](../evidence/macos/about/revised-dark.png) |

原版从固定 Git 树打包并装载实际 Setup/Index.vue、Setup/About/index.vue 和 About/index.vue、Element Plus、原版 SCSS、应用图标及翻译。getVersion 的适配器读取同一树的 package.json，页面挂载后显示 4.21.2。两窗使用隔离用户目录，离屏抓取实际卡片。原生夹具直接装载被审版本的生产 About、图标、分段控件和主题，把侧栏宽度及主区边距设为与主窗一致。两份本机签名的纯 TSX .app 经 codesign 严格校验；实际窗口均显示与各自 Info.plist 的 CFBundleShortVersionString 一致的 0.1.0。原生截图保留了完整夹具窗口，左侧空白为模拟侧栏占宽。生产入口、设置恢复和托盘没有在该夹具中挂载。

## 布局与文本

以下坐标以相同窗口内容左上角为原点，单位为 pt。原版链接取 DOM 文字矩形，原生链接取 AX 可点区域；两者高度含义不同。图标取截图上相同中心线首次出现主体深蓝的像素（按 1pt 取样）。

| 项目 | 固定原版（英文 / 中文） | 原生首版 | 原生修订 |
| --- | --- | --- | --- |
| 卡片左边缘/上边缘 | (294,78) / (59,78) | (294,70) / (59,70) | 同首版 |
| 图标中轴与首个深蓝像素 | x=736/449，y=181 | 同中轴，y=169 | 同中轴，y=181 |
| 主页链接左上角 | (335,321) / (100,321) | (647,300) / (359,300) | (335,320) / (100,320) |
| 致谢段落左上角及实际换行 | (335,371) / (100,371)，2/1 行 | (315,352) / (80,352)，1/1 行 | (335,372) / (100,372)，2/1 行 |
| 支持文案上边缘 | y=432/408 | y=384/384 | y=432/408 |
| GitHub 与赞助两个 URL 的起始横坐标 | 英文 388、397；中文 153、136 | 英文 369、377；中文 134、116 | 英文 389、397；中文 154、136 |

原生修订恢复固定原版完整双语正文，保持可读的前景色和有下划线的链接。原版卡随内容结束，宽窗高 525pt、窄窗高 500pt。原生卡填充当前主区，高 710pt、550pt。原版标签含冒号，原生使用标签及间距。原版检查更新、留言和图标五击各有独立行为，原生此子段仅涵盖本地信息与项目链接。原版设置六项分段中的 UI 也属于另一子段。

## 链接与辅助功能

NSH 声明的 appInfo() 提供当前构建的版本。生产 About 调用该接口，三个固定 href 经公共 ExternalLink 传给 nsh/base Link。其标签依次对应主页 https://flyenv.com、仓库 https://github.com/xpf0000/FlyEnv、支持页 https://flyenv.com/license.html。两份签名夹具在两个尺寸分别向系统提供三个有名称、enabled 且带 AXPress 的 AXLink；修订宽窗可点面积依次为 171×28、224×28、197×28pt。没有执行 AXPress，也没有连接网站或唤起浏览器。网站在线状态与系统默认浏览器交接未验。

标题与版本的 AXStaticText 可读值正确。原生辅助功能报告其位置靠近窗底，与截图中位于卡片顶部的文字有明显距离；实际链接坐标和截图一致。使用 VoiceOver 或系统放大器时这两段静态文字的焦点提示位置仍待验证。原生测试只在 macOS arm64 运行；Windows 和 Linux 的链接角色、命中区域及截图未验。正式安装包的完整设置导航另走发布验收。

## 重放

先准备固定原版的已安装依赖和被审原生源码。第二条命令在空的临时用户目录编译、签名并顺序打开两个原生窗口。只抓取自有 PID 对应的窗口，产生原始全窗 PNG 和辅助功能 JSON。此流程不需要访问项目链接。以首版或修订版 checkout 作为 --source 可复现对应快照。

```sh
python3 tests/parity/verify-original-renderer.py --original-checkout ../FlyEnv --views about --screenshots-dir /tmp/flyenv-about-original
python3 tests/parity/verify-native-about.py --source /path/to/native-checkout --output /tmp/flyenv-about-appkit
```
