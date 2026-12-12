# macOS 项目 .flyenv 自动生成独立后审

**APPROVED** · E5 代码复审通过，修正后的 AppKit 复跑待补。审查人 `/root/consul_post`。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，首轮审查 Rust `4518f3a` 真实变更，复审独立工作树 `f6b8f8d` 修正。先重查原版调用、修复与历史断言，再对照[项目环境前审 E5](project-environment-pre.md)与[原版回放](../evidence/macos/original/project-directory-env.md)。范围为已接入公共项目表的 macOS 客户端。E6 目录授权和 shell 初始化、E7 服务进程环境及各语言专属功能单独验收。

## 首轮发现与复验输入

1. **完整表单不能修复原绑定**。原版 `src/render/components/LanguageProjects/ProjectEdit.vue:590–606` 对通过校验的未变更表单也回传数据，`Project.ts:184–209` 在完整表单保存后调用 setDirEnv。`index.vue:575–609` 只在快编时对普通语言按程序变化判断。首版 `crates/core/src/language_projects/mod.rs:399–415` 统一按路径或绑定变化判断，导致首次写失败或外部移除后，重新提交相同版本不能补回文件。须覆盖同绑定完整保存重试成功、备注或端口快编不改文件、备注编辑不更换已有服务 PID。
2. **登记目录被替换**。首版 `save_project` 在读取旧行前调用 `validate`，先将路径规范化。将已登记的 A 移走后以指向 B 的软链接代替，提交仍为 A 的旧行，单改备注也可能登记到 B、写 B 的文件并为运行项目触发重启。原有 `project_actions.rs:365–368` 仅测试抽屉读取。须在任何停止或写入前拒绝被替换的原登记路径，旧行、B 和原 PID 不变。显式更换项目路径应继续可用。
3. **数据目录只读**。首版新增在 `current_snapshot` 读校验后先写项目文件，再由 `files.rs:289–294` 检查登记清单可写性。现有 `projects.json` 可读不可写时，可能在未登记的项目留下导出行，再次添加又生成不同 ID。应在可预见的登记存储失败时先阻断。与原版后续 shell 初始化失败仍可能留下已写文件的情形区分。首轮三项均由代码审查定位，随后的故障复现及复验日志见下。

## 三项复审结论

- **完整保存已区分**。`ProjectEditor.tsx` 经 `ProjectStore.ts`、`Module.tsx` 显式传入 `fullEdit: true`。快编与旧客户端请求默认 false，删除也传 false。TS、JSON 契约与 Rust Save 同步。完整保存每次走写入流程。修复夹具先让 .flyenv 位置为目录，新增有警告。移除该目录后快编备注仍无文件，完整保存重新生成，同版本再保存未重复追加。
- **替换路径已拦截**。`save_project` 保留请求原路径，若与旧登记相同而规范化后不同，返回 ownership，先于提交或停止。扩展的运行测试核对临时服务存活、清单不变、替换目录无新文件。移除软链接后仍能按原登记身份停止。主动选择不同目录不触发这条拒绝条件。
- **数据就绪已前置**。`files::save_private_config_after` 在完成登记清单的权限检查、编码、大小检查、临时文档写入和 sync_all 后才调用生成步骤。生成后仍校验修订再发布。只读清单复测保留修订，项目目录没有导出行。未保证两个不同文件的原子提交，若外部在生成后、最终发布前改变登记清单，已写文件仍可能保留。后续 E6 需区分两个阶段。
- `/tmp/flyenv-forms5-red.log` 初测 11 项通过、3 项失败，分别为不识别 fullEdit、替换路径错误未被拒绝及只读清单留下文件。`/tmp/flyenv-forms5-core.log` 修后 14 项全部通过。`/tmp/flyenv-forms5-clippy.log` 显示 core 检查完成。`git diff 4518f3a..f6b8f8d --check` 无错误。

## 行为对照

- 原版 `ProjectEdit.vue:375–394,436–470` 用系统版空绑定或已安装版本完整程序路径。`Project.ts:271–292,347–371,434–519` 新增先检查就绪，再按模块处理配置与文件。首次系统版创建零字节，首次指定版本写 zsh 首行及带项目 ID 的 PATH，按安装根、bin、sbin 顺序，无尾换行。已有文件不补首行，切回系统移除本项目行。原版删除不删此文件。已复核 `42dce943` 和 `f84aed13` 的新增就绪及停失败保护、删除前 `043533fa:scripts/site-data-directory-test.ts:37–47` 和固定版 `scripts/renderer-operation-boundaries-test.ts:430–475` 的顺序与分层断言。
- Rust `environment.rs` 由受信运行时提供路径，校验项目 ID、绝对目录、路径分隔符与 shell 引用字符。首次创建采用不可覆盖的临时文件。已有文件按私有文件校验、严格解码、修订比对及原子替换。拒绝链接、保护目录和无法读取的内容。原版对子串、空白行和普通读取失败返回空串的处理可能损失用户内容。新版仅替换以所属标记结尾的 PATH 导出，保留其他标记及手写内容，候选缺失不抹去旧行。只处理文件，不执行项目内容或另装依赖。
- `documents.rs::save` 与自动写操作均按项目锁再进同一进程内的 EDIT 互斥区。不同语言共用工作目录时串行读取、合并及落盘。编辑器修订还绑定文件身份。服务调整走 `run::commit_registration`，先按登记 ID 串行，等停止时不持有文件互斥锁，停止失败不提交。提交后只恢复原先运行且仍为服务的项目。单改备注保留 PID。启动失败由服务状态返回。原版 macOS 分支提示文件错误并继续登记，Rust 对已提交行通过 `environmentError` 单次通知，后续列表不重复携带。不得将这一警告解释为新目录已获授权。

## 实测记录与限制

- 独立运行 `node --unhandled-rejections=strict tests/parity/verify-original-project-env.mjs ../FlyEnv` 通过。使用清空的进程环境，HOME、TMPDIR 和 ZDOTDIR 均指向 /dev/null。原版 Project、RoadRunner 及计时方法由固定提交转译，文件、存储和控制器为内存替身。没有执行用户文件或修改用户配置。
- 核对 `/tmp/flyenv-ev5-main.log` 的 core 12 项通过及开发检查完成。四项 E5 测试覆盖生成与移除、软硬链接告警、私有 zsh 字面路径、跨语言并发与坏编码保留。`/tmp/flyenv-e5-integrate.log` 中许可 2、Node 6、项目动作 5、JS 3 项通过。双 Node 前台与 Bun/Deno 绑定进程两项标注 ignored，不能计入此日志的实跑。上述为已有日志复核，未另起 Cargo 或 NSH。
- `/tmp/flyenv-js-appkit.vsOAhvjh/run.log` 对应含 `4518f3a` 的窗口测试，Bun 1.3.14 / 1.2.23 及 Deno 2.9.9 / 2.4.5 均到达 PID、重开与升级复验的最终通过标记。对照该提交的 `tests/ui/verify-bun-deno.py` 断言，首次两个绑定分别生成指定路径及 ID，外部移除后打开抽屉未创建，手动保存后快编备注不改内容或 PID，同路径程序升级后重选保留手写行、恢复对应导出。此轮没有运行 `f6b8f8d` 新增的窗口断言。下一轮应在隔离目录中运行同一脚本，核对删除首个正在运行项目的环境文件后，仅改完整表单备注即能按原内容重建且 PID 不变。冷启动后立即保存的扫描时序、独立 Node 窗口以及最终发行包还需分开验证。
