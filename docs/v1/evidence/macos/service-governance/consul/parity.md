# Consul 双向核对

原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。修订 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 是起点，执行对象是本轮未提交工作区。见[复现条件](../README.md)和[前审范围](../../../../reviews/governance-pre.md)。

## consul.navigation · G1–G3、C1 侧栏与服务页

原版要求为 Consul 四页，运行行才有网页、数据目录及编辑，服务七列，更多仅 PATH 与别名。
当前行为为 Consul 四页，运行行才有网页、数据目录及编辑，服务七列，更多仅 PATH 与别名。沿用项目统一的居中 20 点图标和 32 点点击框。

PARITY module.consul consul.navigation consul.navigation.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f Consul 的 27 对整窗包含服务、空表、运行、来源、配置和日志。七列表和两项菜单逐一对照。仅运行后出现地球、目录及编辑笔。旧目录未获授权时沿用既有授权处理。

PARITY module.consul consul.navigation consul.navigation.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 检查服务表头、首行和错误行，再从运行回到停止。版本文字无选择动作，行菜单没有额外删除或克隆项。959 点收起，960 点展开并保留组内距，961 点取消内距。

## consul.discovery · G2、G4、C1 已装和当前版本

原版要求为 按 consul version 输出取 v 后数字，实路径去重，缓存有效结果，失效偏好回首个可用项。
当前行为为 按 consul version 输出取 v 后数字，实路径去重，缓存有效结果，失效偏好回首个可用项。正式扫描将程序身份与缓存关联，别名与 PATH 使用原生受管文件。

PARITY module.consul consul.discovery consul.discovery.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 同一安装根的 consul version 首扫只探测两个有效程序和一个异常程序各一次。重开只重试异常程序，修好并再重开后三个均命中缓存。

PARITY module.consul consul.discovery consul.discovery.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 移除过期偏好后首个可用版本为 2.1.1，没有选中 2.0.3 或失效副本。备注及 localconsul 经重开保留，可从 Bash 和 Zsh 解析并独立撤销。

## consul.sources · G5–G6、C1 Static 和卸载

原版要求为 按 consul 查列表，缓存 consul-V.zip，目录 consul/V/consul，行名 Consul-V，缓存命中不再查网。
当前行为为 按 consul 查列表，缓存 consul-V.zip，目录 consul/V/consul，行名 Consul-V，缓存命中不再查网。沿用受信来源、解压边界、程序身份和受管卸载凭据。外部安装不能据目录名物理删除。

PARITY module.consul consul.sources consul.sources.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 原版目录键 consul 得到 7 行。归档 consul-2.1.1.zip 按正式入口发布 app/consul/2.1.1/consul，首次选择的文件是 server/consul/consul-2.json。损坏包重取后的 SHA-256 为 f8ab4b38edbabb4fe789491e007711122d47a4ef3c60f81cf1d82f3ce071bad2。

PARITY module.consul consul.sources consul.sources.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 重复目录查询未改缓存时间。取消保留完整归档并清除暂存，替换程序或删除确认不符不移除安装。核对传输调用，没有为成功路径新增摘要清单请求。

## consul.packages · G7、C2 两种包管理器

原版要求为 首次空表并行补 hashicorp/tap 和查 consul，新增后尝试刷新，MacPorts 核描述、版本与可执行文件。
当前行为为 首次空表并行补 hashicorp/tap 和查 consul，新增后尝试刷新，MacPorts 核描述、版本与可执行文件。原有第三方 tap 写入、管理器身份及命令执行需授权。

PARITY module.consul consul.packages consul.packages.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 首次空表同时发起 hashicorp/tap 的授权流程及 consul 查询。隔离管理器核对新增后重读、MacPorts 描述、安装状态和 clean 后 install 的顺序。

PARITY module.consul consul.packages consul.packages.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 拒绝添加 tap 的日志没有写操作。MacPorts 复制 sudo port 短命令，实际执行仍用已确认的私有管理器。取消卸载无变更。

## consul.files · G9–G10、C3 配置和单日志

原版要求为 主版本共享 consul-M.json 与 consul-M.default，缺主文件时初始化，日志只读 consul.log。
当前行为为 主版本共享 consul-M.json 与 consul-M.default，缺主文件时初始化，日志只读 consul.log。沿用文件身份、可访问目录及过期修订检查，越界或旧文档不落盘。

PARITY module.consul consul.files consul.files.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 首装正式页读回 server/consul/consul-2.json 的 bootstrap_expect。共享主版本配置，默认副本无 .json 后缀，查看的是单一 consul.log。

PARITY module.consul consul.files consul.files.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 另存至两处不改原文，用户取消覆盖留下 existing=old。保持配置不变时 PID 99851 未重启，实际改 ports.http 后换成 811，新监听为 [58529, 58005, 58006, 58007, 58008]。日志轮转后只操作新文件。

## consul.server-lifecycle · G8、C3–C4 服务和数据目录

原版要求为 目标 bin 的目录传给 agent，按主版本初始化，绑定本机首选 IP，INT 最多 60 秒，超时保留登记。
当前行为为 agent 以请求程序的目录和对应数据根启动。单节点完成选主，额外 16 秒 INT 延迟用例保留登记直至实际退出。原版以本机首选 IP 作绑定。本次保持单机回环、私有配置快照、已授权数据根和真实选主验证，不对外暴露端口。

PARITY module.consul consul.server-lifecycle consul.server-lifecycle.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f agent 以请求程序的目录和对应数据根启动。单节点完成选主，额外 16 秒 INT 延迟用例保留登记直至实际退出。 以同一桌面根重开，76744 → 77726，客户端读回结果见 service.direct。

PARITY module.consul consul.server-lifecycle consul.server-lifecycle.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 暂停私有进程 88194 达到 60 秒时，旧开关、端口 [56502, 56503, 56504, 56505, 56506] 与两份登记仍保留。恢复后重试才释放。另以外部占位触发两次失败，未终止占位进程。

## consul.web · C4 点击网页与选择目录

原版要求为 运行时按当前主版本 JSON 的 ports.http 打开回环 /ui/，无效回退 8500，目录更改按 bin 持久化。
当前行为为 运行时按当前主版本 JSON 的 ports.http 打开回环 /ui/，无效回退 8500，目录更改按 bin 持久化。未授权的旧数据仍需原有授权，未凭偏好记录自动接管。

PARITY module.consul consul.web consul.web.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 运行工具栏出现 /ui/ 入口。版本对应的 JSON 取 ports.http，缺省取 8500。运行时的目录定位和编辑与当前程序绑定。

PARITY module.consul consul.web consul.web.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 停止时常规目录工具及网页入口都消失。拒绝系统选目录时不覆盖原目录。只有旧数据目录缺少授权时保留单独的授权入口。

## consul.consumers · G1、G8、G11、C4 组控与外部入口

原版要求为 开关不导航，组控保留交互意图，启动目录按请求版本解析，外部配置和日志按原名返回。
当前行为为 开关不导航，组控保留交互意图，启动目录按请求版本解析，外部配置和日志按原名返回。原版隐藏已有安装项会尝试停服。新版保留已监管进程、终端及任务，显隐只改变导航。

PARITY module.consul consul.consumers consul.consumers.forward 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 组控按目标从进程 99214 切至 99851，托盘停止 811。MCP 按 2.0.3 启动 8845 并重启为 9432，没有改写页面偏好。

PARITY module.consul consul.consumers consul.consumers.reverse 5bf84a767aa4e9e3c41f5f6b7d015cc54020235f 隐藏模块、还原及隐藏分组期间仍为同一进程 26548。实际退出负责释放，未给显隐开关增加停服副作用。
