# Temporal 双向核对

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。修订 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 是起点，执行对象是本轮未提交工作区。见[复现条件](../README.md)和[前审范围](../../../../reviews/governance-pre.md)。

## TM1 · G1–G3、T1 正式导航与行操作

原版要求为 Temporal 四页，服务七列，运行时网页按钮，配置和日志另有二级选择，更多仅 PATH 与别名。
当前行为为 Temporal 四页，服务七列，运行时网页按钮，配置和日志另有二级选择，更多仅 PATH 与别名。沿用项目统一的居中 20 点图标和 32 点点击框。

PARITY module.temporal TM1 TM1.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f Temporal 的 33 对整窗包含服务、空表、运行、来源、配置和日志。七列表和两项菜单逐一对照。网页入口、两路 YAML 和四路日志在原层级。网页按钮加载与失败占用同一位置。

PARITY module.temporal TM1 TM1.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 检查服务表头、首行和错误行，再从运行回到停止。版本文字无选择动作，行菜单没有额外删除或克隆项。959 点收起，960 点展开并保留组内距，961 点取消内距。

## temporal.discovery · G2、G4、T1 已装与缓存

原版要求为 扫描 temporal-server，Cellar 查 temporal，--version 取 version 后数字，保留多版本与有效偏好。
当前行为为 扫描 temporal-server，Cellar 查 temporal，--version 取 version 后数字，保留多版本与有效偏好。正式扫描将程序身份与缓存关联，别名与 PATH 使用原生受管文件。

PARITY module.temporal temporal.discovery temporal.discovery.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 同一安装根的 temporal-server --version 首扫只探测两个有效程序和一个异常程序各一次。重开只重试异常程序，修好并再重开后三个均命中缓存。

PARITY module.temporal temporal.discovery temporal.discovery.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 移除过期偏好后首个可用版本为 1.31.2，没有选中 1.30.6 或失效副本。备注及 localtemporal 经重开保留，可从 Bash 和 Zsh 解析并独立撤销。

## TM2 · G5–G6、T1 Static 和卸载

原版要求为 仅 Static，temporal-V.tar.gz 解至 temporal/V/temporal-server，必要时提升子目录，执行 --version。
当前行为为 仅 Static，temporal-V.tar.gz 解至 temporal/V/temporal-server，必要时提升子目录，执行 --version。沿用受信来源、解压边界、程序身份和受管卸载凭据。外部安装不能据目录名物理删除。

PARITY module.temporal TM2 TM2.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 原版目录键 temporal 得到 20 行。归档 temporal-1.33.0.tar.gz 按正式入口发布 app/temporal/1.33.0/temporal-server，首次选择的文件是 server/temporal/config/temporal-v1.33.0.yaml。损坏包重取后的 SHA-256 为 819484412a70b5a1719bd9a96c1b856be2db2ff83b17800684118a4208f7a852。

PARITY module.temporal TM2 TM2.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 重复目录查询未改缓存时间。取消保留完整归档并清除暂存，替换程序或删除确认不符不移除安装。核对传输调用，没有为成功路径新增摘要清单请求。

## TM3 · G9–G10、T2 Server、UI 配置与日志

原版要求为 Server 按完整版本，UI 共享，两者分别初始化 YAML 与默认副本，四路日志，未选仅 UI 两路。
当前行为为 Server 按完整版本，UI 共享，两者分别初始化 YAML 与默认副本，四路日志，未选仅 UI 两路。沿用文件身份、可访问目录及过期修订检查，越界或旧文档不落盘。

PARITY module.temporal TM3 TM3.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 首装正式页读回 server/temporal/config/temporal-v1.33.0.yaml 的 visibility.db。完整版本隔离 Server，共用 UI。没有选择时仅枚举 UI 的两路日志。

PARITY module.temporal TM3 TM3.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 另存至两处不改原文，用户取消覆盖留下 existing=old。保持配置不变时 PID 15191 未重启，实际改 HTTP 监听端口 后换成 16073，新监听为 [59984, 60171]。日志轮转后只操作新文件。

## TM5 · G8、T2–T3 主服务和命名空间

原版要求为 --config-file 绝对路径 start，SQLite 双库，成功后可选 CLI 逆字典序首项，三次延时创建 default 不阻塞启动。
当前行为为 绝对路径 --config-file 后接 start，default.db 和 visibility.db 落盘。任一 SQLite 使用相对 databaseName 时，进程工作目录与两库的校验根一致。隐藏的 CLI 以自己的 operator 进程初始化 default，没启动开发服务器。CLI 逆字典序只在可验证的程序中选择。三次延时重试不阻塞服务，按本实例 gRPC 地址及代次执行，不向其他 7233 端口写数据。

PARITY module.temporal TM5 TM5.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 绝对路径 --config-file 后接 start，default.db 和 visibility.db 落盘。隐藏的 CLI 以自己的 operator 进程初始化 default，没启动开发服务器。 以同一桌面根重开，79945 → 80665，客户端读回结果见 service.direct。

PARITY module.temporal TM5 TM5.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 暂停私有进程 94756 达到 10 秒时，旧开关、端口 [57544, 57545] 与两份登记仍保留。恢复后重试才释放。另以外部占位触发两次失败，未终止占位进程。

## TM6 · T4 按需安装、启动与打开 UI

原版要求为 点击后查本地，缺失才查 GitHub latest 并取精确平台包，确认终态和启动后按 UI YAML 端口打开。
当前行为为 点击后查本地，缺失才查 GitHub latest 并取精确平台包，确认终态和启动后按 UI YAML 端口打开。保留既有包来源、安装身份、就绪监听和父服务代次检查。

PARITY module.temporal TM6 TM6.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 旧安装的 UI 直接复用。另用空根经 latest 首次安装 ui-server 2.61.0，打开两次均为进程 37262，服务为 37139，四路日志可读。

PARITY module.temporal TM6 TM6.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 未启动父服务不写 UI 日志。占用目标端口或伪造 UI 登记时拒绝发布，保留原 PID。遇到上游 403 如实报错，独立重试才安装成功。

## TM7 · G8、G11、T4–T5 父子进程与消费者

原版要求为 已确认 UI 可复用并单独登记，停父先停 UI，失败保留父服务，独立停止不丢父登记，退出回收归属树。
当前行为为 已确认 UI 可复用并单独登记，停父先停 UI，失败保留父服务，内部 retire 和 stop_panel 回收 UI 时保留父登记，uiOnly 无单独按钮，退出回收归属树。原版隐藏已有安装项会尝试停服。新版保留已监管进程、终端及任务，显隐只改变导航。

PARITY module.temporal TM7 TM7.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 独立面板重复打开时仅一个 PID。暂停 UI 47869 后停止超时保留三份登记，重开 UI 49105 仍是父进程 47834。组控按目标从进程 14559 切至 15191，托盘停止 16073。MCP 按 1.30.6 启动 10316 并重启为 10419，没有改写页面偏好。

PARITY module.temporal TM7 TM7.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 未将 UI 当成父进程。主服务退出后父服务与伴随登记、三个监听均消失。隐藏模块、还原及隐藏分组期间仍为同一进程 28077。实际退出负责释放，未给显隐开关增加停服副作用。
