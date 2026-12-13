# .NET

macOS arm64，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c 的 [项目菜单](../evidence/macos/original/runtime-pages/original-en-dotnet-menu.png)、[空 MacPorts 页](../evidence/macos/original/runtime-pages/original-en-dotnet-macports.png)和[完整原图](../evidence/macos/original/runtime-pages/README.md)。

| 编号 | 原始行为和验证 |
|---|---|
| DNT1 | DotNet/{Module.ts,aside.vue,Index.vue} 的 language 19、28 图标无内边距、托盘、多项目、侧栏。直接迁移 .NET Projects / .NET项目、服务、版本三页，无官网按钮。七列及 14 项菜单，#openin 额外提供 VSCode，与原公共入口同时显示。无模块级配置、日志。 |
| DNT2 | fork/module/DotNet/index.ts、version.ts，扫描 dotnet、用户目录、PATH、Cellar、应用目录等。首选 --version 中的数字段，失败 --info 取 bin 父目录、DOTNET_CLI_UI_LANGUAGE=en，非零退出仍解析。支持纯版本、Host 下 Version、CRLF、预览或 + 后缀。不从 SDK 列表猜版本。仍失败时按原版取数字和点开头的安装目录 basename。探测成功按规则与指纹缓存，失败重试，区分目录回退与可启动。 |
| DNT3 | 复用项目和版本表，工作目录、运行环境、分组启停、双版本重开、配置和日志，PATH、备注和别名，不擅加 DOTNET_ROOT 导出，保留已验证服务身份和退出释放约束。 |
| DNT4 | Static 30 秒 GET https://dotnetcli.blob.core.windows.net/dotnet/release-metadata/releases-index.json。每频道 latest-sdk，略空，channel-version 分段数值降序。原版 https://builds.dotnet.microsoft.com/dotnet/Sdk/{v}/dotnet-sdk-{v}-osx-arm64.tar.gz，缓存 dotnet-{v}.tar.gz，AppDir/dotnet/{v}/dotnet 不降层。binXattrFix 结合原生提取验证。复用受管根、官方下载摘要、原子发布和重开身份校验。下载错误、取消、损坏、版本失效与运行中卸载均需实测。 |
| DNT5 | Homebrew 仅 ^dotnet$。MacPorts 标签保留，原版 portinfo 直接返回空对象，不触发 port 查询。版本控制和包行各有任务所有者，失败保留其他来源列表，退出清理临时树和 PTY。 |

416f6c7b 引入，c9264299 明确无模块文件，daa49327 修复仅运行时探测，b437993d 自定义缓存。885e2c2b^:scripts/dotnet-runtime-version-detection-test.ts 实际读取四条断言，8.0.409、Host Version 8.0.28 两条入口、Usage 为空。043533fa^ 另有 bin-version-cache-test.ts 自定义规则。ModuleOnboarding/presets.ts 有 dotnet 预设。原版主索引还含早期不提供 osx-arm64 预编译包的频道及重复 SDK 记录，不能把列表展示视为包可用或安装成功。

主索引实取 14 个频道、13 个独立 SDK。1.0 和 1.1 同为 1.1.14，按原频道显示，共用实际安装身份，不能用单独版本键覆盖行。2.0 指向 2.1.202，摘要需按频道实际 releases.json 的 RID 和 SDK 版本定位，不能自行推断频道。10.0.405 的 osx-arm64.tar.gz 原版下载 URL 与官方记录一致，微软提供 SHA-512，需在该模块适配。目录回退不把探测失败写成成功缓存。
