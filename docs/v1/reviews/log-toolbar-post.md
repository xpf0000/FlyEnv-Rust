# W1 共享日志工具栏独立后审

审查冻结提交 1c37046147ea8ddb2be0520e4348a7f84ab748a8，原版固定 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。对照 Git 源码、已完成 AppKit 命令和六张实际截图。本次只读，未启动 GUI、重新跑测试或修改工作树。

## 结论

普通模块日志的三枚默认工具栏通过。原版 Log/tool.vue 顺序为 FolderOpened、Refresh、Notebook，顶部 600ms 提示。冻结新版沿同一顺序使用原图标和 fileTool 提示。普通卡包含卡头与无卡头的调用方式，三枚均固定 52×32、间隔 12 点，底栏 69 点。Nginx/Redis 默认卡的旧第四枚 Reading tools 已移除。窗口与三态证据如下。

| 行为 | 独立核对 |
| --- | --- |
| 缺文件 | 原版和实际 NSH 图都有第一行号、No Logs 和三枚浅色禁用动作。生产脚本等待三个按钮都 disabled，后续创建文件能恢复。 |
| 零字节 | 两图保留第一行和编辑器区域，无 No Logs。三个动作都启用。冻结 LogReader.test.tsx 在 900×600 的 AppKit 探针分别断言三个控件 52 宽以及第四按钮不存在。 |
| 非空 | 同一两行 fixture（包括中文和重复长行）显示彩色内容、行号、三个启用图标。原版 7 个可视行，当前实拍 AppKit 6 个，首折行处原版 3 个 repeated，当前 6 个。相同逻辑行号没变。生产脚本随后执行位置、刷新、取消清空、实际清空，断言 error.log 为零字节、access.log 内容保留。 |
| Cmd+F | 冻结组件绑定 Cmd+F 打开现有阅读工具，保留 Next、Copy、Follow 与路径。新增关闭按钮。实际 AppKit 探针在拒读恢复后按 Cmd+F 找到搜索框、点击关闭后搜索框消失。此轮没有用该探针断言查询下一处和实际系统剪贴板。 |
| 样式边界 | 两组生产卡的截图尺寸为原版 1768×1400、NSH 1768×1404，2× 设备像素，卡顶 y80 / y78，底缘一致。三枚工具可与原版直观逐一对照。新证据是浅色外壳与深色编辑器，早先固定原版三图是浅编辑器，两者不能作为同主题正文验收。生产 verifier 只写模块显隐文件，保留新配置默认 vs-dark，这和原版 ConfigManager.ts:200–204 也默认 vs-dark 一致。保留产品主题语义。若需完全配对，应在隔离截图夹具里明确指定相同 editorConfig。 |

原始材料为 docs/v1/evidence/macos/log-toolbar/{log-content-pane,log-empty-pane,log-missing-pane}.png，分别与临时运行目录的同名图片 cmp 全部相同。旧原版实拍在 docs/v1/evidence/macos/original，用户 ui-reference 的 1796914359.webp 是有不同真实内容的原版图，1796914348.webp 是未修订的新版空态。新证据日志 /tmp/flyenv-phb.BObkFnex/w1-log-toolbar/shared-log.log 收录 3/3，nginx-file-log.log 1/1，redis-files.log 1/1 为 Redis 常用设置换版本测试，不能用它声称正式 Redis 日志页已新跑视觉。Finder 行为这次调用过真实 app 路由，截图和日志未测 Finder 选中项。历史包的独立 Finder 证据保持有效。用户可见的 no Logs 分支、增量 read 与 clear identity 无本次 diff 变动。普通模块通用工具栏通过。深浅编辑器配对、缩略图拖动和项目抽屉依各自工作包继续验收。

## NSH 0.8.1 软折行定位接口

- 用 Editor.onScroll 的 offset.y、size.height、contentSize.height 构建原生滑块对应关系。nsh-base editor/controller.rs:1500–1531 根据垂直 scroll 的实际布局 report；soft wrap 时 x 固定为 0，contentHeight 来自 view.rs:106–126 的实际内容。拖动按 rail thumb 可走距离比例映射至 max(0, contentHeight−viewportHeight)，本帧的 offset 不由文字长度或逻辑行数推断，重新折行/缩放后的实际事件更新。offset 由 hooks.rs:592–601 的 setScrollOffset 设置，保持现有选择与折叠，不引入 revealPosition 的解折叠副作用。越界 clamp 后调用，开始拖动时保留偏移和比例，变尺寸时限制当下总范围。
- 可从原生 API 获取准确的软折行小范围几何。EditorRef.rangeBounds(start,end) 在 hooks.rs:573–589 和 state.rs:1722–1766 基于真实 DisplayMap，返回覆盖范围每个有宽度的显示行的 editor-relative bounds。不是仅取已渲染 viewport 的行。把 bounds.origin.y 加同一代 scrollOffset.y 转成内容内部 y，再依据 geometry.height 将目标居中与 clamp。空范围返回原生零宽 caret box；包含空行的非空范围不返回零宽行，折叠内的空范围会映到 fold header（display.rs:1035–1050）。如移除 folded 行的预览，使用 onFoldChange 驱动逻辑隐藏，不猜测几何缺口。读取返回异步时 guard 当前文档、OS layout、位置请求代次，避免测旧布局后滚动。
- visibleRange 经过 hooks.rs:317–337,603–614 从真实 row_at_y 返回首/末显示行逻辑行与列，可用来证实长行内部的软折行移动。同一逻辑行可以 start.line 不变而 start.column 改变。直接用一条“首逻辑行”信号判断滚动会遗漏这种现象。
- 0.8.1 没有专供 TSX 的可反查全局 display-row→逻辑行/列 API，也没有公开整份 minimized map。rangeBounds 能桥接指定范围，但返回框不带行/列元数据，遍历分配取决于请求覆盖多少显示行。拖动逐帧只使用原生 offset；若缩略图点击要精确落到某条逻辑行，用单点 rangeBounds。若需要点击某条极长行中第几个软折行，可请求该行的小范围逐 row bounds，再以目标 frame 的实际 y 落点；不建议每一帧或每次 append 穷举全文范围。预览 Canvas 仍若按 64 字符截断，文本绘图仅是缩略表现，不能用它当作实际换行位置的坐标来源。
- 有辨别力的 AppKit 用例使用长到跨屏的同一条逻辑行，混合短行、空行、CJK 与 emoji，在合法 800 折叠和 960 展开触发重排。拖动后断言原生 scrollOffset.y、visibleRange.start.column、选择文本不变、尾部到达 contentSize−size；另核 hover、thumb min height、无滚动时无 thumb、离开后指示消失。拖动验证不能只比较行号。可以把 rangeBounds 的点坐标作 AppKit 外部断言。以上为所装 0.8.1 源片段核对，没有声称新缩略图已运行。

相关源路径为本机 Cargo registry 下 nsh-base-0.8.1/src/editor/{hooks,state,display,controller,view}.rs，生成 TS 契约见 .nsh/types/nsh/base.d.ts:4063–4073,4226–4227。
