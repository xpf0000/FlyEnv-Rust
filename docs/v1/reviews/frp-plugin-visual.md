# FRP 客户端与服务端独立视觉复核 · macOS

原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，原版工作区干净。目标为 FlyEnv-Rust `561bf19f` 基础上的开发工作树。核查原版 plugins/frpc、frps 的 render 组件和控制器，对应 src/plugins/Frp 的 Module、Lists、Drawers、Form、Config、Controller 和共享组件。按[前审 FRP01–17](frp-plugin-pre.md)确认交互分支，重点回查 26dc6d46 本地化及 17206b68 的宿主配置编辑器。用户 ui-reference 六图用于复核公共区域，FRP 状态取自实际原版组件。

**结论**　2026-12-16 Mac 实窗复拍的 72 对状态通过视觉复核。首轮发现的必填错误遮挡、英文类型截断和重启失败提示歧义均已复查修正。结论限于下表中的画面及操作分支。

## 方法和证据

以[原版 76 张实图](../evidence/macos/original/frp-plugin/shots/)及其 layout.jsonl、receipts.jsonl 为基准，运行 `python3 -B docs/v1/evidence/macos/original/frp-plugin/verify.py`，再于原版目录执行 `shasum -a 256 -c sha256.txt` 全部通过。新图从本次隔离窗口的 frp-ui-shots 目录读取，归档位置为[NSH 窗口](../evidence/macos/frp-plugin/)。按去掉 original- 后的文件名配对，检查 PNG 尺寸和摘要。使用 ImageMagick montage 左原右新逐态并排检查，全窗口、表格、抽屉分别核对。复核 tests/ui/verify-frp-plugin.py 中事件顺序和断言。未另行启动 NSH、Cargo 或真实服务。

英文浅色 1200×800 展开侧栏 280，中文深色 900×800 折叠侧栏 45。每种语言 26 个客户端状态和 10 个服务端状态，合计 72 对，尺寸逐一相符且新图 SHA-256 互异。原版客户端另有 4 张删除弹框图。

## 发现和复查

- **FRP14–15 表单错误**。首轮双语 proxy-required 图的必填提示在右侧 Sheet 下方，用户只能看到“操作失败”开头。实窗脚本即使能检索文字也不能证明可见。已反馈并复查 Drawers.tsx 和 Controller.ts。创建配置、代理增改及文件选择出错时将普通错误传入当前抽屉，标题栏下方有可关闭的就地提示。超时仍按未知结果处理。复拍[英文](../evidence/macos/frp-plugin/en-1200-light-frpc-proxy-required.png)和[中文](../evidence/macos/frp-plugin/zh-900-dark-frpc-proxy-required.png)均完整显示必填错误及关闭按钮，脚本关闭提示后继续填写。
- **FRP13 类型列**。首轮英文 proxy-restart-failed 图中 TCPMUX 的说明被单行省略。原版该格在 120 宽内换行。已反馈并复查 Lists.tsx 的条件行高。英文复拍显示完整三行，编辑和删除仍可见。中文名称较短，不需占用三行。
- **FRP09 面板**。原版在服务已运行且非忙时提供绿色面板操作。首轮复查发现新增日志错误反馈可能影响入口，已反馈。Module.tsx 现依据运行态、所属实例和忙碌状态判断，单独日志报错不再隐去按钮。此项仅核源码，未实拍运行中日志故障。

- **FRP17 重启失败**。原图同时显示保存成功和应用失败两条消息。新版初次复拍中，右下方只剩重启失败详情，含本次退出状态。第四行仍显示，脚本检查内容已保存。实窗中的开关也回到停止状态。最终[英文](../evidence/macos/frp-plugin/en-1200-light-frpc-proxy-restart-failed.png)和[中文](../evidence/macos/frp-plugin/zh-900-dark-frpc-proxy-restart-failed.png)复拍已将保存成功与未应用合在同一提示内，诊断信息可见。

## 状态核对

| 范围 | 结果和差异 |
| --- | --- |
| 两端 service-stopped、service-busy、service-running | 客户端六页、服务端四页，顺序与标题一致。服务表标题、目录、刷新、版本、路径、备注、环境、别名、服务和操作可见。启动、忙碌、运行后停止及重启图标对应。原版只挂单个插件侧栏，新版包含公共工具、设置和分组。原版忙碌快照开关显示绿色，新版待启动成功后才点亮。新版有悬停底色和环境勾选，原夹具未标记环境。 |
| frps dashboard-opening、dashboard-disabled | 绿色 http 图标只出现在运行行对应的工具区，紧接目录按钮。复拍已区分等待图标和缺面板提示。英语原版仍用中文提示，新版随语言切换；通知位置由窗顶改为右下。未通过按钮启动真实浏览器。 |
| 两端 version-static | 只有 Static、网站和刷新。0.65.0 标为已装，0.64.0 可安装。原版显示卸载，新版夹具为受管目录外的程序，显示未托管。该图未验受管卸载。 |
| frpc proxies-loading、proxies-empty、proxies-list | 添加、帮助、禁用、加载遮罩、空文案与六列内容对应。ssh、docs 可编辑，legacy 的 stcp 禁编辑仍可删，域名截断。原版遮罩转弧，新版辐条。原版在服务停止时拍列表，新版启动期间并发读取、启动后拍列表。 |
| frpc proxy-add、proxy-types、proxy-udp、proxy-http、proxy-https、proxy-tcpmux、proxy-edit-https | 右抽屉宽 500。初始 tcp、127.0.0.1、8080、6080，两端口同行。五个选项顺序、切换后域名区和端口说明、HTTPS 证书与密钥输入、填回的两条域名和两个路径对应。NSH 展开时保留向下箭头，增加焦点描边，暗色菜单底色和原版不同。仅确认文件夹按钮可用，未实拍系统证书选择器。 |
| frpc profiles-loading、profiles-list、profile-note、profile-add、profile-filled | 表头、按钮、帮助、启动标签、备注、启动项禁用及编辑删除入口齐全。frpc.toml 备注框焦点显示绿色下划线，脚本按 Enter 后查落盘。office.toml 显示 Office。新建时名称、备注依次出现，staging 与 QA 录入可辨。新表的操作表头比原图更靠右，暗色占位字及输入文字更亮。 |
| frpc config-office、两端 config-source 与 config-error | 选择 office.toml 后进入指定文件，离开再开读当前启动项。深色编辑器、行号、右缩略图、底栏定位、保存、导入与导出齐全。原生编辑器额外标出当前行。两侧错误前提有别，原版准备阶段报错，新版故意写入无效数据触发读取失败，带重试和禁用工具栏。不能据此认定准备失败版式完全一致。 |
| 两端 log-service、log-empty | 只读主日志，定位、刷新、清空在底部。缺文件时显示空文案并禁用动作。 |

原版几何记录中，英文代理及配置列表工具栏起点 (294, 78)，卡片起点 (294, 126)，宽 876。中文起点分别为 (59, 78)、(59, 126)，宽 811。新图卡片、工具栏和原图相近。两版抽屉左缘分别在英文 700、中文 400。新版公共卡片阴影较淡，深色表格和按钮颜色略异。以上描述以实拍和源码为据，未做全图像素等同判断。

## 覆盖边界

原版 proxy-delete、profile-delete 各两张为 Element Plus 居中提示。新版改用系统原生对话框，app.screenshot 不包含该窗口。脚本通过 app.onDialog 选择取消与确认，查对话框包含的目标名称与数据变更，未对照原生弹框外观。未验证 800 宽下水平滚动、真实输入法、长错误反馈和全部悬停提示。实际服务行为另见[实现后审](frp-plugin-post.md)。
