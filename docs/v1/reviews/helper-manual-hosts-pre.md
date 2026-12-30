# 手动打开、编辑及保存系统 Hosts 的帮助程序独立前审

## 依据与范围

2026-12-28，北京时间。独立前审 `/root/pre`。按本次分工，先单独从 `../FlyEnv` 的 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 提取行为，`git status --short --branch` 显示 `master` 工作树干净，`git rev-parse HEAD` 与固定提交一致。下文路径均相对原版。已将入口、失败文案、平台分流和反例先发给实现方。本次未使用新版实现、主清单或后审结论来推导需求。Rust 任务起点、原有工作区改动与正式路径差异仍由本轮工作包另核。

本审查只覆盖用户在站点页打开系统 Hosts、定位文件、编辑、手动保存时与帮助程序和 Windows 权限选择的交互，以及后续自动补写可能影响草稿的边界。关键断言是读取失败时即使随后安装成功，也不得提交空文件、把报错文字写入系统文件、重放原稿或用未展示的外部内容当作下一次保存基线。

## 独立行为清单

| 编号 | 正式动作 | 可观察断言 |
| --- | --- | --- |
| MH01 | 站点页打开系统 Hosts | PHP 和 Tomcat 顶栏都可打开。写入开关关、未激活、无站点时也有按钮。更多菜单中的自定义文件、复制文本与这个入口分开。 |
| MH02 | 展示、定位及关闭 | 右侧 75% 抽屉，标题区可关闭，底部只有在文件夹中显示及保存。定位固定系统文件，不再读文件、不保存、不提权。关闭不自动提交，重开读取新快照。 |
| MH03 | 首次读或保存后重读 | 成功才创建可编辑实例，真实空文件有效。读取拒绝、缺失、读回失败清除旧编辑器，保留抽屉，公共错误仅含本地化路径提示。尚无编辑器时点保存无动作。 |
| MH04 | Unix 读写与授权 | macOS、Linux 使用已有签名帮助程序的专用读和全文替换。普通账户即便可直接读也走该通道。确认为安装前不可用时可另触发一次帮助程序确认，当前读写仍失败。 |
| MH05 | Unix 保存时序 | 按钮或编辑器内 Ctrl/Cmd+S 进入同一写入。写入期间防重、可继续输入。保存成功即发成功提示，随后仅活跃抽屉重读。真改变才在 macOS 尽力刷新 DNS。 |
| MH06 | 并发及冲突 | 继续输入不能被读回覆盖。只接受用户看到或刚提交的盘面对应摘要。摘要缺失、盘面改变、路径替换均不拿最新摘要自动重试。失败保留现有编辑内容，重读失败按 MH03。 |
| MH07 | Windows 严读与普通写 | 用系统实际 Hosts 路径，普通读写成功不取令牌、不选权限。只有拒绝访问可分流至特定动作。写入必须收到明确成功。手工保存成功无 Unix 式回读、无 DNS 刷新。 |
| MH08 | Windows 首次权限和失败 | 选择原因只携动作及目标，普通权限仍拒绝才进入已选方式或首次选择。取消、未就绪、明确失败和未知结果保留业务失败，不自动换方式或重放写入。 |
| MH09 | 提示与恢复 | 区分读失败、写失败、写成功后重读失败、用户拒绝授权。帮助程序确认或安装终态与当前操作分开，不能用其中一个结果替代另一个。 |
| MH10 | 自动补写与退出 | 安装成功后按保存的站点配置更新托管区，手工全文从未进入待重试列表。退出等已受理的 Unix 编辑收尾，清理只处理托管块。 |

## MH01、MH02　正式入口与视觉基线

`src/render/components/Host/Module.ts:5–12`、`aside.vue:1–25` 注册站点模块 `hosts`，从 `/hosts` 进入 `Index.vue:1–105,131–175,177–209,318–322`。主面板 `soft-index-panel main-right-panel` 的 `top-tab mt-3 flex items-center gap-2.5` 内按顺序为项目类型下拉、添加与更多按钮组、`base.openHosts`、启用及按条件出现的 IPv6 开关。添加的授权限制和开关保存中的禁用逻辑没有套到打开按钮。点击 `openHosts` 懒加载 `./Hosts.vue` 并通过 `src/render/util/AsyncComponent.ts:5–48` 在窗口正文挂载。

更多菜单的 `host.hostsOpen` 只定位 `BaseDir/app.hosts.txt`，`host.hostsCopy` 复制站点别名生成的 IPv4 文本并提示复制成功。两者均不读取系统 Hosts，不应切换为帮助程序全文编辑。`HostsSettingsController.ts:12–76` 的开关还要求 `code=0` 且 `data=true` 才保存偏好，有单独的部分失败 warning。这套偏好提交逻辑也不属于手工保存。

`src/render/components/Host/Hosts.vue:1–37,70,105–165`、`src/render/style/index.scss:226–232,244–249,527–585,2636–2641`、`light.scss:326–341`、`dark.scss:114–129`。

- `el-drawer` 配置宽 75%、去默认头、关闭销毁，沿用默认从右侧展开及遮罩、Esc 关闭行为。未额外指定未保存确认或忙时禁止关闭。抽屉正文内边距为 0，`host-vhost` 占满宽高，纵向排列。标题栏 `nav pl-3 pr-5` 高 55px，左侧整个区域可点击关闭，`delete.svg` 为 24px、内距 3px，悬停色 `#fdab1f`，后接 `ml-3` 标题。暗色页面 `#1d2033`、标题栏 `#282b3d`，浅色用公共主背景和 surface。
- 中部 `main-wapper > .block` 占剩余区域，溢出交给编辑器。底部 `tool` 高 60px，水平内距 20px，左侧按钮组先 `FolderOpened` 后 `save.svg`，图标类均为 `w-5 h-5 p-0.5`，上方 tooltip 延迟 600ms。无另加的路径栏、刷新按钮、加载说明或页内报错标签。打开图标始终可用，调用 `shell.showItemInFolder(configpath)`，见 `src/render/util/NodeFn.ts:213` 和 `src/main/core/AppNodeFn.ts:459–461`。
- `src/render/util/Editor.ts:22–79` 提供 `EditorConfigMake(content,false,'off')`，默认语言 ini，可编辑、自动布局、关闭自动换行、不滚过末行、保留概览尺边框。字体用 `setup.codeFont` 或 Menlo、Monaco、Courier New、monospace。`src/main/core/ConfigManager.ts:200–204` 的初始配置是 vs-dark、字号 16、行高参数 2.0，`src/render/store/module/EditorConfig.ts:9–17` 的构造值是 auto，`src/render/store/app.ts:207–208,244–246` 用持久化配置覆盖。仅 auto 时按应用或系统主题选择明暗。`yarn.lock` 锁定 Element Plus 2.14.4 和 Monaco 0.55.1，控件默认样式与快捷键仍待同状态运行核对。
- 编辑器挂载和读取可能任意先到，`configLoaded` 与容器就绪共同控制初始化，已有实例用 `setValue` 更新。编辑器内绑定 `KeyMod.CtrlCmd | KeyCode.KeyS`。点击关闭只改显示，`closed` 后卸载，`alive=false`，销毁编辑器。保存动作未被当成抽屉提交或关闭。老抽屉读回不得重建新实例。原共享 `EditorDestroy` 还会遍历全局模型，属于跨编辑器干扰风险，原生适配应按实例回收。

| 词条 | 中文 | 英文 |
| --- | --- | --- |
| `base.openHosts` | 打开hosts | Open hosts file |
| `base.hostsTitle` | 系统Hosts | System Hosts |
| `conf.open` | 在文件夹中显示文件 | Open File |
| `conf.save` | 保存文件 Ctrl + s | Save File Ctrl + s |
| `base.success` | 操作成功 | Success |
| `base.hostsReadFailed` | {path} 文件读取失败, 请查看文件是否存在, 文件权限是否正确 | Failed to read the file {path}. Please check whether the file exists and whether the file permissions are correct |
| `base.hostsSaveFailed` | 系统Hosts保存失败, 请查看文件是否存在, 文件权限是否正确 | System Hosts file failed to save. Please check whether the file exists and whether the file permissions are correct |

来源为 `src/lang/{zh,en}/base.json:3,42–46,53`、`conf.json:4–5`、`host.json:11–12`。macOS 提示原文同样为 Ctrl + s，实际绑定为平台主修饰键。公共消息用 `src/render/util/Element.ts:5–35` 和 `src/render/style/index.scss:367–389` 的成功或错误样式，可关闭、滚动、选择、换行，保留外层业务说明。

## MH03 至 MH06　Unix 操作及用户输入的归属

### 读取、保存与回读

`src/render/components/Host/Hosts.vue:52–103,125–159`、`UnixHosts.ts:7–53` → `App-Node-FN/host/readHosts`、`replaceHosts` → `src/main/core/AppNodeFn.ts:682–698` → `src/fork/module/Host/UnixHosts.ts:5–88` → `src/fork/Helper.ts`。

1. setup 就发读取。主进程调用 `Helper.send('host','readHosts')`，快照含 content 与 digest。macOS 显示 `/private/etc/hosts`，Linux 显示 `/etc/hosts`，取自 `src/shared/PlatFormConst.ts:1–3`。读取失败且仍存活时置未加载，销毁并清空编辑器，调用 `MessageError(base.hostsReadFailed({path}))`。错误字符串只传消息层，不注入编辑器。保存按钮的禁用条件只有 `unixSaving`，编辑器不存在时点击直接返回。
2. 保存取点击时的整段编辑器值及对应旧摘要。`UnixHostsEditor` 为共享控制器，已在保存时第二次调用返回 false，不排队、不另报错。仅保存按钮显示忙且禁用，可继续打字、定位或关闭。主进程 `replaceUnixHosts` 拒绝缺原摘要和退出中新编辑，串行等先前写入，传 `host.replaceHostsContent({content,digest})`，不由 UI 提供文件路径。
3. 成功 IPC 回 `code=0`。即使 Helper 返回 `changed=false`，也发 `MessageSuccess(base.success)`。失败只发保存错误，返回 false，保留界面和草稿。`finally` 释放保存状态。成功时只有仍存活才 `getConfig(submitted)`。因此成功提示在重读之前，重读阶段不再由保存锁覆盖。关闭窗口没有撤销已提交写入，控制器终态提示仍可出现，已经卸载则不再回读。
4. 重读成功调用 `reconcileUnixHostsSave`。比较的是提交文本、此刻编辑器内容、重新取得的盘面全文，不能以“写入曾成功”直接接受后来变化。若重读失败，用户可能先见保存成功再见读取失败，旧编辑器销毁，不能继续保存旧版本。原版这里可能丢弃等待期间新增草稿，迁移若与既有数据保护冲突，保留保护并明确差异。

| 读回时情形 | 展示文本 | 下次提交摘要 |
| --- | --- | --- |
| 草稿仍等于提交值 | 本次读回的实际内容 | 新快照摘要 |
| 草稿已改，读回内容等于提交值 | 继续输入的草稿 | 新快照摘要 |
| 草稿已改，读回内容也被另改 | 继续输入的草稿 | 旧摘要，保留下次冲突检测 |

### 文件与帮助程序边界

- `src/helper-go/contract/helper-contract.json:508–527`、`linux.go:61–62`、`darwin.go:32–39`、`unix_dispatch.go:10–29`。读取零参数，替换仅一份 content 和 digest 对象，固定唯一目标，拒绝附带路径。全文可含自定义 IP、别名、IPv6、注释、空行或由用户主动清空。手工全文不重新生成站点列表，也不因托管标记不完整而拒绝用户修复。`src/fork/module/Host/UnixHosts.ts:77–88` 对通用 Unix 文件写拒绝系统文件及路径归一化别名，报 `HOSTS_EDIT_REQUIRED`。
- `src/helper-go/unix_policy.go:19,38–66`、`unix_hosts.go:19–160`。逐层禁止跟随链接，目标为单链接普通文件，读上限 1 MiB。以实际字节计算 SHA-256，全文替换要求原 64 位摘要。互斥与文件锁内先比内容摘要，再判有无变化。未变不换 inode。真改变拒绝超限或 NUL，检查原对象身份、可变性，同目录临时文件保留 UID、GID、权限和安全属性，落盘并复核路径仍指向原对象与内容未变，再原子发布。失败清理临时文件，不另拿快照强写。
- `src/helper-go/darwin_hosts.go:13–83` 还检查不可变或只追加标志、保留 ACL、扩展属性和文件标志。`linux_hosts.go:12–68` 复制扩展属性，含 ACL 和 SELinux 标签。原版未给 Hosts 增加“父目录必须为特定用户或特定权限位”的独立限制。`main.go:738–821,1323–1353` 另限完整请求 1 MiB、macOS 序列化响应 2 MiB。UTF-8 字节、JSON 转义和认证字段导致可读文件不保证可以原样装入单条写请求。超限不得截断后发布。
- `src/fork/module/Host/UnixHosts.ts:12–44`、`src/helper-go/darwin.go:75–82`。只有 macOS 真改变才调用一次 `host.dnsRefresh`，两个固定系统刷新动作均尝试。刷新失败和诊断记录失败不能推翻已完成写入或重放。Linux 手动保存不调用该动作。真正写入失败、不变保存也没有刷新。对 Unix 通知与实际失败要分别计数，刷新是已提交之后的独立步骤。

## MH07、MH08　Windows 的正式分流

1. `src/main/utils/ServerPath.ts:122–124` 提供实际系统目录下 `drivers\etc\hosts`，`Hosts.vue:59–65` 只使用 `window.Server.WindowsHostsFile ?? ''`，不猜 C 盘。`src/render/util/NodeFn.ts:239–255,292–305` 调用 `fs.readFileStrict` 与 `fs.writeFile`，经 `src/main/core/AppNodeFn.ts:700–763`。严格读取只接受字符串，空串与拒绝访问有别。写入 IPC 只认字面 true，历史 false 或未知结果报 `File write failed`。写成功直接提示 `base.success`，编辑器保留，未触发 Unix 保存锁、额外回读或 Windows DNS 刷新。原始 Windows 编辑器未传 Unix 摘要，不能据此移除既有保护。
2. 主进程先普通 UTF-8 读或全文写，普通成功直接返回。仅 EACCES 或 EPERM 转 `tools/readFileByRoot` 或 `tools/writeFileByRoot`。ENOENT、EBUSY、ENOSPC、EIO 等直接失败，严格读取失败不能变成空串。`src/main/Application.ts:118–143` 在主进程注册正式授权 provider。`src/fork/Helper.ts:326–354` 与 `src/shared/WindowsPrivilegeOperation.ts:42–69,164–269` 先构造、校验固定动作与说明，再在受控路径下执行普通 Node 尝试。该层的普通读会剥首个 BOM，普通写在建父目录后复验目标。成功不探测令牌。仍为权限拒绝才查提升状态，已提升却被拒绝即失败。无普通 PowerShell 权限复核。
3. `src/shared/WindowsHelperFallback.ts:354–378,550–588,780–790,913–926,1899–1949,2099–2118`、`src/helper-go/utils/whitelist.go:198–216,489–515,644–652`。读写例外只覆盖实际系统根下的该 Hosts 文件，拒绝旁路系统文件、路径链链接或 junction，不能扩大到整个系统目录或删除权限。UAC 用对应读和 UTF-8 无 BOM 写动作，授权后重查路径。Helper 走 `src/helper-go/module/tool.go:168–193,542–566` 的受控文件动作，须校验目标并返回真实结果，临时副本清理归执行者。普通成功不需要检查帮助程序是否安装。
4. `src/shared/WindowsPrivilegeReason.ts:105–115`、`src/main/core/WindowsPrivilegeCoordinator.ts:100–111,134–190`、`src/render/components/Setup/WindowsElevationMethod/Choice.vue:1–55,68–117`。首次选择按请求快照显示“读取受保护文件”或“写入受保护文件”及实际路径，`setup.windowsPrivilege.operations.readFileByRoot` 和 `writeFileByRoot`，无文件正文或脚本。按钮顺序取消、Helper、UAC，遮罩不关，关闭或 Esc 为取消。并发共用一次选择，取消不改偏好。已选方式复用，UAC 独立执行，无帮助程序安装前置。选 Helper 先准备与恢复，未就绪需区分首次权限选择和另一次明确安装确认。
5. `src/main/Application.ts:706–725`、`src/main/core/AppHelper.ts:393–409`、`src/render/components/Setup/WindowsElevationMethod/Controller.ts:75–96,135–159`。已有任务可恢复，准备失败仍拒绝当前请求。首次选择由挂起业务持有准备流程，不在选择控制器另发一次修复。选择 UAC 后独立停用旧实例，停用失败给警告，已保存方式保留。队列、切换后的复验和租约释放沿用原有控制器。指令已派发但结果未知，不能因为错误改选方式或自动重写。

## MH09、MH10　反馈文案与安装后边界

- Unix `AppNodeFn.ts:682–698` 的失败 msg 是 `String(error)`，`src/render/components/Host/UnixHosts.ts:7–17,37–49` 再包装 `new Error(res.msg)`。Windows 文件 IPC 保留 `error.message` 与 `errorCode`，`NodeFn.ts:239–247` 按 `src/shared/WindowsHelperState.ts:99–126` 恢复 `AppHelperError` 或普通 Error。读失败最终只有带路径的通用提示。写失败为 `base.hostsSaveFailed`、ASCII 冒号与空格、异常的字符串形式。授权选择取消或 UAC 取消在这里仍显示保存失败，不再弹一次安装。
- 典型 Unix 冲突尾文是 `Error: AppHelperError: hosts changed; reload before saving`。明确未就绪分支的 `HelperInstallRequiredError.toString()` 仅返回 `menu.needInstallHelper`，因此写失败尾文是 `Error: FlyEnv需要安装帮助程序`。Windows 取消首选的尾文为 `AppHelperError: Windows authorization selection was cancelled`。公共 `MessageError` 对已知 socket 或管道连接失败片段另有本地化，但保留开头说明。见 `src/fork/Helper.ts:123–132,223–251,272–324,614–659`、`src/render/util/Element.ts:16–25`、`src/shared/WindowsHelperState.ts:145–155`。
- `src/fork/Helper.ts:459–536,571–586,614–684` 区分发送前不可用、已明确拒签及写出后的未知结果。发送前 Unix 由类型化不可用错误请求帮助程序确认，直接通知可缺 reason。明确拒签只允许按原通道重新准备并签一次。连接已写出后丢响应、畸形或错 key 不能判定从未执行。`src/render/util/GlobalIPCOn.ts:88–125`、`src/render/store/helper.ts:134–153` 过滤忙碌、明确缺二进制、取消与不适用的 Windows 模式。编辑器操作失败与帮助程序确认各归自己的消息来源，不等用户安装决定才返回读写结果。
- `src/render/store/helper.ts:100–132`、`src/render/components/FlyEnvHelper/setup.ts:67–80`、`src/render/util/Host.ts:32–46`。手工安装通过健康验证或图形安装请求成功才异步补写，读取当前 `setup.hosts.write` 和 `ipv6 ?? true`。`src/fork/module/Host/index.ts:395–456,553–605` 根据站点列表更新预览和托管块，关闭开关时清理托管内容。编辑器没有自动重开、自动重读、登记待重试全文或自动重放保存的监听。补写失败另发 Hosts 错误，不撤销安装成功。
- `src/fork/module/Host/UnixHosts.ts:9–75` 的 `pendingEdit` 在同一模块实例内串行处理全文与托管操作，前一项失败不阻断下一项。主进程与 fork 不共享 JS 内存，还须依赖 Helper 的互斥和快照保护。若补写改变用户未重读的盘面，后续旧稿保存应冲突。`src/main/core/ServerManager.ts:74–124` 退出先等已接收的 Unix 编辑结束，拒绝新增全文提交，再允许清托管块。Windows 退出清理和站点同步在真改变后另有 DNS 刷新，不能据此给 Windows 手工保存增加同样动作。

## 历史与复验计划

用 `git log -- <路径>`、`git log --all -S <符号> -- <路径>` 及 `git show` 核了以下变更。

| 提交 | 需要保留的历史修复 |
| --- | --- |
| `f84aed13` | 系统实际 Windows 路径，严格读取、读取成功前不建编辑器、失败销毁和提示、结构化文件失败，防止 false 被视作成功。 |
| `548e4c52` | Linux 专用快照、全文编辑、防重复提交、保存期间新输入及外部变化的分流。 |
| `1a276797` | 读取失败插入真实文件路径，安装成功后的独立托管补写。 |
| `96a8f0bf` | Linux 专用编辑器推广至两种 Unix，通用文件写禁改 Hosts，macOS DNS 与退出收尾。 |
| `02efa6f5` | 去除额外的父目录权限前置，保留固定文件、链接、冲突及元数据保护。 |
| `3e4f3833` | 清理托管区只移除属于该块的换行，反复启动退出不应增大手工内容间的空隙。 |

固定提交的 `src/helper-go/unix_business_test.go:187–225,268–337` 验全文、陈旧摘要、原子换 inode、无变化不换 inode、拒绝软硬链接和父目录兼容。`darwin_acl_test.go:85,149`、`linux_test.go:216–228,328,466`、`darwin_test.go:27,124–168` 覆盖元数据、不可修改标志、禁止附加路径和超限响应保留请求身份。`unix_hosts_test.go` 核托管区其他文本及换行。`scripts/windows-helper-confirmation-test.ts:73–153` 和 `windows-helper-path-args-test.ts:25` 提供恢复与路径边界，未代替完整编辑器实测。

删除提交 `885e2c2b` 前的 `043533fa41973ca81e9bb3863a99314fb637bbe3` 仍有下列脚本。可用 `git -C ../FlyEnv show 043533fa:scripts/unix-hosts-dns-test.ts` 复查。

- `scripts/linux-helper-migration-test.ts:230–246` 断言保存中继续输入时，盘面等于提交稿则用新摘要，外部另改则保旧摘要。
- `scripts/unix-hosts-dns-test.ts:64–135` 断言缺摘要不偷读、写失败不刷新、DNS 或日志失败不重放、Linux 不调 macOS 动作，以及写入、刷新、托管读取、同步、再刷新的顺序。
- `scripts/linux-service-start-test.ts:201–213` 断言退出等正在保存且拒绝新编辑。`scripts/unix-generic-hosts-write-test.ts:93–117` 覆盖 main、fork、renderer 的路径别名拒绝及普通文件不受影响。
- `scripts/windows-privilege-routing-test.ts:101–170` 断言普通成功、拒绝、非权限失败、已提升、令牌探测失败、取消及未知结果各自调用顺序。`scripts/helper-install-hosts-retry-test.ts:19–54` 排除待重试标记并限制补写触发点。

### 转换与反例

建议 ADAPT 现有站点入口、抽屉、编辑器、权限选择和全局消息，REUSE 受控 Hosts 文件与帮助程序动作。原文没有增加通用提权入口、隐式备份目录、用户额外确认、重放队列或新写入目标的依据。若已有身份、摘要、数据保护与上述源码有差异，应保留保护并单列用户可见影响。

1. 中英文、明暗、相同编辑器配置下从正式侧栏进入两个标签，自动写入关且未激活时打开。验证标题、抽屉宽高、工具栏、图标与 tooltip、长行滚动、编辑器焦点、输入法、Ctrl/Cmd+S、遮罩和 Esc。区分系统文件定位与更多菜单预览定位。
2. 分别注入慢读、空文件、拒绝、缺失、未就绪、晚到结果。读取未完成或失败时点击保存，断言零写入、无提示文本进入编辑器。取消帮助程序确认、安装完成，再查原抽屉没有重读或自动提交。手工关闭重开才能取新盘面。
3. 对 Unix 成功、无变化、失败与慢保存计数。持续输入与外部变更按 MH06 三行分别比对显示值和下次摘要。关闭后重开、重复点击、保存成功但回读失败、DNS 失败、写出后掉线分别检查消息顺序、文件实际内容、写入次数与权限请求。测试不可借通用文件写越过冲突检查。
4. Windows 验普通可读写、仅写被拒、读也被拒、实际系统非 C 盘、管理员仍拒绝、首次选择取消、UAC 取消、Helper 不可用和未知终态。核授权原因只含固定路径，读失败与写失败文案不同，取消不误报成功。另验自动补写保留块外手工内容，不误把 DNS 或新站点写入归给人工保存。

独立提取阶段只查固定原版、历史差异和测试文本，未执行构建、原版或新版测试、窗口操作、截图、安装、系统文件读写或权限操作。各平台实机表现、窗口交互、真实文件变化及新版最终行为的双向核对均待后续验证。

## 交换后核对新版起点与实现方处置

独立 MH01–MH10 形成并已反馈后，收到实现方方案，再核新版。以下是 2026-12-28 13:14 至 13:16 北京时间的源码观察和补充建议，不以并行工作区代替完成态。`git status --short --branch`、`git rev-parse HEAD` 核 Rust `main` 起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d`。本轮最初 `/tmp/flyhelper.start` 共 111 行，含 `src/core/Notification.ts`、`src/modules/Hosts/Module.tsx`、`src/modules/Hosts/Page.tsx` 的既有修改。该文件记录状态路径，不提供上述文件的逐字节起点。以下新版目录均相对 FlyEnv-Rust。

### 已有能力与受保护的差异

- **MH01–MH03、MH05**。HEAD `src/modules/Hosts/Toolbar.tsx:75–76,168–170` 和 `Module.tsx:366–369,441–457` 已有正式 `site-open-hosts`、占用及脏稿上报。`SystemHosts.tsx:22–87,89–128,143–204` 已有 75% 右抽屉、55px 顶栏，包含顶部定位、刷新、安装、路径、三个视图、预览差异、页内消息及同步清除。旧编辑器有自动换行、保存要求 dirty、无权限时可普通只读，打开并行做预览与写入状态。确认采用原版标题和 60px 底部图标、关闭自动换行、真实成功全局提示、读失败附系统路径。存量预览、同步、清除和现有忙碌保护保留并明确归属，避免把这些附加控件记为原版抽屉所需。核原版整个左标题可关、无编辑器时不可写、未改内容也能提交并提示成功，以及等待期间不锁文本输入。
- **MH04、MH06**。HEAD `crates/modules/hosts/src/module.rs:369–385` 的 `systemHostsPreview` 走 `system_hosts.rs:152–258` 的本机固定路径普通只读，原有 `crates/application/tests/system_hosts_preview.rs` 要求无外写、不可指定文件或站点、站点清单坏时仍能返回正文且预览独立报错。接受保留旧接口语义，手工编辑进入专用固定签名读取。不能让旧只读预览平白触发安装，也不能用普通读取成功掩盖手动原版需要授权的失败。普通状态轮询与编辑读不能各自拉一份安装提示。
- **MH04–MH06、MH10**。HEAD `crates/modules/hosts/src/writer.rs`、`writer/unix.rs:17–30,104–253`、`writer/transport.rs:25–105,250–278`、`split_dns.rs:86–129,314–336` 与 `SystemHosts.tsx:39–49,89–125` 已要求原文件设备和 inode、旧摘要与目标摘要、核准的通信端和数据根、用户确认、90 秒一次性票据、取消与到期失效、已派发不确定时消耗票。保留这些差异及关闭脏稿确认、忙时关闭保护。用户撤销写入确认时释放票，确认期间改变草稿不得提交旧值。托管安装后补写不能消费、替换或绕过待确认人工票。退出等已派发动作，手工替换不赋予清除任意托管区的权限。核 `fd68e333`、`3c4db04f`、`f49eeb97`、`e30b4e2f` 的原生历史差异。已有 `writer/unix/tests.rs:135,212,291,407,443,483–593` 与 `system_hosts/tests.rs:37–135` 对并发单次消费、内容相同但 inode 被换、Helper 身份变化、丢回包、退出收尾和非托管内容有反例。
- **MH07–MH08**。HEAD 的 `system_hosts.rs:260–266` 尚无 Windows 正式读实现。本轮并行工作区的 `crates/application/src/windows_privilege.rs:405–465`、`crates/modules/hosts/src/writer/windows.rs`、`writer/windows/file.rs:23–96` 仅开放固定系统文件和默认资料目录的授权回调，区分拒绝打开、共享锁、普通写入后失败以及不确定回包。采用原版普通优先和首次选择原因，保留受控身份与摘要校验、单次票和必要回滚。成功回传已确认的提交快照来代替 Windows UI 的二次读取，用户继续输入的草稿不得被回执覆盖。授权选择只允许尚未发出写入的请求按同一张票恢复，取消不再进入安装或直接重发。
- **MH09–MH10**。HEAD `writer/unix.rs:214–248,348–359` 的 DNS 刷新及托管收据更新可能给出独立 warning。原版手动 DNS 失败只记录诊断，若保留新版可见警告须注明差异和原因，不能撤销成功或重复保存。正常 Unix 写入成功后重读失败是另一条读错误，不能改用写入失败。若保留旧稿以保护正在输入的内容，须隔离未验证稿并禁止继续用失效的基线写入。

### 实现前反馈的遗漏风险与复验条件

1. Unix **普通不可读而已授权 Helper 可读**。在并行快照中 `writer/unix.rs` 的 prepare 与 apply_plan 仍会普通 `snapshot`。需要覆盖初读、确认、提交及回读整条路径。固定 `host.readHosts` 取得的内容必须真的用于编辑，验证摘要，保留路径身份和同一授权根，继续由 `helper-go/unix_site_hosts.go` 的受控 `commitSiteHosts` 在锁内复核。若普通读取被拒，不能将其额外变成正式操作要求。保留 Linux 原有 `hosts-v1.sock` 专用适配，不能绕过另一个已授权根或由普通预览伪造 Helper 授权。
2. Windows **读本身也需要授权**。并行 `writer/windows.rs` 的 preview、prepare、commit 均可能调用 `access.snapshot(false)`。仅移除 UI 提交后的读取仍可能在一次保存里额外请求多次 UAC。应对普通读写、读可写拒、读写均拒三组分别统计权限选择、系统弹窗与真实写入次数。可以绑定 Rust 已验证的原快照，在既有授权动作内复核身份及摘要。不得通过省略复核来减少弹窗。
3. **草稿与消息代次**。原生 `SystemHosts.tsx` 的 `enable()` 旧流程会完成后重读并覆盖 draft。原版首次安装通知没有这种恢复。核安装成功后不自动写手工稿，也不让旧回调把新抽屉清空。显式再次读取、预览、同步或清除仍受既有丢稿保护。保存成功后读回失败与保存失败分开断言，检查空文件、无变化、旧摘要、写出后断连、晚到结果以及另一个站点操作先行改文件。
4. **其他入口不扩大权限**。已有 `src/modules/Hosts/SiteNetwork.ts` 的显式网络设置安装与手工编辑所需的全局确认分开，其他已授权根不接管。`crates/modules/hosts/src/reveal.rs` 并行快照的 Linux 通过文件管理器打开父目录，Windows 用 Explorer 定位。按平台复验定位能力，若 Linux 无法选中文件需单列平台差异。不能把定位按钮变成另一条读写或安装入口。

上述建议及反例已反馈实现方。对照原版并保留既有保护的方向有依据，四组风险须通过正式调用记录及实际结果核对。仍未运行构建、原版或新版自动测试、系统文件操作或截图，未作通过验收结论。
