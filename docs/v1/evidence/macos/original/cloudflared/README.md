# Cloudflared 与 Cloudflare Tunnel 原版 macOS 对照

本仓库起点 d058165，原版固定在 ../FlyEnv 的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。ui-reference 中未找到对应名称的截图。对照[模块清单](../../../../modules/cloudflared.md)及[独立前审](../../../../reviews/cloudflared-pre.md)的 CFP01、02、04–09，使用 tests/parity/original-renderer 的离屏 Electron 宿主。两种窗口均按双倍像素保存。

从 src/render/components/Cloudflared 直接加载 Index、aside 和共用的 ServiceManager/base、VersionManager。CloudflareTunnel 加载 Index、List、aside、ASide、setup、add、edit、addDNS、editDNS、Logs。沿用 src/render/style/index.scss、light.scss、dark.scss、原版 Tailwind 和 Element Plus。侧栏仅放置这两个模块。

| 状态 | 英文浅色 1200×800 | 中文深色 900×800 |
| --- | --- | --- |
| 客户端未安装 | [图](shots/original-en-1200-light-cloudflared-empty.png) | [图](shots/original-zh-900-dark-cloudflared-empty.png) |
| 客户端已安装两个版本 | [图](shots/original-en-1200-light-cloudflared-installed.png) | [图](shots/original-zh-900-dark-cloudflared-installed.png) |
| Static | [图](shots/original-en-1200-light-cloudflared-version-static.png) | [图](shots/original-zh-900-dark-cloudflared-version-static.png) |
| Homebrew | [图](shots/original-en-1200-light-cloudflared-version-brew.png) | [图](shots/original-zh-900-dark-cloudflared-version-brew.png) |
| 隧道空列表 | [图](shots/original-en-1200-light-cloudflared-tunnel-empty.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-empty.png) |
| 缺少客户端 | [图](shots/original-en-1200-light-cloudflared-tunnel-missing.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-missing.png) |
| 新建隧道 | [图](shots/original-en-1200-light-cloudflared-tunnel-add.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-add.png) |
| 选择区域 | [图](shots/original-en-1200-light-cloudflared-tunnel-zones.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-zones.png) |
| 自动回填并填写域名 | [图](shots/original-en-1200-light-cloudflared-tunnel-ready.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-ready.png) |
| 模拟创建失败 | [图](shots/original-en-1200-light-cloudflared-tunnel-failed.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-failed.png) |
| 未激活且已有一条规则 | [图](shots/original-en-1200-light-cloudflared-tunnel-locked.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-locked.png) |
| 展开区收起 | [图](shots/original-en-1200-light-cloudflared-tunnel-collapsed.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-collapsed.png) |
| 隧道操作菜单 | [图](shots/original-en-1200-light-cloudflared-tunnel-menu.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-menu.png) |
| 编辑隧道 | [图](shots/original-en-1200-light-cloudflared-tunnel-edit.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-edit.png) |
| 模拟启动中 | [图](shots/original-en-1200-light-cloudflared-tunnel-starting.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-starting.png) |
| 运行与链接 | [图](shots/original-en-1200-light-cloudflared-tunnel-running.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-running.png) |
| 重复域名拦截 | [图](shots/original-en-1200-light-cloudflared-rule-duplicate.png) | [图](shots/original-zh-900-dark-cloudflared-rule-duplicate.png) |
| 新增HTTPS规则 | [图](shots/original-en-1200-light-cloudflared-rule-add.png) | [图](shots/original-zh-900-dark-cloudflared-rule-add.png) |
| 两条规则 | [图](shots/original-en-1200-light-cloudflared-rule-list.png) | [图](shots/original-zh-900-dark-cloudflared-rule-list.png) |
| 规则操作菜单 | [图](shots/original-en-1200-light-cloudflared-rule-menu.png) | [图](shots/original-zh-900-dark-cloudflared-rule-menu.png) |
| 编辑规则 | [图](shots/original-en-1200-light-cloudflared-rule-edit.png) | [图](shots/original-zh-900-dark-cloudflared-rule-edit.png) |
| 日志抽屉 | [图](shots/original-en-1200-light-cloudflared-tunnel-log.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-log.png) |
| 规则删除确认 | [图](shots/original-en-1200-light-cloudflared-rule-delete.png) | [图](shots/original-zh-900-dark-cloudflared-rule-delete.png) |
| 未激活且无规则 | [图](shots/original-en-1200-light-cloudflared-rule-empty.png) | [图](shots/original-zh-900-dark-cloudflared-rule-empty.png) |
| 隧道删除确认 | [图](shots/original-en-1200-light-cloudflared-tunnel-delete.png) | [图](shots/original-zh-900-dark-cloudflared-tunnel-delete.png) |

## 操作与边界

- Cloudflared 进入即请求扫描。无安装仍默认选中服务。六列表格没有服务启停列。版本页为 Static、Homebrew，点击网站按钮只记录 GitHub 发布页地址。
- Cloudflare Tunnel 只显示服务一个页签。新增检查无客户端错误、短于 24 字符不查区域、Zone 选择后联动 Zone ID、账户与域名、创建失败不保存、重试后首条规则缺省 HTTP。规则弹窗复用同一个 ZoneDict。
- 列表默认展开。模拟未激活且已有隧道时，隧道新增入口为锁。已有规则时规则新增入口也锁定，删除末条规则后仍可打开第一条规则表单。授权状态来自测试对象。
- 共享样式仅在行悬停时显示启动按钮。探针向原版 SVG 派发点击事件，停止后检查启动控件重新挂载。操作按钮调用原版 CloudflareTunnel 类。模拟启动先发进度再回终态。仅运行时链接可打开，公网地址使用 HTTP，本地地址按规则的协议生成。新增 HTTPS 规则时检查重复域名提示。运行中新增和编辑触发 stopService、start。删除规则只本地保存。日志由实例 id 对应的错误日志载入。
- 版本和扫描、站点列表、授权状态、文件、持久化、IPC、链接和系统剪贴板均隔离在内存适配器。所有字段为虚构样例，域名属于 .test。没有读取真实账户、令牌、设备或用户数据，没有发送网络请求、建立隧道或操作实际 DNS 记录。截图只验证原版组件渲染和交互，不证明真实连通性或 Rust 端行为。

[控件布局](shots/layout.jsonl)、[运行结果](shots/renderer.log)和[截图校验和](shots/sha256.txt)与截图同目录。macOS 复拍需相邻原版已安装对应 Electron 依赖。源码归档、依赖副本及隔离用户目录自动清理。

```sh
D=docs/v1/evidence/macos/original/cloudflared
LC_ALL=en_US.UTF-8 python3 -B "$D/cloudflared-probe.py" --screenshots-dir "$D/shots"
(cd "$D/shots" && shasum -a 256 -c sha256.txt)
```
