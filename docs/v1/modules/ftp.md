# Pure-FTPd 与 ftp-srv · macOS

以 ../FlyEnv c39c72d 的 render/components/{FTP,FTPSRV}、fork/module/{PureFtpd,FTPSrv}、helper-go 对应源文件为准。对照[独立盲前审](../reviews/ftp-pre.md)，下列为实施与待验范围。

- FTS1 对照 FTP01–06。内建 ftp-srv 只有服务页，FTPSRV/Config.vue 未挂载。Pure-FTPd 另有版本管理和配置。按 Service.vue 和 Add.vue 共用表格与表单，保留两者不同的列名、占位、确认、选版和禁用条件。用户、密码可复制，根目录可打开。选 IP 复制地址不重新绑定。沿用平台接口排序，保留 127.0.0.1 回退。
- FTS2 对照 FTP17–19。内建监听器由模块独占，默认 0.0.0.0:21，被动 49152–65535。不进入 Homebrew 客户端或版本任务，不能按宿主 PID 杀进程。所有测试限定测试进程的临时回环监听。F/FTPSrv/index.ts 的 anonymous 仍须认证，按登录重读私有 ftp-srv.json。禁跨用户根目录访问，删除断开该用户会话。停服等连接和监听都结束再释放，重启失败保留可重试状态。原版 0119dac2、f84aed13、252c05bd 和 043533fa 的回归详见盲审。
- FTS3 账号写入按模块串行，校验修订、编辑保留位置、新增头插。按原格式保留用户数据与目录，macOS 不走 Windows 的旧文件移除。读取损坏数据返回错误，阻止覆盖。操作失败反馈给当前页，已完成步骤不声称撤销。
- PFT1 对照 FTP07–10、20。Pure-FTPd 仅读二进制版本标记，继续使用批量发现、指纹和版本缓存，只有 Homebrew、MacPorts。原模板按 FTPDir 渲染，绑定端口随当前配置读取。两者均无日志页。
- PFT2 对照 FTP11–16、20。Pure 账号调用受选版约束的 pure-pw，密码只经 stdin，参考 548e4c52。普通用户先按 1 MiB 上限读取配置与账户，再由 macOS 签名 Helper 固定三项操作管理本用户服务，参考 96a8f0bf、02efa6f5、7507ccd7。验证受信任路径、配置白名单、状态记录、启动回滚与确认整组退出。禁止测试触碰实际系统 job、真实账户或权限设置。Helper 实机待验。
