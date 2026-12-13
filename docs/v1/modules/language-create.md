# macOS NodeJS、Python、Go 新建项目

基线 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 5387f4f。先对照 ui-reference 中的公共外壳与[原版两组共 42 图、终端请求与尺寸](../evidence/macos/original/language-create/measurements.md)。查原版 Nodejs、Python、GoLang 的 Index.vue 和 CreateProject.vue，Host/CreateProject 下 new.vue、project.ts、nodejs.vue、nodejsCreate.vue、version_nodejs.ts、python 和 go 目录、util/XTerm.ts、main/core/NodePTY.ts、style/index.scss。开工前 Rust 站点入口只有 PHP，三模块均无此页和操作。

| ID | 原版行为与验收 |
|---|---|
| LCR1 | NodeJS 在版本和 .npmrc 后第 5 页，Python 第 4，Go 第 4 后跟 GVM。站点更多进入 600×582 选择器，初次 PHP，依次可切 NodeJS、Python、Go。保留分段。三语言各自跨入口共享搜索、展开、目录、运行时、版本和执行状态。切换不串页。Node 已有版本、.npmrc 缺口另查，不添加空页。 |
| LCR2 | 13、13、10 个真实模板。首字母转大写，组和组内排序，默认展开，两列。联想按原始顺序，双向大小写不敏感包含。v 为 Vue、VitePress、Svelte，uv 归 U，Gin 1 匹配 Gin。外链 hover 点击只打开对应网址。中英明暗对齐 PHP 同类卡片与站点内嵌列表。 |
| LCR3 | 表单 600×346.5。目录只能通过选择器进入，支持创建与隐藏项，取消不修改。运行时可过滤，含环境项和全部安装行，显示 version-bin，提交 bin。复用已有扫描和运行中请求，不重复探测，初始默认首个安装；无选项仍可走系统。框架唯一 latest 值 *。目录和版本齐全可提交。未启动取消、X、Esc 保留输入。 |
| LCR4 | 各语言共用各自模块唯一终端任务，不能重复发起或重挂错模板。目录、程序和模板执行前重验，固定模板由 Rust 解析，调用方不可提交命令。真实 PTY、输入、调整大小、输出回放、关闭重挂、跨页、退出回收。运行和成功 75% 宽高，最小宽 600。运行中取消待任务终态回到表单，再取消才关。成功仅确定，按确定请求 Finder 打开原目录并关内层。标题 X 不打开目录。外层保留，不建站或登记项目。失败、断线、迟到与取消分离。 |
| LCR5 | NodeJS 在所选目录运行原版 npm/npx 交互命令。指定运行时才前置 bin 目录、npm_config_prefix 同目录、npm_config_cache 为用户 .npm。系统分支不覆盖。VitePress 两步，NestJS 含 sleep 1.5。代理继承。隔离替身逐项核验，覆盖路径空格、重挂与非零中断。 |
| LCR6 | Python 指定程序前置路径，Flask 切入子目录，FastAPI 需 npx，Streamlit 保护已有 app.py，uv 的下载与工具调用不得隐式执行。核对全部 13 种、多阶段、目录权限和取消，受控外部命令。 |
| LCR7 | Go 前六种执行原版模块命令并保留 main.go 源码引号，后四种按 go env GOPATH 查工具。不得覆盖既有 main.go 或跟随目标链接。用受控命令核对所有组合，普通 Go 模板另以隔离 go mod init 验证。不构建第三方软件。 |

历史 7d445fc7、b11a40b9、1ef3d3ee、d2e7e999、8dbc257f。043533fa 的 go-gvm-test.ts 153–169 检查 GVM 顺序，xterm-input-cleanup-test.ts 58–84 检查输入保密与取消回收。原版删除脚本见 885e2c2b。旧 XTerm 默认不报告非零且可能继续执行。V1 依赖失败立即停止，保留已完成步骤。项目命令是原版脚手架流程，排除额外构建或修复第三方工具。真实外部写入和安装未授权的分支用私有替身，另记待验。

独立复核补充。LCR2 联想仅由输入触发，可清除。LCR3 两个选择器都可过滤，两层均禁止点遮罩关闭。已有列表且重开时运行时为空会再选首项。已在途且列表为空原版不重复请求也不主动补选，复用同一请求结果时保留用户明确选择。LCR4 成功后关闭只重置任务和终端，保留目录与版本。三种命令工作目录均为所选目录，继承原版 Server.Proxy，指定运行时才前置 PATH。进程环境与应用设置联动分别验收。LCR6 原版 uv 先下载官方安装器再 uv init，外部安装只做替身，实装待验。
