# Tomcat 静态安装独立后审

2026-12-24，tomcat-independent-post（/root/post）。macOS arm64。对照[前审](tomcat-pre.md)、原版 c39c72df、Rust 75bc79e8 至 ddadf01a 及工作区，核查[双向证据](../evidence/macos/tomcat.md)、[补验](../evidence/macos/tomcat-static.md)与 /tmp/tomcat-goal.ArlO5c 原始输出。本轮未重跑业务。

## tomcat.static

- 原版 Tomcat/index.ts 与 Base/index.ts 使用版本表、static-tomcat 缓存和 catalina.sh 安装标志。三份用户决定的目标、行为和范围均与前审相符。[来源](../approvals/module.tomcat-static-source.json)保留 Apache 固定地址和三段数字版本，逐行排除异常。moduleFeed 1/1，独立解析保留正常行、数字键相同的不同版本文本，精确重复只出现一次。
- 7cc514a3 的 static.log 实窗 54450 从空根安装 10.1.63，返回版本页后验证 catalina.sh version，确认首次选择、取消卸载、错误短语禁用、确认删除及 server.xml 保留。[进度授权](../approvals/module.tomcat-static-progress.json)允许沿用共享字节详情及取消。progressRetry 63224 和 uiResults 退出 0。观察到控制台首次 2%，下载截图 4%，切回 11%，其他行禁用，取消后可重试且无发行和暂存。前次把有总量的进度正文当作字节而等待失败，字节详情按共享实现核查。
- [缓存授权](../approvals/module.tomcat-static-cache.json)限可解压却缺启动文件。incompleteT 2/2，缺文件零字节报错，手动重试接收 14815539 字节。另一例私有副本写入 65536 字节时取消，旧原件保留，再试零网络。archiveFixture 1/1 为模拟下载内容。cacheRetry 1/1 覆盖旧包命中、截断包自动重取、网络收到 212992 字节时取消，重试使用有效缓存。拒绝指纹仅保留在模块实例内。sharedT 1/1，其他发布者沿用默认重试，见[共享回调复核](tomcat-download-impact.md)。
- removeTest 1/1 验证无凭据、旧凭据及跨安装目录重叠均拒删。首次后审发现当前目录凭据不能证明正在运行的安装身份。修复后 packages.rs 在操作锁内复查目录和启动计划，service.rs 的 matches_install 同时校验 bin 和运行时发行指纹，停止失败直接返回，移除前再验目录。replacedT 1/1，双根运行时同路径替换并取得新凭据，拒绝卸载，原 PID 73460 与替换文件保留。复位后原 JSP 可访问，重新确认才停机删除，端口 63444 可绑定，另一发行和配置均保留。该例直接调用 Rust 正式接口，未模拟每个文件操作间的并发替换。

APPROVED，仅签署 tomcat.static。保留前轮失败及实测边界，不扩展到其他平台、包管理器或整目标。

PARITY module.tomcat tomcat.static tomcat-independent-post APPROVED 22b79cc2a7783c5245daf70c0ee59d12fc7f017750a7f6dadf990933e4933b3d

## 目标场景复核

tomcat-independent-post 核对 4fc2309d 后增量及目标索引，结论限本项 macOS 行为。

versions.change TC17 真实归档发布后脚本确认 10.1.63，取消和错误短语均保留目录，确认卸载保留配置。系统安卸另据已授权的 @10 回执。

static.initial TC18 对照 unknown、received 共享窗口帧，未知总量及已收 1 KiB 时轨道 326 px，填充均为零。未据夹具推断实际下载速度。

static.partial TC19 正式窗口回连后 45/410 px 约 11%，与 2× 截图换算相符。25% 组件帧单独核对，不替代真实传输。

static.cancel TC20 原任务跨页回连，其余行禁用。取消后无暂存或已发布目录，恢复后可以重新发起。

tasks.owner TC27 真实任务回连与 downloadNew 7/7 分开核对。单模块排斥重复申请，取消释放暂存，termOwner 核对同键不同提供方和关闭回收。
