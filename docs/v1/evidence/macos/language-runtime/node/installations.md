# NodeJS 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## language.runtime-table

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.node language.runtime-table language.runtime-table.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 16 个入口的 1200、800、1480 三组实窗均进入已装表，版本是不可触发的文本，路径、备注、环境、别名、操作顺序与原版核对。

PARITY module.node language.runtime-table language.runtime-table.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 行菜单没有服务启停、版本切换或额外打开项。空偏好首次确认才记录有效候选。已有及失联的显式路径未被点击前操作替换。

## language.runtime-directories

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/customPath.vue)

PARITY module.node language.runtime-directories language.runtime-directories.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 原版自定义目录的实测样式覆盖了 600 的属性。原版与 Native 在 1200 窗口右缘均为 850。Node、Gradle 经 AppKit 增换删并在关窗后刷新。

PARITY module.node language.runtime-directories language.runtime-directories.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 每次取消两次均未改文件，关闭未编辑的弹窗也不改偏好。移除后目标行消失，替换只保留新目录。Maven 与 Java 另作对照。

## language.runtime-notes

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/util/InstalledVersionNote.ts)

PARITY module.node language.runtime-notes language.runtime-notes.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 已装行以铅笔进入备注编辑。Node 使用原来的路径备注后，保存转换为含模块、实际版本、二进制和安装根的完整键，重开能读回。

PARITY module.node language.runtime-notes language.runtime-notes.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在 16 个模块三种窗口输入 do not persist 后按 Esc，文件字节未变。相同二进制换版本不会继承另一版本的新键，临时失联记录保留。

## language.runtime-menu

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/EXT/index.vue)

PARITY module.node language.runtime-menu language.runtime-menu.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗三点菜单中 PATH 在前、别名在后。command-environment 中并发八次读取合并为一次，控制时钟验证 60 秒冷却和 20 秒超时。

PARITY module.node language.runtime-menu language.runtime-menu.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 读取失败保留已有修订并允许重试，写入不被晚到读取覆盖。菜单没有额外 command-open，退出不提交路径写入。

## language.runtime-path

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Tool/path.ts)

PARITY module.node language.runtime-path language.runtime-path.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 隔离 Ruby 窗口经菜单切换受管 PATH 并移除。profiles 复核 Java、Gradle 的 HOME 和路径顺序，Python 另验私有启动器。

PARITY module.node language.runtime-path language.runtime-path.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 同目录不同程序不能互相撤销。默认数据根需要同意，替换文件后凭据失效，失败重试保留用户导出及既有提交。

## language.runtime-alias

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/EXT/alias.vue)

PARITY module.node language.runtime-alias language.runtime-alias.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Ruby 在隔离 Bash 和 Zsh 下以别名执行原始程序，回读空参数、带空格参数和星号。重开后重命名、取消和确认删除均实测。

PARITY module.node language.runtime-alias language.runtime-alias.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无效名称、全局冲突、陈旧行或被替换的 wrapper 不会覆盖无关文件。写入账本失败回滚，删除只回收这一项的包装程序。

## language.runtime-note-refresh

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/core/Module/Module.ts)

PARITY module.node language.runtime-note-refresh language.runtime-note-refresh.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d scheduling 的实际偏好控制器处理普通刷新与 Homebrew 保护请求，三次等待合并成两次扫描。保护阶段记录写入次数不变。

PARITY module.node language.runtime-note-refresh language.runtime-note-refresh.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 有效 A 变成错误行时界面回退到 B，显式路径 A 与原版本备注仍保留。未证实删除的离线项不执行原版的全量清理。

## node.runtime-note-removal

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Nodejs/default/setup.ts)

PARITY module.node node.runtime-note-removal node.runtime-note-removal.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 使用官方 Node 24.14.0 与 22.14.0 安装包，切回 24 后卸载 22。用户确认后读取 preferences，目标完整键已移除，重开后仍如此。

PARITY module.node node.runtime-note-removal node.runtime-note-removal.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 取消时四个备注全在。提交后保留同路径旧版、同版本另一根和当前版本三项，当前 24 的可执行文件与受管链接均完好。

## language.runtime-issue-rows

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.node language.runtime-issue-rows language.runtime-issue-rows.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d node-installed 和 maven-installed 覆盖真实探测失败与无可用版本，坏行仍能打开备注并按空版本保存。dotnet-static 另核对目录回退。

PARITY module.node language.runtime-issue-rows language.runtime-issue-rows.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无验证凭据的行不能启用别名或获得受管环境。相同路径的成功版本与诊断备注不串用，失效扫描缓存不授权新写入。

## language.runtime-note-compatibility

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/util/InstalledVersionNote.ts)

PARITY module.node language.runtime-note-compatibility language.runtime-note-compatibility.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实际控制器把旧路径键第一次编辑转换为去空白的四项键，另一路及未知项保留，原路径的升级版本能单独编辑和读取。

PARITY module.node language.runtime-note-compatibility language.runtime-note-compatibility.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 清除诊断备注不影响正常版本。未经核验的版本不能领取同路径旧注释。未启用运行时选项的调用仍读写原路径键。
