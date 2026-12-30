# NodeJS 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## LPL1

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/index.vue)

PARITY module.node LPL1 LPL1.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d language-list 实窗用 Node、Python、Go 的项目回放七列。输入两端带空格的 Local API 命中，改小写无结果，路径和版本也能过滤。

PARITY module.node LPL1 LPL1.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 非服务行没有端口按钮或运行开关。切回各语言仍有独立搜索值，清除后看到已保存的两行逆序。

## LPL2

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ports.ts)

PARITY module.node LPL2 LPL2.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Node 主链接为 3000。弹层另有 4000 与 5000 两条 320×32 的回环地址。project-ports 将数值与字符串形式的重复端口合并。

PARITY module.node LPL2 LPL2.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 删除某附加端口后，旧点击不能再解析链接。主端口字符串、空值及越界值会产生无效标记，不能拼入 URL。

## LPL3

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/index.vue)

PARITY module.node LPL3 LPL3.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d quick_note_preserves_process_and_full_edit_restarts_with_checked_pid 对照快编前后 PID。预设快编测试确认 RoadRunner 与 Swoole CLI 同步环境而不重写全部配置。

PARITY module.node LPL3 LPL3.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d node-project-runs 的终端重启需要新修订的显式回执。无运行服务、等价输入、后台动作均不能借此申请终端。

## LPL4

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/sort.vue)

PARITY module.node LPL4 LPL4.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 三种语言各核对 14 个按纵坐标排列的菜单项。拖动位置后，worker 已排在 API 前，关闭时才在磁盘看到这个顺序。

PARITY module.node LPL4 LPL4.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未配置文件时没有配置项，非 Node 不出现 package 项。预览期间读取的磁盘顺序没变，关闭后逐字段比较仅顺序变化。

## LPL5

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ASide.vue)

PARITY module.node LPL5 LPL5.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Node 两个真实 HTTP 项目经行操作和侧栏整组重启，过滤隐藏的另一行也产生新 PID。退出后两个端口都关闭。

PARITY module.node LPL5 LPL5.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d node-project-runs 的重复请求、停失败及部分失败分别断言。仅已派发的有效主端口参与去重，两条坏记录的占位 0 不互相遮蔽。

## LPE1

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectEdit.vue)

PARITY module.node LPE1 LPE1.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d language-editor 在 900 与 1200 窗口测到 550 宽编辑区、顶部 55、备注高 42、命令框高 120，滚动到底部能读到 PID。

PARITY module.node LPE1 LPE1.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Node、Python、Go 的草稿均先改备注再关闭，磁盘登记逐字节未变。非服务时隐藏的命令在重新勾选服务后仍在。

## LPE2

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectEdit.vue)

PARITY module.node LPE2 LPE2.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 新增项目先显示系统默认，再按版本和二进制路径选择，保存后校验 binVersion、binBin 和 binPath 三项，重开可改回默认。

PARITY module.node LPE2 LPE2.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d node-projects 检查项目绑定与全局当前安装互相独立。坏行不会获得安装凭据，编辑取消也不提交选择。

## LPE3

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectEdit.vue)

PARITY module.node LPE3 LPE3.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 新增 Node 默认启用服务、关闭 sudo，主端口 3000。输入 bin/launch 后命令栏得到 ./launch，项目目录保持所填值。

PARITY module.node LPE3 LPE3.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 再次在命令和文件之间切换，已有两行命令与文件路径各自保持。project-editor 还检查了绝对路径、跨盘符和原快照不变。

## LPE4

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectEdit.vue)

PARITY module.node LPE4 LPE4.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 重复 4000 使错误留在抽屉，修成 04100 并删除另一项后能保存，重开显示 4100。1 和 65535 在数字边界内。

PARITY module.node LPE4 LPE4.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 重复时登记字节和 .flyenv 都未写。project-ports 拒绝空白、0、指数、负数、十六进制、小数及 65536，旧损坏端口不会变成合法值。

## LPE5

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectEdit.vue)

PARITY module.node LPE5 LPE5.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 同一草稿往返指定文本、文件、无环境，再恢复文件。重开能读到 app.env、Settings、api.log 与 api.pid。

PARITY module.node LPE5 LPE5.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 新增后删第二项不移除第一项。普通原版 chooseRoot 选择目录的行为与两种预设的文件模式分开，已有路径不因切换环境模式丢失。

## LPE6

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/Project.ts)

PARITY module.node LPE6 LPE6.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 运行中项目完整编辑经停服、提交、重启，PID 已更换。修订在探测中变化时原进程保留，重新打开可读到已保存项。

PARITY module.node LPE6 LPE6.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 快编备注没有重启。交互预检和保存后的终端使用同次意图，未取得回执不能重放。仅通过受控终端边界验证授权，不操作系统提权。

## language.project-rows

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/index.vue)

PARITY module.node language.project-rows language.project-rows.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 三套菜单实测顺序及各语言 IDE 差异。project_actions 在捕获的打开请求中检查传给目录、终端和编辑器的登记路径。

PARITY module.node language.project-rows language.project-rows.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 扩展由 provider 提供，派发错误能返回调用方。未登记目录不作为任意外部命令，未启动用户的第三方 IDE。

## language.project-editor

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectEdit.vue)

PARITY module.node language.project-editor language.project-editor.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 完整 Node 新增校验目录、启动模式和端口，保存后整项比较含隐藏字段，并在编辑器再次打开。专属预设另验。

PARITY module.node language.project-editor language.project-editor.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无效新增留在表单，不产生文件。node-projects 在另一写者更新后保存旧草稿失败，已有磁盘记录得以保留。

## language.project-license

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/index.vue)

PARITY module.node language.project-license language.project-license.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Node 未激活时第三个项目保存后，添加按钮显示免费上限，点击打开许可设置。project-license 检查模块独立计数和新增复核。

PARITY module.node language.project-license language.project-license.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 锁定时不显示扩展创建按钮。取消和失败未产生新记录。已有项目仍能编辑，切换模块或迟到的授权结果不转移额度。

## language.project-environment

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/Project.ts)

PARITY module.node language.project-environment language.project-environment.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 绑定变化和完整保存触发 .flyenv 更新，快编备注不改文件。shell 测试确认先写项目环境，再申请相应的目录授权。

PARITY module.node language.project-environment language.project-environment.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 链接、读失败或换目录时不向错误地址写入。多语言共用同一目录时保留其他登记，取消或恢复请求过期不会扩大权限。

## language.project-runtime-env

[独立前审](../../../../reviews/language-runtime/shared-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/LanguageProject/index.ts)

PARITY module.node language.project-runtime-env language.project-runtime-env.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实 Go、Java、Python 和 Dart 子进程分别回报选定工具链、项目目录与局部环境。managed_environment 检查当前来源与带等号、引号的值。

PARITY module.node language.project-runtime-env language.project-runtime-env.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 切换来源不带入旧设置。子进程只使用该项目环境，另一个并发项目保有自己的解释器和输出。

## language.project-shell

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Tool/init.ts)

PARITY module.node language.project-shell language.project-shell.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d project_shell 在隔离的 Mac 家目录检查 .zshrc 和目录授权，多个语言对同一目录独立登记，重开仍可用。

PARITY module.node language.project-shell language.project-shell.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 目录换址只撤销旧引用。拒绝、文档变化或损坏列表均不能授予新的目录，既有其他授权不丢失。

## language.project-env-picker

[独立前审](../../../../reviews/language-runtime/shared-files-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectEdit.vue)

PARITY module.node language.project-env-picker language.project-env-picker.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Node 和 Java 的环境路径选择得到临时目录，RoadRunner 与 Swoole CLI 得到指定的 Runtime-Input.ini。回填后实窗读取值。

PARITY module.node language.project-env-picker language.project-env-picker.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 各连续取消两次均保留 before.env，项目目录未变。最终取消草稿后未写 .flyenv，所选输入内容仍是 value=1。

## language.project-save-panel

[独立前审](../../../../reviews/language-runtime/shared-files-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Conf/setup.ts)

PARITY module.node language.project-save-panel language.project-save-panel.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 项目配置和环境分别在原目录与另一个私有目录另存，AppKit 实际产生 apache-custom.ini 与 apache-custom.ps1，读回编辑后的文本。

PARITY module.node language.project-save-panel language.project-save-panel.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 取消和拒绝覆盖保留原目标，确认才替换导出文件。选择后下次面板目录分别校验，另存不改登记源和导入源。
