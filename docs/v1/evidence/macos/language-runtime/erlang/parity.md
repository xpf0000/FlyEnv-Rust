# Erlang 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## ERL1

[独立前审](../../../../reviews/language-runtime/erlang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Erlang/Index.vue)

PARITY module.erlang ERL1 ERL1-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗从 Erlang 项目页到服务和版本往返，图标在 2 倍窗口原版与 Native 都量得 19×17。

PARITY module.erlang ERL1 ERL1-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 没有 Static 或 SDKMAN 页签。侧栏操作作用于项目，服务行不能单独启动 BEAM。

## ERL2

[独立前审](../../../../reviews/language-runtime/erlang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Erlang/index.ts)

PARITY module.erlang ERL2 ERL2-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 两个实际 erl 启动的 BEAM 分别报告 ERTS 16.4.0.6 和 15.2.5，第二个根为 /opt/local/lib/erlang。

PARITY module.erlang ERL2 ERL2-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 探测不以 OTP 的发行编号代替 ERTS。冷启和并发刷新后两行在各自目录产生不同标记。

## ERL3

[独立前审](../../../../reviews/language-runtime/erlang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Erlang/aside.vue)

PARITY module.erlang ERL3 ERL3-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d verify-erlang-projects 在两个私有端口回读版本、根和工作目录，独立重启后重开，旧进程和临时启动器均回收。

PARITY module.erlang ERL3 ERL3-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 未启动分布式节点。没有把 erlang 注册为可查询的 MCP 服务，随 CodePlay 移除的编译执行链不进入桌面项目。

## ERL4

[独立前审](../../../../reviews/language-runtime/erlang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.erlang ERL4 ERL4-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 服务表按版本、路径、备注、环境、别名和操作排列。两行版本为不可点击的文本，三点菜单绑定对应 erl。

PARITY module.erlang ERL4 ERL4-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 首选失联时显示回退但不覆盖存储。移动探针后的环境操作失败只出现一条通知，恢复刷新后可设定。

## ERL5

[独立前审](../../../../reviews/language-runtime/erlang-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Erlang/index.ts)

PARITY module.erlang ERL5 ERL5-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 受控的私有 PTY 记录 erlang@26 的公式安装、卸载和重新查询。原版 erlang/otp 发布链接及独立 MacPorts 表均有入口。

PARITY module.erlang ERL5 ERL5-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 取消不执行，异常退出可重试，名称和描述不符不列出。检测路径与已装 OTP 程序的 ERTS 版本分开。

## erlang.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Erlang/Index.vue)

PARITY module.erlang erlang.project-file-bindings erlang.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Erlang 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.erlang erlang.project-file-bindings erlang.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Erlang 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。
