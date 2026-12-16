# NTP Server 原版 macOS 界面基准

2026-12-16，macOS arm64。固定 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，插件 0.1.7。历史提交 `e88ef474` 引入该插件。[采集脚本](../../../../../../tests/parity/ntp-plugin-window/)按 `plugins/ntp-server/render`、`config.ts` 及 `tests/config.test.ts` 选取场景，包含三种模式切换、旧字段清除、无效端口和冻结时间的回归样例。

采集实际 Vue 页面、插件侧栏条目、ServiceManager、VersionManager 静态列表、Conf、Common、Log、Monaco 及原版样式。外层只挂载相关导航与内容。使用隔离的 Electron 窗口、临时 HOME、非持久会话、禁止外部请求和导航的渲染器。Vite 在禁止网络和限制写入的沙箱内构建。安装状态、ServiceManager 的 setup、静态版本清单、IPC、文件及监听器均由[本地夹具](../../../../../../tests/parity/ntp-plugin-window/adapters.mjs)提供。未联网、安装软件、启动服务、查询时间服务器、保存配置或操作个人文件。默认上游域名仅出现在配置文本中。

## 对照

每种语言有 18 个状态，完整名称见[回执](shots/receipts.jsonl)。[布局](shots/layout.jsonl)按 CSS 像素记录窗口、控件、标签和编辑器。[离线检查](verify.py)核对 36 张图的尺寸、[SHA256](shots/sha256.txt)、唯一性、请求与监听器回收情况。

| 状态 | 英文浅色 1200×800 | 中文深色 900×800 |
| --- | --- | --- |
| 已运行 | [使用说明入口](shots/original-en-1200-light-ntp-plugin-service-running.png) | [使用说明入口](shots/original-zh-900-dark-ntp-plugin-service-running.png) |
| 使用说明 | [IPv4](shots/original-en-1200-light-ntp-plugin-usage-ipv4.png) | [IPv6](shots/original-zh-900-dark-ntp-plugin-usage-ipv6.png) |
| 版本管理 | [Static](shots/original-en-1200-light-ntp-plugin-version-static.png) | [Static](shots/original-zh-900-dark-ntp-plugin-version-static.png) |
| 实时 | [三列](shots/original-en-1200-light-ntp-plugin-config-real.png) | [两列](shots/original-zh-900-dark-ntp-plugin-config-real.png) |
| 偏移 | [负两小时](shots/original-en-1200-light-ntp-plugin-config-offset.png) | [负两小时](shots/original-zh-900-dark-ntp-plugin-config-offset.png) |
| 冻结 | [本地时间](shots/original-en-1200-light-ntp-plugin-config-frozen.png) | [本地时间](shots/original-zh-900-dark-ntp-plugin-config-frozen.png) |
| JSON | [默认配置](shots/original-en-1200-light-ntp-plugin-config-source.png) | [偏移草稿](shots/original-zh-900-dark-ntp-plugin-config-offset-source.png) |
| 日志 | [服务](shots/original-en-1200-light-ntp-plugin-log-service.png) | [启动错误](shots/original-zh-900-dark-ntp-plugin-log-start-error.png) |

- 服务版本夹具为 0.0.3，静态表另有 0.0.2。模拟停止时无说明入口。启动状态下的使用说明将 0.0.0.0、:: 分别显示为 127.0.0.1、::1，UDP 端口为 12300。取值失败显示配置页提示，模拟停止后弹窗消失。
- 初始化失败显示夹具消息和重试按钮。重试后选中源码，检查可见的 Monaco 实例。公共配置页记住上次选中的标签，后台存在编辑器模型时也可能正在显示表单。两套编辑器均使用 vs-dark、字号 16、行高 2。
- 关闭上游同步后服务器输入消失。UDP 端口设为 0 显示错误，保留上次有效 JSON。偏移三组预设依次写入 604800、31536000 和 −7200 秒。通过 Monaco 草稿切换至固定时刻 2030-02-01T04:00:00.000Z，Asia/Shanghai 显示 12 点。返回实时模式后核对时钟字段，随后用无效 JSON 检查错误状态。未操作系统日期。
- 配置外卡 y78，高 702，工具栏 y729。实时模式小卡高 127.5、间距 16。英文卡宽约 267.33，中文卡宽 376.5。偏移和冻结卡片跨两列。服务日志切换到启动错误后，模拟启动结束会重建 Log 并重新读取启动错误文件。离开日志页后核对监听器全部关闭。

## 复核

从仓库根运行第一行可离线检查现有证据。第二行需 macOS 图形会话与相邻原版检出中的本地依赖。退出后回收临时源码、构建文件和窗口缓存。

```sh
python3 -B docs/v1/evidence/macos/original/ntp-plugin/verify.py
python3 -B tests/parity/ntp-plugin-window/probe.py
```
