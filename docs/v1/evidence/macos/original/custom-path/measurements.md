# 原版自定义版本路径

FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，macOS arm64，Electron 离屏 2×。截图名以 original-custom-path- 起始，尺寸以下均为 CSS 像素。入口选 Nginx 服务页和 PHP 的 Composer 本地页，保留原版 Vue、Element Plus、应用样式、AsyncComponent、ServiceManager/setup、VersionManager/setupAll、Module.fetchInstalled。侧栏留空。路径选择、saveConfig、系统 IPC 与扫描结果由内存夹具注入，未调用原生选择器、写入用户配置或扫描磁盘。

## 视觉

- nginx-hint 为 1200×800 英文浅色，入口 x344.1 y93，按钮 30×30，SVG 24×24 含内边距 2。composer-hint 为 900×800 中文深色，入口 x138.8 y98，按钮 20×20，SVG 14×14。悬停 600 ms 后顶部出现 bin&sbin 提示，字号 16、行高 22.4。
- 模板声明宽 600，global style 中 .host-edit.custom-path 将实测宽度改为 500，水平居中，y120，即窗口高度的 15%。零行及一行高度 225.5，两行 284.5，三行 346.5。关闭按钮热区 48×48，右上角。无保存、确定或取消底栏。
- 相对弹窗位置，标题 x16 y17，18/24；+ 图标 x456 y61.5，18×18。列表底板 x26 y99.5，宽 448，高 max(105, 40+62n)，圆角 8，内边距 20。每行 408×42，行距 20，输入框宽 329，14/21，只读底线 1。右隔 30 为 18×18 文件夹，间距 12 后是 19×19 细叉。delete.svg 图形是 ×。图标组底部与输入框底边对齐。
- 浅色弹窗白，底板 rgba(70,108,153,0.1)，输入 #193252，底线 rgba(70,108,153,0.35)，行操作图标 #91a4bf。深色弹窗 #1d2033、底板 #32364a、输入和行操作图标白，底线白 70%。
- 重扫时 Nginx 表格有加载遮罩，Composer 本地保留原表，页头刷新按钮禁用并旋转。失败后恢复可操作状态，旧表仍在。

## 交互与边界

- 空配置不写入。取消、空选择、原值替换和模拟选择器拒绝不保存。一次只读首项，允许重复登记并保序。修改后立即保存并使缓存失效。关闭时才扫一次，未改不扫。模拟异步保存拒绝时原版未回滚，仍按内存列表重扫。该模拟没有断言真实 IPC 会将磁盘异常报告给前端。
- ServiceManager.resetData 调用 fetchInstalled(true)，这是数据目录未就绪重试，VersionManager.setupAll 调 fetchInstalled() 并用 finally 释放 LocalSetup.fetching；两者都未设置 fresh。historical.log 中原版 scripts/homebrew-upgrade-refresh-test.ts 验证共享扫描器合并、失败和 fresh 语义，非自定义目录专测。固定提交及历史脚本未检索到该对话框直接测试。
- custom-path-renderer.log 中每行前缀给出截图状态或事件，之后的 JSON 为 class、文案或值、x、y、宽、高、字号、行高、颜色、背景、底边、内边距。events 记录选择器参数、保存、实际发出的扫描请求、模拟拒绝和重试次数。
- 复测运行 python3 -B tests/parity/original-renderer/custom-path-probe.py --screenshots-dir "$(mktemp -d /tmp/flyenv-custom-path-reference.XXXXXXXX)"

- 对照长路径，原版输入单行尾部省略。实测叉号、Esc、遮罩三种关闭，新增后又删除恢复初值仍在关闭时重扫一次。
