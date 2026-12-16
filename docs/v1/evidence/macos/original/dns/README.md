# DNS Server 原版 macOS 视觉对照

以相邻仓库 master 的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 为准，当前仓库起点 feb56bd。ui-reference 未找到 DNS 命名截图。按[前审](../../../../reviews/dns-pre.md)的 DSP04–09，复用 tests/parity/original-renderer/composer-probe.py 的离屏 Electron 宿主。录制的是原版 src/render/components/DNS 下 Index、aside、service、Config 和 dns.ts，含原版 Conf、Monaco、Element Plus、Pinia、语言文件及浅深色样式。侧栏仅挂载 DNS。f328799d 增加的绑定设置按真实原版组件操作。

| 界面状态 | 英文浅色 1200×800 | 中文深色 900×800 |
| --- | --- | --- |
| 空闲，多个网卡 | [图](shots/original-en-1200-light-idle.png) | [图](shots/original-zh-900-dark-idle.png) |
| 选择第二个 IP 后启动，收到三行日志 | [图](shots/original-en-1200-light-running.png) | [图](shots/original-zh-900-dark-running.png) |
| 配置原文 | [图](shots/original-en-1200-light-config.png) | [图](shots/original-zh-900-dark-config.png) |
| 常用设置 | [图](shots/original-en-1200-light-common.png) | [图](shots/original-zh-900-dark-common.png) |
| 展开 bind 选项 | [图](shots/original-en-1200-light-bind.png) | [图](shots/original-zh-900-dark-bind.png) |
| 保存后服务页固定地址 | [图](shots/original-en-1200-light-fixed.png) | [图](shots/original-zh-900-dark-fixed.png) |

dns-adapters.mjs 只在内存中提供文件、系统网卡、IPC 回执和日志。内置默认 JSON 取自 src/fork/module/DNS/index.ts 的两组初始化值。主机地址、日志与命令结果为测试数据，未启动 DNS、发送网络请求或改变 macOS 配置。点击 IP 下拉选择只改显示，保存 bind 才写入模拟文件。清空及启停操作验证界面和状态流转，真实网络及系统行为另验。

原版 Conf/setup.ts 会把 types.dns 记在 PWS-CONF-STORE。首次双语录制时，上一个窗口停留在常用设置，中文窗口进入了同一设置，等待原文编辑器超时。复拍脚本保留同一隔离会话，先验证这一行为再切回原文。测量见 [layout.jsonl](shots/layout.jsonl)，各元素数组依次为 x、y、宽、高、文字色、字号。截图按 Retina 2 倍像素保存。

在仓库根目录重跑，需要相邻原版已安装对应 Electron 依赖。源码归档、依赖副本、用户目录与缓存位于自动清理的独立临时目录。

```sh
D=docs/v1/evidence/macos/original/dns
LC_ALL=en_US.UTF-8 python3 -B "$D/dns-probe.py" --screenshots-dir "$D/shots"
(cd "$D/shots" && shasum -a 256 -c sha256.txt)
```
