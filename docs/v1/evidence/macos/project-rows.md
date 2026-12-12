# macOS 语言项目表复验

原版固定为 `c39c72d`。先核对[公共行](../../reviews/project-and-service-rows-pre.md)、[项目环境](../../reviews/project-environment-pre.md)、[终端派发](../../reviews/project-terminal-pre.md)与[原版同数据菜单和编辑控件](original/bun-deno/project-actions/README.md)。窗口为 1200 × 800、浅色、英文，AppKit 与原版均为 2×。所有可写内容使用新数据目录。

## 表格与动作

- 首轮差异是可用宽度 882 小于 940 时表头消失，每条记录变成纵向多行。原版是七列内容总宽至少 940，保留横向滚动。新版在 882 宽时先把 Links 缩到 242，保留右侧操作。宽度低于 860 后横向滚动。常规行 49.2，快编 50.3，表头 53。在真实外壳核对顶部位置后修正了[原版探针](original/README.md)，不改 AppKit 上边距。
- `python3 tests/ui/verify-bun-deno.py --bun <1.3.14> <1.2.23> --deno <2.9.9> <2.4.5> --screenshots-dir <临时目录>` 在 yFH7ovJc 通过四个窗口。两对独立 HTTP 项目、运行状态、显式重启前后 PID 变化、同伴 PID 不变、仅改备注 PID 不变、日志、关闭和重开、原路径重选均通过。Bun 端口 49992、49993，Deno 50718、50719。该轮菜单尚未接入项目环境与系统终端，未传官方压缩包。
- 排序后行位置改变时，原先嵌套弹层曾移至窗口左上角。改按原版记录菜单项的窗口坐标，独立窗口 BBkAtcLS 拖动后面板保留原位，行顺序立即更新，文件未写，Esc 关闭后文件顺序改变。操作目标为完整列表的稳定 ID，见[后端证据](project-actions.md)。
- AppKit 附着测试在两次 press 之间曾等待 2.45 秒，实际收到两次单击。保留系统的 clickCount 判定。d5qgkgu0 通过 Tab 聚焦和键盘快编，版本列表打开、关闭、输入 65536、保留草稿、Esc 撤销和排序通过。鼠标双击仍需独立实测。选择框打开时焦点先离开输入，现以选择器打开及重新聚焦来取消失焦提交。
- `node --experimental-transform-types tests/architecture/node-project-runs.mjs` 通过重启中互斥、保留路径、停止失败不续启及终端派发不建立服务所有权。另运行同目录 project-ports.mjs 和 node-project-documents.mjs，端口范围、坏值、重复、过期成员、项目级文件修订与草稿通过。

## 项目环境与终端

- `cargo test --locked -p flyenv-application --test project_actions --test project_terminal --test wire` 在实现工作树分别通过 5、4、1 项。已有 .flyenv 只能按当前登记的固定路径读写。拒绝链接替换、越界路径、旧修订和伪造文件键。六语言共用同一接口，Bun 示例保存前后 PID 和代次不变。缺失与受保护目标只读，打开不创建也不执行。保留现有丢弃确认、草稿导入与冲突检查。导入和另存使用现有系统选择器，隐藏文件显示和另存扩展名规则与原版仍有差异。
- 系统终端派发按项目 ID 与 revision 处理，拒绝额外命令和未验证的路径。运行时与卸载互斥，进行中和已有受管进程禁止再次派发。无 PID 文件时，只说明已派发且执行结果不可得，未登记为运行中。旧的 runInTerminal 标志不影响后续启动。实测命令录参、隔离 zsh 字面量、退出排空与清理，没有打开真实 Terminal.app 或编辑器。
- 尚待目录 .flyenv 自动合并与授权登记、shell 初始化、外部 PID 文件验证、提权流程、真实外部应用、许可证跳转、完整编辑表单及独立复核。没有写入真实用户目录或系统配置。

## 原版同状态复查和修正

固定原版 1200 × 800、展开侧栏，项目表可视宽 882，总宽 940。横向滚轮移动 34 点，表头与表身同步移动 34，右端为 58。1257、1258、1259 外宽下表体分别宽 940、940、941。原先为了露出操作按钮而缩窄 Links 的方案错移整行，已撤除。现 Links 固定 300，Path 和 Comment 平分超过 780 的宽度，奇数点归 Path。原版 sort.vue 查找的 data-node-project-id 与 index.vue 实际绑定不同，未添加排序后自动居中。

复测右滚后从三点进入菜单、原地排序与关闭保存、左滚后快编和版本浮层。已有环境文件抽屉改用原版遮罩、导航与工具栏宽度。[行操作后审](../../reviews/project-actions-post.md)另追踪目录移走后停止及异常端口。损坏数字的原始文本只读回显，严格写入契约不变。当前未补系统级双击事件的原生注入。

## 安装行备注清空回归

在 667c130 上复测 `nsh test tests/ui/InstalledRows.test.tsx --target macos`，短按清空后提交仍为 friend，四次均失败。固定原版 `ServiceManager/base.vue`、`setup.ts` 与 9f8dd196 使用 clearable 输入框，Element Plus 在按下清空时阻止失焦。NSH 的 macOS 指针按下先处理焦点，随后才触发按钮动作。

初试延后保存 100 毫秒，短按通过。独立后审 note_post 指出长按与立即离页风险。新增 `app.longPress` 后旧方案实测 2/3，空草稿变成 null，输入框已被卸载。最终在编辑区用 `focusable={false}` 保留原生输入焦点，普通失焦仍立即发起保存，已撤除计时器。两轮 AppKit 各 3/3，覆盖长按清空后 Escape 恢复、短按清空 160 毫秒后仍在编辑且未写盘、提交空值和跨行保存。note_post 复核新 diff 和正反日志通过。NSH 仍提示 SVG 字体及 macOS Tokens 警告。仅验证上述交互。
