# 静态版本行 · macOS arm64

- python3 -B tests/ui/verify-nginx-progress.py OUTPUT。nsh test 实例挂载 VersionManager 生产组件，固定 800×600，两倍图。受控 Transfer 给出四种状态，非真实网络采样。以 [100%](progress/complete.png) 的纯色中心线为基准。用 magick 各帧 -depth 8 rgb:- 读 y=433、x=[355,681)，数 RGB(21,104,226) 填充像素，除以 2 换回逻辑宽度。整段 326 px，163 pt。文字有断言，另一个版本的卸载按钮均禁用。
- 真实 App.tsx 证据沿用 [直接消费](static-consumer.md) 的复制、互斥与取消重试及 [卸载](uninstall.md) 的双版本实测。静态表的 Cancel 是起点已有的在途任务取消保护，原版只锁定。当前保持取消及离页回连。下载中跨页取消的真实代理反例见 [实测索引](../module.nginx.md)。未引入新下载来源。

PARITY module.nginx nginx.goal.static-ui nginx.goal.static-ui.forward 4b159b4d4088e580e37e91c56c4eed3928188190 真实行复制发行地址，受控 25% 帧填充 80/326 像素，100% 帧填充 326/326。

PARITY module.nginx nginx.goal.static-ui nginx.goal.static-ui.reverse 4b159b4d4088e580e37e91c56c4eed3928188190 未知总量 0 B 与 1.0 KiB 两帧均为 0/326，下载时另一行禁用，跨页取消未发布。

[首帧](progress/unknown.png) · [仅字节](progress/received.png) · [部分进度](progress/known.png)
