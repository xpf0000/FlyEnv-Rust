# 服务表、启动组与停止重试

[验收总览及复现步骤](README.md) · macOS arm64

## 无版本行、菜单与启动组

固定原版在 macOS 用 --version 取前三个内置程序和 OpenSearch 的版本，ZincSearch 使用 version。程序正常退出且没有版本时显示本地化提示。命令失败时，按原版 Version.ts 依次显示带引号的命令、非空标准输出和标准错误，以及 Node 的命令失败说明。最后一项会再带一遍命令和标准错误，保留实际换行。程序环境不会附入诊断，两个输出流沿用已有长度限制。Typesense 还解析非零退出的版本串，无法提取时仍给出本地化提示。测试分别使用空匹配、命令失败和有效输出。错误行的备注键按模块、空版本、程序与安装目录四项核对，分别验证编辑、清空和重扫后的持久化。无效程序不能直接作为服务启动。

原版主表启用了 show-overflow-tooltip。路径在单元格内放不下时，鼠标停上去立刻显示完整文本。在 150 毫秒处读取时白色错误说明尚未出现。能放下的短路径没有额外提示。无版本行再等到 600 毫秒时，前三行的说明向下，第四行起向上。第四行原版与新版都可能有局部重叠，说明在上层。原版上方路径提示按单元格居中，错误说明按未裁切的整段行内文字居中。在 1200 点宽的英文浅色对照图，截断路径上方的文字提示中心在横坐标 521 点附近。NSH 的布局接口不含绘制平移，检查原始图片中的深色条和说明边框。两端夹具路径不一样长，根据各自路径提示的宽度、内距和字号估算未截断标签的中点，容许字体差异 6 点。窗口边缘受原生控件和可见区域限制。

诊断原文保留在辅助功能描述中。原版 VersionErrorTips.vue 的普通 span 会把 ASCII 换行、空格和制表符折成一个空格，TSX 只在浮层正文做同样处理。第三行无版本时两边均为两行文字。原版复拍使用本轮窗口的临时目录名，保留同一命令、版本号和报错内容。第四行的 Meilisearch、ZincSearch 长命令两边均为四行，Typesense 的中文提示均为两行。Elasticsearch 与 OpenSearch 的长路径在 Chromium 里按连字符折行，CoreText 还会从斜杠处折行。参考高度 138 点，原生为 116 点。为定位弹层，原生用完整提示的 16 点文字估算 14 点路径宽度，实测第四行浮层起点偏左 3 至 4.5 点。文字不插入断行符，复制时不会混入隐形字符。

原版 `style/index.scss` 的 `span.path.error` 固定为 #f56c6c，悬停不转橙色。初稿取到浅色 #bc443d 和深色 #f89898。正式表格从模块外观取色，保留其他模块的中性路径与专用失败版本。重新采样五模块第三、四行共十张深色窗口，各路径的主要实色像素与原版一致。

| 第四行错误 | 使用原组件的参考图 | 原生窗口 |
| --- | --- | --- |
| Elasticsearch | [五行](elasticsearch/original-fourth.png) | [四行](elasticsearch/error-on-fourth.png) |
| OpenSearch | [五行](opensearch/original-fourth.png) | [四行](opensearch/error-on-fourth.png) |
| Typesense | [两行](typesense/original-fourth.png) | [两行](typesense/error-on-fourth.png) |

英文浅色窗口 1200 点时，首行更多菜单触发器左上角在 1112、204.40625 点，面板从 950、204.5 点展开，宽 150 点，高 71.1875 点。下一行增加 53 点。用实窗读出两个操作名称、顺序、位置与大小，允许半点舍入。原生浮层的透明度、文字、箭头和阴影有差异。第四行示例见[Elasticsearch 版本命令失败](elasticsearch/error-on-fourth.png)，另见[Typesense 非零退出无匹配](typesense/error-on-third.png)。

| 内置模块 | 已识别程序的菜单 | 无版本行提示 | 无版本行的菜单 | 安装后 |
| --- | --- | --- | --- | --- |
| Elasticsearch | [Vue](elasticsearch/original-menu.png) · [TSX](elasticsearch/native-menu.png) | [Vue](elasticsearch/original-unmatched.png) · [TSX](elasticsearch/native-unmatched.png) | [Vue](elasticsearch/original-unmatched-menu.png) · [TSX](elasticsearch/native-unmatched-menu.png) | [版本页](elasticsearch/installed.png) |
| Meilisearch | [Vue](meilisearch/original-menu.png) · [TSX](meilisearch/native-menu.png) | [Vue](meilisearch/original-unmatched.png) · [TSX](meilisearch/native-unmatched.png) | [Vue](meilisearch/original-unmatched-menu.png) · [TSX](meilisearch/native-unmatched-menu.png) | [版本页](meilisearch/installed.png) |
| Typesense | [Vue](typesense/original-menu.png) · [TSX](typesense/native-menu.png) | [Vue](typesense/original-unmatched.png) · [TSX](typesense/native-unmatched.png) | [Vue](typesense/original-unmatched-menu.png) · [TSX](typesense/native-unmatched-menu.png) | [版本页](typesense/installed.png) |
| ZincSearch | [Vue](zincsearch/original-menu.png) · [TSX](zincsearch/native-menu.png) | [Vue](zincsearch/original-unmatched.png) · [TSX](zincsearch/native-unmatched.png) | [Vue](zincsearch/original-unmatched-menu.png) · [TSX](zincsearch/native-unmatched-menu.png) | [版本页](zincsearch/installed.png) |

显式启动组、侧栏开关与普通安装表使用不同条件。除 ZincSearch 外，四个模块的原版启动组会列出没有版本号的路径。可以保存并重新打开这些成员。对照原版 StartupGroupRuntime，运行失效项有可能先停掉正常进程、改写选择，再因缺少版本而失败。保留当前 Rust 的安装身份保护，未验证的安装不会接管实例或改变当前选择。

[启动组实窗](invalid-startup-group.png)中的路径仍存在，组内显示为已停止。启动时报未获取到软件版本。默认首项失败，后三项未执行。勾选继续执行后四项都返回失败。中文复测载入包含 ZincSearch 的旧组，五个成员按路径匹配。确实找不到路径的成员才报配置异常。原版与新版各核对 20 种组合，覆盖缺失和有记录的安装、两种继续策略及后续正常成员的实际调用次数。

实测按下五个模块的错误路径，Finder 精确打开各自的隔离安装目录，关闭新建测试窗口后没有改写已选版本。共享观察工具另测 PHP 的失效路径，拒绝已经失去身份的旧安装。目录可以从错误行打开，环境和别名选项保留显示，未验证程序不允许写入 PATH 或别名。分别对四个内置模块和激活的官方插件提交路径请求与别名请求，核对 selection 错误和前后相同的隔离环境快照。离线或临时探测失败不清除旧备注。

## 停止与配置保存

OpenSearch Dashboards 准备和打开各有 120 秒的空闲时限，收到进度后重新计算。总时限分别为 960 和 390 秒。原版到时退订并报错。新版保留已有的受管面板回收，只有超时处理时服务路径、PID 和代次仍与请求一致且未销毁才发出停止面板的命令。面板停止不停止引擎。组件销毁或轮询发现目标换代时，取消本次等待。两阶段分别用假定时器触发空闲到期、总时限到期和轮询，另测销毁。让新服务复用 PID、只换代次，未再请求停止或打开浏览器。对临时副本拿掉相同服务判断后，测试触发失败。正式测试见 [OpenSearch 控制器](../../../../../tests/architecture/opensearch.cjs)与 [OSP22](opensearch/parity.md#osp22)。

- 普通停止按原版向 Meilisearch、Typesense 和 ZincSearch 发送 INT，向 Elasticsearch 和 OpenSearch 发送 TERM。Rust 仍核实进程组归属。请求等待期间开关禁用，行和侧栏保持同一操作状态。超时后，如果受管进程仍存活，重新展示该实例及停止入口。继续观察退出，迟到的正常退出可以直接收尾。再次点击会重新核验后发送信号。首轮 ZincSearch 只发了一次信号，重试入口一直不可用，补测已覆盖此分支。
- 原版 Base 的普通停止期限是 10 秒。四个服务使用这一期限。Elasticsearch 的 10 秒试验在正式服务中失败两次，在 MCP 中失败一次。隔离 8.19.27 日志中开始停止在 21.503 秒，24.137 秒已经停止并开始关闭，原进程至 53.874 秒才退出。线程栈显示 elasticsearch-shutdown 正在 Node.close 下经 DeprecationIndexingComponent.doClose 等待 Retry2.awaitClose。保留起点的 60 秒排空期限。另一次 9.6.0 的实窗验收主动暂停临时 JVM，用来观察超时后的控制权和重试。这两个场景分别记录。保持退出应用时既有的数据保护，不强杀关库中的 JVM 或索引服务。
- 五个模块实测从侧栏、配置页快捷键和托盘控制。配置文件写入成功后按原版每次各等 800 ms。定时器到期时若还在停止，合并为一次停止。若新实例已在启动，等它成功后再重启该实例。每个编辑器按各自最近到期的时间核对保存时间。稍后写完可再排一轮，相同毫秒的写入和没有待处理重启的另一个编辑器不追加。在实际的原版 Conf/setup.ts 和独立加载的控制器上对照执行。服务自身返回失败、操作繁忙和取消不自动重放。仅在尚未收到服务结果且 Promise 以无错误码的异常拒绝时补试一次。关闭、换代和手动切换使旧意图失效。其他模块未采用这个选项，4,608 组起点和本轮的时序结果相同。
- 时序反例将两次写入设在第 0、200 毫秒。如果第 1000 毫秒仍在停止，只向原进程请求一次停止。如果第 840 毫秒开始启动、第 1030 毫秒确认成功，第二次停止在确认成功时发给新进程。原版和新版比较了 120 组不同编辑器与写入先后顺序，实际调用次数、时刻和目标一致。同一编辑器在合并停止后的追加保存，原版可能排入两个同时到期的回调，最终共用同一次停止。新版合并重复回调。状态回报晚到时仅在程序、代次和选中项全部相符时跟进。未知响应不锁定操作入口，失败和过时结果不能触发下一次停止。
- 验收脚本只暂停自己启动并核实属主的测试服务，超时、离开页面再返回及重试后检查 PID、启动时间和原监听端口。OpenSearch 的这一故障由测试 wrapper 保留首个 TERM 并记录重试，真实 JVM 回收另验。

| 服务 | 等待超时 | 再试结束 |
| --- | --- | --- |
| Elasticsearch | [仍可停止](elasticsearch/stop-timeout.png) | [已释放](elasticsearch/stop-retried.png) |
| Meilisearch | [仍可停止](meilisearch/stop-timeout.png) | [已释放](meilisearch/stop-retried.png) |
| OpenSearch | [仍可停止](opensearch/stop-timeout.png) | [已释放](opensearch/stop-retried.png) |
| Typesense | [仍可停止](typesense/stop-timeout.png) | [已释放](typesense/stop-retried.png) |
| ZincSearch | [仍可停止](zincsearch/stop-timeout.png) | [已释放](zincsearch/stop-retried.png) |

四个内置模块从没有选择、没有预置配置的隔离目录安装。静态安装完成时同时比对设置、服务行和解包后的程序，切到配置页读取文件与编辑器，首个动作之前没有手动选版或保存。Elasticsearch 还核对入口、环境脚本、JDK、同版 JAR 和三份配置。实测页记录读回的非敏感标记。配置可能含临时口令，仓库只保留安装后的版本页。
