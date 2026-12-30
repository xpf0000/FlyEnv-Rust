# ZincSearch 正反向核对

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。新版起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d，受测内容包括启动时已有变更和本次工作区修改。

[运行步骤、边界和原始结果](checks.md) · [逐项范围](../../../../reviews/search-engines-pre.md)

## ZNS1

原版 五页按偏好冷进，运行开关独立，七列按行启停、管理目录与命令。

保护边界 探测失败时保留旧备注和安装身份检查。未验证路径不写环境或别名，不允许停掉正常实例去启动失效项。保留既有 A7.3 对运行进程的监管与按需扫描。原版显现会取安装列表，隐藏时尝试停止。新版显示偏好只改变入口，未以此停服或再次扫描。

PARITY module.zincsearch ZNS1 ZNS1.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无选择首开进入 Static。七列按行展示，服务工具栏和更多菜单分开。折叠和恢复侧栏分别量得 45 和 280 点，重开恢复上次选择与备注。无版本行的提示、四项备注键、刷新、菜单和顺序实测通过。新候选过滤掉该行。在设置页开服务、隐藏单项、恢复和隐藏整类后核对 showItem、PID 和退出清理。

PARITY module.zincsearch ZNS1 ZNS1.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 五个页签依原顺序，版本文字禁用手选。更多菜单只有环境变量与别名，无额外详情或服务底栏。空态与失败后仍可以返回版本管理。已保存的路径匹配失败版本时，默认阻断后续成员，勾选继续后依次执行。未覆盖有效选择，环境请求均拒绝。隐藏保持原进程和监测，恢复时沿用同一 PID。

## ZNS2

原版 Static 复用原 URL 文件名，解包提平，探测前按需建同级环境与数据，失败隔离到行。

保护边界 原 Static 文件名及解包层级，保留摘要、发布和目录保护。beta 后缀参与身份校验，不能以同号稳定版冒充。探测所需环境在临时目录准备，不向任意安装位置写入凭据或数据。

PARITY module.zincsearch ZNS2 ZNS2.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 14 个版本二次读取一致。稳定版 0.4.10 与 1.0.0-beta3 均按原发布文件名、URL 和 SHA-256 验收，提平后探测并公布。

PARITY module.zincsearch ZNS2 ZNS2.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未向外部程序旁写入 .env 或 data。探测使用私有临时环境，错误行不会发布为可用。合法平铺和单层包可用，无归属文件保持原样。

## ZNS3

原版 缺主文件才生成共享 env 和默认副本，六项模板，允许源码与导入另存。

保护边界 保留六项模板、原位置与初始化时机。私有写入和已有默认副本受保护。源码和原始日志不承诺过滤凭据，分享前需要检查。

PARITY module.zincsearch ZNS3 ZNS3.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 共享 zincsearch.env 首次访问按六项模板创建及备份，配置可编辑、导入和另存。现有桌面文件按原位置读取，已有主文件不补默认副本。每次写完等 800 毫秒，到期时合并停止或等待新代启动成功后再次停止。更晚提交的保存按编辑器跟进。配置与日志的着色依据原版编辑器参数。

PARITY module.zincsearch ZNS3 ZNS3.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 编辑器按原始环境文件载入，导入后未再编辑就保存不改原文件。取消打开和覆盖时源文件校验保持一致。普通服务失败不自动重试，显式操作或换代不重放旧请求。仅 opensearch.yml 走 YAML，高亮使用可见文本标记。其他配置和全部日志使用 INI，文件内容未因显示而改写。

## ZNS4

原版 解析首个等号并按项回填，传环境启动，等待两秒，按版本分别读 stdout 和 stderr。

保护边界 保留原环境、按版本的两条日志和两秒观察。沿用环境过滤、启动失败诊断中的凭据清理、私有进程目录与 HTTP 归属检查，只为 ZincSearch 区分关闭中的连接与在用端口。

PARITY module.zincsearch ZNS4 ZNS4.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 按首个等号解析含等号的值，重复键以末项为准。两个真实版本通过环境启动，索引重开成功，标准输出和错误流分别可追加、轮转及清空。停止使用 INT，超时后仍可对原 PID 重试。

PARITY module.zincsearch ZNS4 ZNS4.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 保留活动监听冲突及目录保护。关闭服务后浏览器持有 EOF 的 TCP 连接允许再次绑定，同端口还有 LISTEN 时拒绝。清空一条日志没有改动其他文件。重试后收回进程，保留所选安装。

## ZNS5

原版 任一版本运行才显示，点击读环境并按服务地址和端口打开 HTTP 根路径。

保护边界 按原触发时机重读地址并打开根路径，未填地址时使用既有回环默认值。保留本地浏览器入口既有的回环与所有者校验，外部地址不会直接打开。

PARITY module.zincsearch ZNS5 ZNS5.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 运行后点击绿色地球，0.4.10 在 60021、beta3 在 60430 分别打开回环 HTTP 根路径，实际重定向到 ./ui/。英文、中文各一次。

PARITY module.zincsearch ZNS5 ZNS5.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 停止后入口消失。地址与端口点击时重读，通配地址落回环。同端口的外部进程和不匹配的监听不能作为本服务转交浏览器。

## ZNS6

原版 侧栏、组、托盘和 MCP 按目标控制，安装后刷新，区分配置、两路日志与索引，删除限安装。

PARITY module.zincsearch ZNS6 ZNS6.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d MCP 安装后再查已装，重复请求复用。配置清单返回主文件和副本，日志清单分开 stdout 与 stderr。组、侧栏和托盘控制同一目标。

PARITY module.zincsearch ZNS6 ZNS6.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 页面删除正在运行的受管版本后检查进程、端口、安装根和缓存。保留原索引与共享配置，MCP 文件清单没有回传文件内容。
