# frpc 与 frps 原版 macOS 窗口基准

2026-12-16 在 macOS arm64 采集原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。英文浅色 1200×800、中文深色 900×800 各有 28 张 frpc 和 10 张 frps [原图](shots/)。[布局记录](shots/layout.jsonl) 保存 CSS 坐标及部分可见文本，[调用记录](shots/receipts.jsonl) 保存合成配置、IPC 顺序、读取和监听回收。详见[前审](../../../../reviews/frp-plugin-pre.md)和[迁移清单](../../../../modules/frp-plugin.md)。

## 范围与结果

- 挂载两个插件的原版 Index、aside、Config、Logs 和客户端 Proxies、ConfigList。执行各自 controller、共享 renderer、ForkTerminalRequest、插件词典、AppModuleSetup、ServiceSwitch、ServiceManager、VersionManager 静态表、Conf、Log、Monaco 及原版样式。保留 ElConfigProvider 与原版语言加载器。每次只挂载当前插件的侧栏项，宽度分别为 280 和 45。编辑器按共享夹具选择 vs-dark。
- 两端分别检查停止、运行、忙碌、静态版本表、配置读取失败和恢复、主日志与空日志。安装版本为 0.65.0，另列未安装的 0.64.0。[服务端运行](shots/original-en-1200-light-frps-service-running.png)时，自定义目录按钮之后出现管理面板按钮。点击后先显示等待状态，成功返回时捕获回环 URL 并阻止外开。返回空地址时[英文界面也显示中文提示](shots/original-en-1200-light-frps-dashboard-disabled.png)。
- 客户端覆盖加载、空代理表、三行代理、五类表单、空名称校验、证书和密钥选择取消、确认与取消删除。编辑 [HTTPS](shots/original-en-1200-light-frpc-proxy-edit-https.png) 时回填两行域名和合成路径。旧 stcp 行禁用编辑，仍可删除。新增 TCPMUX 时记录去空域名与 httpconnect。[模拟重启失败](shots/original-zh-900-dark-frpc-proxy-restart-failed.png)后，已保存与应用失败同时提示，更新后的表仍有四行。
- [配置列表](shots/original-zh-900-dark-frpc-profiles-list.png)中启动项为 frpc.toml，另有 office.toml。覆盖备注失焦、新建抽屉、创建 staging.toml、确认删除和编辑指定文件。遵循原版 17206b68 的宿主编辑器路径，直接打开 office.toml 后离开，再次进入配置页读取 frpc.toml。第一次用合成 Enter 事件在离屏窗口未观察到保存，改为显式派发 blur 后收到 setConfigNote。未验真实键盘、输入法或系统文件选择器。

## 隔离与复核

Vite 在 macOS 禁网沙盒中构建 Git 临时归档，只借用原版已安装依赖。复用 ai-memory-window 的隔离 Electron 离屏宿主，限制资源请求至本地包和 data URL，拒绝新窗口、导航与权限。路由、服务 setup、存储、文件、运行状态和 IPC 响应均为内存夹具，客户端使用原版 defaultConfig、normalizeProxy 与 proxyToToml。服务端使用无凭据的合成 TOML。未访问真实配置、下载、启动服务、打开隧道或运行 NSH。截图只验证渲染器行为，后端文件、权限、进程及真实 IPC 仍需分别验收。

在仓库根执行以下命令。第一条已离线验证 76 张图的唯一性、SHA-256、尺寸、状态、布局和调用记录。复拍需相邻原版仓库及现有 Electron 依赖。本次执行第二条采集命令时使用默认输出目录，成功退出后临时归档、用户目录与构建产物均已回收。下方使用独立目录便于复拍比对。

```sh
python3 -B docs/v1/evidence/macos/original/frp-plugin/verify.py
shots="$(mktemp -d)"
python3 -B tests/parity/frp-plugin-window/probe.py --screenshots-dir "$shots"
python3 -B docs/v1/evidence/macos/original/frp-plugin/verify.py "$shots"
```
