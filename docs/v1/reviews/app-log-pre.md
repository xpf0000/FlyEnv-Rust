# 应用日志前审

固定原版 c39c72df。侧栏 Aside/Index.vue 的按钮加载 AppLog/btn.vue，进入 AppLog/log.vue 的右侧 75% 抽屉。抽屉有标题、关闭、只读 Monaco、定位文件和清空两个底部按钮。首次打开滚到底，后续追加仅在读者处于底部时跟随；关闭销毁编辑器。原版按打开时的文件存在性启用工具，清空直接截断。完整内容保存在同一个 Server.BaseDir/app.log。重新启动读回历史；没有自动轮转或滚动备份。

- renderer/main.ts 安装 AppLogStore 监听，store.ts 读取原文件，合并接收的 APP-On-Log 行，最后一条后 1000ms 以换行连接并保存。清空取消定时保存并清空文本。fork/Fn.ts 的 AppLog、AppLogSend 以及 main/core/IPCHandler.ts 连接服务结果与该文件。Nginx、Redis 等模块写入真实服务启停事件。独立的 main/core/Logger.ts 另有用途。
- 历史 519fb0a0 与 7d445fc7 包含此抽屉及存储；2c815da0 经 IPC 访问文件。原版中 main/core/AppLog.info 使用 debug 标志，fork 的 AppLog 正确区分 info/error/debug；服务事件沿用 fork 分级。
- 原生应用层拥有该数据根唯一 app.log。服务 owner 仍执行完整业务，只把已注册模块、动作、回执状态/PID 或稳定错误码给日志。查看窗口无需持续打开。读取采用共享身份游标，外部替换/截断从实际新内容恢复；清空核对当前文件身份。文件路径与写入文本不接受 renderer 输入。
- 验收包含全新根无文件、真实服务动作写入、打开/关闭/重开、长历史、跟随与人工滚动、清空后追加、外部替换和链接拒绝。另回归服务日志已有的三项工具、清空确认、缺失态和增量读取。macOS 实机记录独立于其他平台与系统 Finder 操作。
