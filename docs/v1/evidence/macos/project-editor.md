# macOS 语言项目编辑器

对应 language.project-editor。先按[固定原版 PE1–PE5 前审与复拍](../../reviews/project-edit-pre.md)和 bae40f9f 补齐状态，核对原版 550 点右抽屉、顶部 55 点标题和保存、42 点输入、服务开关、版本选择、运行、端口、环境、配置、日志和 PID 的顺序。取消销毁草稿，点击遮罩不关闭。追加端口逐行输入，数字不得与主端口或已填写项重复。旧存档非数组附加值需先移除才允许新增。

## 实测

- macOS arm64，原生窗口批次 KLLqpdXK 使用与原版同一组隔离记录。新增和编辑卡片顶部依次为 117.5、388、526.5，关服务仅剩两块。出现失焦时 Esc 不关闭的问题后补了仅在表单活跃、没有输入法组合或版本浮层时生效的按键处理。复测切换启动文件、Esc 撤销、编辑时主端口 65536 与附加 04100、错误保留、指定环境文本和文件切换、配置和日志独立增行、PID 输入和取消后文件未变。
- `node --experimental-transform-types tests/architecture/project-editor.mjs` 覆盖空命令、选文件回填目录与命令、保留手输命令、主附端口冲突、隐藏服务值和选择器授权。手动输入文件路径与系统选文件分开处理。
- `python3 tests/ui/verify-node-projects.py --screenshots-dir <临时目录>` 在 FoxXx9c2 连续四窗通过。新增空白与重复端口无写入、附加前导零保存为数字、非服务保留草稿、按路径绑定真实 Node、授权上限、编辑取消、冲突保留与重读、删除、旧档字符串主端口和对象附加值显式修复、整表语法错误可重试。项目目录内原有文件未改变。文件窗口脚本初次因测试数据预置文件却没有初始化标记被拒，补齐临时根的标记后 `python3 tests/ui/verify-node-project-files.py --screenshots-dir <临时目录>` 在 0yArlaPU 通过配置保存、外部写入冲突、未授权路径拒绝、日志清空及追加读取。
- Bun 窗口 jncKxtvi 两个真实 HTTP 项目、环境编辑、日志、重启与同伴 PID、重开、ZIP 安装卸载和同路径换版通过。Deno 同批首次 HTTP 失败。原始存档证明多行文本框将五对 ASCII 连字符替换为长破折号。关闭 AppKit 输入框自动更正与自动大写，保留用户原始输入。新增实际键入命令和存盘值逐字相等的断言，不改写已经保存的命令。复测 qhbwugVR 两个 Deno 命令各保留五对连字符，2.9.9 与 2.4.5 在回环端口 59067 和 59068 均返回正确 PID、版本、目录与环境。
- `python3 tests/ui/verify-java-projects.py --java-home <JDK21> <JDK25> --screenshots-dir <临时目录>` 与 `python3 tests/ui/verify-go-projects.py --go <go1.24.5> <go1.26.5> --screenshots-dir <临时目录>` 复测通过。Java 首轮 HTTP 超时，关闭智能更正后 21.0.12.1 和 25.0.4 在 59040 与 59041 分别返回 PID 64504、64539。Go 在 59173 和 59174 分别返回 PID 65326、66809。均已关闭并核对回收。

## 边界

普通服务沿用应用监管和仅改备注不重启的既有优化，原版全表单保存会先停后启。环境文件按钮在原版声明为目录选择，实际运行时按文件读取，新版采用文件选择。配置及日志的外部写入授权仍绑定系统选择结果和当前根目录。尚未实测系统选择器、提权和外部 PID，后两者在运行时仍显式拒绝。项目目录 .flyenv 生成、跨语言目录授权和 shell 初始化独立跟踪。

Deno qhbwugVR 两个窗口最终完成重开、隔离 Homebrew 命令录参、真实 ZIP 安装与确认卸载、原位置版本替换重选、停止回收。Node hczM2W2H 另以 `python3 tests/ui/verify-node-running.py` 验证 22.23.3 和 22.14.0 命令及文件两种启动、HTTP、独立 PID、组重启及退出回收。
