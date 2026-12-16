# NTP Server 0.1.7 独立视觉复核

审查人 ntp_visual，2026-12-16。macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，本仓 ca6135eb 后工作树。复拍确认中文服务页缺列和配置读取错误提示均已修正。所列状态的视觉复核通过，保留下述渲染和数据差异。

## 对照范围

从原版 plugins/ntp-server/render 下 Index.vue、Config.vue、Logs.vue 及公共 Conf/commonItem.vue、ServiceManager/index.vue 核对本仓 src/plugins/NtpServer/Module.tsx、render 下 Clock、Config、Logs 和共享 ServiceManager。参见[迁移清单](../modules/ntp-plugin.md)与[前审](ntp-plugin-pre.md)。ui-reference 未见 NTP 专图，采用[原版 Vue 实窗](../evidence/macos/original/ntp-plugin/shots/)及同目录上级的布局记录。执行 `python3 -B docs/v1/evidence/macos/original/ntp-plugin/verify.py`，两组各 18 张通过校验。

逐项对照英文浅色 1200×800 展开侧栏、中文深色 900×800 收起侧栏。初版 NSH 由主执行者采集，ntp-shots 28 张，ntp-online 12 张。36 对有原版同状态参照，另有双语 service-empty 与 log-empty 四张仅核对 NSH。原版隔离挂载使用服务与 IPC 夹具，NSH 完整窗口另有终端及状态信息。比较以 NTP 内容区为准。

复拍入口如下，分别使用脚本创建的隔离数据目录。本次独立复核只读取采集结果，无需再次启动应用。

```sh
out="$(mktemp -d)"
python3 tests/ui/verify-ntp-plugin.py --screenshots-dir "$out/ntp-shots"
python3 tests/ui/verify-ntp-service.py --pinned --screenshots-dir "$out/ntp-online"
```

## 逐状态观察

- **NTP02–03 服务。** 停止时有启动和操作，运行时有绿色使用说明、停止及重启。英文保留七列表头。中文首轮停止、运行和空表均只剩版本、路径、服务、操作，备注、环境变量和别名被隐藏。共享表格在内容宽度不足 830 时会收起列，原版同宽度仍保留七列。NtpServer/Module.tsx 对本插件启用 keepColumns 后，中文停止、运行复拍均恢复七列，路径省略和右侧操作位置与原版吻合。中英文空表复拍均有七列表头、空态说明和查看版本按钮。
- **NTP16 使用说明。** usage-ipv4、usage-ipv6、usage-unavailable 的标题、关闭入口、UDP 123 与局域网提示清晰。弹窗宽 560，顶边 y=120，英文和中文左边分别为 320、170。两类通配地址对应 127.0.0.1 和 ::1，失败态隐藏地址端口并提示检查配置。原版端口 12300，NSH 使用隔离端口，中文换行略异。截图仅覆盖读取配置后的显示。
- **NTP04 版本管理。** version-static 四列表头、发布页和刷新入口一致，只提供 Static。原版夹具有两行模拟名称，NSH 实包仅一行 NTP Server 0.0.3，名称符合原版 fork/index.ts。未据此判定多行状态和下载进度。
- **NTP11–13 常用配置。** config-real 首张卡片英文从 (319,103) 起排三列，中文从 (84,103) 起排两列，间隔 16。config-modes 依次为真实、偏移、冻结。config-upstream-off 隐藏上游服务器，非真实模式隐藏两项上游设置。config-offset 和 config-frozen 跨两列，顶部约 y=390。偏移 −7200、步进、三个快捷量、重置及冻结本地时间 2030-02-01 12:00:00 与时区均可读。长服务器值限制在单行输入框内。
- **NTP08、11 配置源码和错误。** config-source、config-offset-source 底栏的文件与常用项切换、打开、保存、改动标记及导入导出与原版对应，未增加载默认。config-invalid-json 在顶部提示，config-invalid-port 在网格下方提示端口 0 无效。config-unavailable 首轮仅显示路径，缺读取失败原因。复拍后已显示本地化失败说明、文件和权限检查建议及路径。英文换为两行，重载按钮随之下移，无重叠。字段名初审缺少的 select-text 已在 Config.tsx 补回，未实测拖选。
- **NTP17 日志。** log-service 和 log-start-error 选中项、内容和时间戳对应，底部定位、刷新、清空均可见。NSH 空态未见遮挡。
- **渲染差异。** 主面板英文 (294,78) 884×702，中文 (59,78) 819×702，顶部四项顺序一致。config-real 页底色 (850,10) 浅色从 #f4f8fd 到 #f2f7fd，深色从 #1d2033 到 #1b1d2d，深色卡片 (440,650) 从 #282b3d 到 #242635。NSH 阴影较浅，选择菜单没有小三角。配置与日志编辑器行号栏较窄，正文起点约左移 30，折叠箭头、语法色和当前行高亮与 Monaco 有差异。已观察窗口内未见正文覆盖工具栏。

本审查仅核对上述尺寸、语言、主题组合及静态画面。输入法、键盘导航、日期选择器操作、悬停时序、实际监听、重启及安装效果须查交互和系统证据。
