# 固定原版的组件运行对照

原版固定于 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。macOS arm64、Retina 2×。在项目根、PATH 配好 NSH 与 rustup 后执行 `python3 tests/parity/verify-original-renderer.py --screenshots-dir docs/v1/evidence/macos/original`。该脚本需要相邻原版 checkout 已安装的 Electron/Vite 依赖、APFS 的文件克隆支持，以及能访问两个 Nginx 发行包的网络。静态表先用新版生产 App.tsx 下载到临时数据根，核实收据 SHA-256 并运行两个受管二进制的 -v；原版表根据这一目录的实际结果展示。

脚本通过 git archive 提取固定源文件，在临时目录克隆依赖，以真实 Electron BrowserWindow 挂载原版 Nginx/Config.vue、Conf/index.vue、Conf/common.vue、Conf/commonItem.vue、Nginx/Logs.vue、Log/index.vue、Log/tool.vue 和 VersionManager/static/index.vue。样式来自原版 Element Plus、Tailwind、light、dark 与全局 SCSS，编辑器使用原版 EditorCreate、INI 语法及 Monaco。只截取实际渲染的业务面板。外层占位宽度由测试窗口提供，不能拿截图验收真实侧栏、系统标题栏或窗口阴影。

Electron 临时 session 禁止对外请求、文件对话框和系统权限，宿主只提供读取指定配置/日志的接口和测试文件观察。组件读取停止服务的偏好夹具，静态表使用自身公开的 items 输入。原版 Launcher 还按 OS 账户读取个人启动标记，运行时会启动 Helper/工具探测、托盘，退出经过服务关闭及 hosts 清理。FLYENV_DATA_ROOT 只限定业务数据位置；本次未启动完整 Launcher，同状态原版主窗口和 macOS 窗管仍待在专用系统账户或虚拟机重测。限定的截图与动作是组件运行证据，不能计作原版的安装、清理或服务生命周期验收。

| 页面与条件 | 原版运行 | 新版正常入口 |
| --- | --- | --- |
| Common，1519×934，英文浅色 | [宽窗面板](original-common-wide.png) | [AppKit](../v1-common-wide.png) |
| Common，860×640，英文浅色 | [窄窗面板](original-common-narrow.png) | [AppKit](../v1-common-narrow.png) |
| Common，1519×934，简中深色 | [深色面板](original-common-dark.png) | [AppKit](../v1-common-dark-zh.png) |
| Error Log，1200×800，英文浅色，同一两行日志 | [有内容](original-log-content.png) | [AppKit 业务面板](../log-content-pane.png) |
| Log，1200×800，英文浅色，缺文件或零字节 | [缺文件](original-log-missing.png)、[已存在零字节](original-log-empty.png) | [缺文件](../log-missing-pane.png)、[已存在零字节](../log-empty-pane.png) |
| Static，1200×800，英文浅色，两个已安装版本 | [宽窗表格](original-static-wide.png) | [AppKit](../static-wide.png) |
| Static，1024×630，英文浅色，两个已安装版本 | [参照尺寸](original-static-reference.png) | [AppKit](../static-reference-size.png) |
| Static，860×640，英文浅色，两个已安装版本 | [窄窗表格](original-static-narrow.png) | [AppKit](../static-narrow.png) |

## 服务页探针的纵坐标更正

原版 `src/render/App.vue` 的引导页与路由并列，标题栏固定定位。`components/Main.vue` 在 `38bb2366` 增加语言提供器后仍将模块直接放入 `#container`。Bun 和 Deno 的 `v-if` 仅在 `.main-block` 内切换页签。`style/index.scss:226` 从 `b7771b6b` 起给直属 `.main-right-panel` 留 8 点上内边距，连同 `mt-3` 的 12 点、页签高 38 点和内容区上内边距 20 点，卡片顶边为 78。原版参考图 `1796914262` 的侧栏宽约 378 像素，顶边约 105 像素，折算为 280 点侧栏时约 78 点。

`service-renderer.mjs` 旧探针沿用 `647c2b5f` 的额外容器和 18 点上内边距，阻断上述样式。现用原版 ElContainer 和空 ElAside，直接挂载业务模块。经此探针生成的历史图和日志中，常规卡片顶边偏低 10 点。旧图保留，绝对位置以复拍为准。其他探针和固定浮层需分别核对。

在 1200 × 800 英文浅色窗口回放 `--views bun-deno --bun-deno-fixtures <目录>`，实测 Bun 和 Deno 空表、两项目停止和运行三组，原版与新版卡片上边缘均在 2× 图的 y=156 像素。再用 `projectActions: true` 复测[行操作](bun-deno/project-actions/README.md)。[原记录](bun-deno/README.md)中卡片 (294, 88) 884 × 692 更正为 (294, 78) 884 × 702。项目首行 y 从 201.20 变为 191.20，更多菜单从 212.5 变为 202.5，排序浮层从 489.5 变为 479.5。环境抽屉仍在 (300, 0)，尺寸 900 × 800。

## 动作与剩余视觉差异

- Common 使用与新版验证相同的配置字节。keepalive_timeout=600、gzip=on、client_max_body_size=500m 等五项启用；四项禁用。原版 1519 宽四列、860 宽两列，允许名称省略，页脚包含两个模式与五个文件动作。点击第一项 checkbox，等待原版更新，再点源码可确认编辑器模型删除对应指令，真实配置文件保留原字节。两版的字段、行列组合相符，边框、阴影、未修改时保存按钮状态及新版附加工具仍有差别。
- Log 的三个状态均由同一个 Nginx 原版页读取隔离文件。非空时文本与新版验证字节完全一致，行号计入末尾空行，长行软折行。缺文件时原版只读 Monaco 的模型为 `No Logs`，保留第 1 行和 minimap，定位、刷新与清空都禁用。已有零字节文件时只读模型为 `""`，仍有第 1 行和 minimap，三个文件动作均启用。初次对照时新版将缺文件提示居中，并隐藏了零字节文档的缩略图。两处已修正；后续三态 AppKit 复测、相同文本与残留换行差异见[日志后审](../../../reviews/log-parity-post.md)。非空日志的数字、括号颜色、行宽及换行点须以实测 Monaco 的首行 token 和字体对照，保留已有增量读取、截断和清空确认。实测浅色数字 #098658、括号 #0431fa、正文 #000000；全局 CSS 实际将 token 的字体设为系统无衬线回退，字号 16px、行高 32px，884 点宽面板内有七个可视行。
- Static 读取 1.28.0、1.27.4 的真实隔离发行安装结果。两版均显示两项已安装和卸载动作。原版表头和数据行高 59 点，库名和无标题的进度列分配弹性空间，版本/安装/操作列保留原宽；1024 点时库名省略。新版在窄区缩减固定列、保留完整名称，进度可移到名称下方，当前行为和原因见 [静态表](../static-table.md)。原版截图裁到静态表，无 Homebrew 或 MacPorts 源操作的运行证据。

各状态的 DOM 实测值、原版编辑器只读属性、minimap、字体及颜色和表格信息记录在[运行输出](renderer.log)。

Settings 的内置模块开关和首启技术栈另有四个切片，比较相同窗口、语言、主题及选项状态。见[原版首启与模块显隐面板实测](settings.md)。

公共 Conf 的保存按钮已按原版正常文档状态恢复可按。无修改时点击或按 Cmd+S 都会进入同一个保存动作，在写入前返回，保留现有文件与服务。AppKit 的 ConfigActionsReview 观察两种操作后实际保存调用仍为 0，RedisFiles 确认切换到未修改的另一个主版本不会写入它。
