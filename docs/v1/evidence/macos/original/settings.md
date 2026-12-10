# 原版首启与模块显隐面板实测

使用 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 Vue、Element Plus、字体、原版语言包和图标，运行 ModuleOnboarding/index.vue 及 Setup/Index.vue 的 Module 标签。固定原版 Main 与 Setup 直接父子层级，加载实际 VueExtend → Base → YbBaseDialog 提供的弹窗全局样式。Builtin 注册元数据取自同一提交的 components/*/Module.ts，视图过滤结果在本机 macOS 为 71。截图保留原版组件本身，AppKit 截图含窗口。坐标为窗口内容点，PNG 为 2 倍像素。

| 状态 | 原版 | AppKit | 原版实际读数 |
| --- | --- | --- | --- |
| 首启、1200×800、英文浅色，仅 PHP | [原版宽窗](original-onboarding-wide.png) | [AppKit 宽窗](../onboarding-wide.png) | 对话框 (210,120) 780×600，正文 748×447；两列各 368×91，间距 12；8 项预设，首选显示 11 个模块。 |
| 首启、860×640、中文深色，仅 PHP | [原版窄窗](original-onboarding-narrow.png) | [AppKit 窄窗](../onboarding-narrow.png) | 对话框 (40,96) 780×480，正文高 327。滚动区露出第四排顶部，页脚固定。 |
| Settings → Module、1519×934、英文浅色 | [原版宽窗](original-settings-module-wide.png) | [AppKit 宽窗](../settings-modules-wide.png) | 主区从 x=280 开始，首卡 (294,155) 390×72，三列，间距 16；站点、MkCert 开启。 |
| Settings → Module、860×640、中文深色 | [原版窄窗](original-settings-module-narrow.png) | [AppKit 窄窗](../settings-modules-narrow.png) | 主区从 x=45 开始，首卡 (59,155) 249×72，三列；站点、Nginx 关闭，MkCert 开启。 |

原版真实按钮选择 PHP 和 Node.js 后，预设并集与基础项合计 13，提交版本 1 并发出 main。自定义只提交版本 1 并发出 module-settings；显示全部在 macOS 注册项上逐项提交 true。模块 Settings 先操作单行，再通过站点组开关关掉 hosts 与 mkcert，英文及中文均验证。应用配置、用户插件、IPC 和屏幕截图的生命周期由临时夹具提供；渲染不启动原版 Launcher/helper，也不接触用户个人服务或偏好。AppKit 的实盘提交与再次启动另有[生产入口验收](../module-onboarding.md)。原版源码还显示的许可证、插件、自定义类别与新增模块按钮超出当前内置显隐包。

AppKit 两种尺寸均保持八张技术栈卡、PHP 初态、同样的计数与滚动页脚。首次对照的 AppKit 弹窗居中，宽窗顶边为 100、窄窗为 80；原版为视窗高的 15%，宽窗为 120、窄窗为 96。原版弹窗横向内距 16、卡片宽 368，首版 AppKit 约 25、卡片宽 359。深色原版未选卡比底板更暗。Settings 两种窗口都保留三列与分组顺序；AppKit 的边框、卡面颜色、内边距、行距和各组垂直位置仍有差异。原版宽窗上方常驻六个设置标签，AppKit 当前已接入两个。

复验使用 macOS 与相邻原版已安装的 node_modules，无须打开个人窗口。运行后可在 [DOM 尺寸、文案与原版动作输出](settings-renderer.log) 查各字段。

```sh
python3 tests/parity/verify-original-renderer.py --views settings --screenshots-dir /tmp/flyenv-original-settings
```
