# Numa 原版 macOS 视觉对照

按[前审](../../../../reviews/numa-pre.md)与[模块清单](../../../../modules/numa.md)复核相邻 FlyEnv 的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，取证开始时本仓库为 38737a2。ui-reference 中未找到以 Numa 命名的截图。离屏 Electron 通过 tests/parity/original-renderer/composer-probe.py 加载原版 src/render/components/Numa 的 Index、aside、Config 和 Logs，以及原版共享服务表、版本管理、Monaco、语言和主题。侧栏只挂载 Numa。

| 状态 | 英文浅色 1200×800 | 中文深色 900×800 |
| --- | --- | --- |
| 无安装时首次进入 | [图](shots/original-en-1200-light-numa-no-installation-default.png) | [图](shots/original-zh-900-dark-numa-no-installation-default.png) |
| 无安装时服务空表 | [图](shots/original-en-1200-light-numa-no-installation-service.png) | [图](shots/original-zh-900-dark-numa-no-installation-service.png) |
| 无安装时日志 | [图](shots/original-en-1200-light-numa-no-installation-log.png) | [图](shots/original-zh-900-dark-numa-no-installation-log.png) |
| 已安装两个版本，均已停止 | [图](shots/original-en-1200-light-numa-service-stopped.png) | [图](shots/original-zh-900-dark-numa-service-stopped.png) |
| 首行启动后出现 Web 入口 | [图](shots/original-en-1200-light-numa-service-running.png) | [图](shots/original-zh-900-dark-numa-service-running.png) |
| Static 版本列表 | [图](shots/original-en-1200-light-numa-version-static.png) | [图](shots/original-zh-900-dark-numa-version-static.png) |
| Homebrew 版本列表 | [图](shots/original-en-1200-light-numa-version-brew.png) | [图](shots/original-zh-900-dark-numa-version-brew.png) |
| 配置文件 | [图](shots/original-en-1200-light-numa-config.png) | [图](shots/original-zh-900-dark-numa-config.png) |
| 首行版本启动日志 | [图](shots/original-en-1200-light-numa-log.png) | [图](shots/original-zh-900-dark-numa-log.png) |

探针断言无安装时默认进入版本管理，切回服务可见七列表头和本地化空态。模拟启动 0.25.4 后，首行显示暂停和重启按钮，绿色 Web 入口先记录 http://127.0.0.1:5380 ，内存配置更改后记录 http://127.0.0.1:15380 。配置页验证 initConfig 调用与对应语言的原版 static/tmpl/numa.toml 或 numa.zh.toml，日志页验证读取 numa-0.25.4-start-error.log。

版本行、安装状态、服务回执、文件和日志使用隔离测试数据，外部链接仅记录，未联网、启停实际服务或操作包管理器。此处只覆盖原版渲染和界面事件。截图为双倍像素，控件坐标、尺寸和样式见 [layout.jsonl](shots/layout.jsonl)，两组断言结果见 [renderer.log](shots/renderer.log)。

在 macOS 仓库根目录复拍，需相邻 ../FlyEnv 已安装匹配的 Electron 依赖。源码和依赖副本、用户目录和缓存随临时目录回收。

```sh
D=docs/v1/evidence/macos/original/numa
LC_ALL=en_US.UTF-8 python3 -B "$D/numa-probe.py" --screenshots-dir "$D/shots"
(cd "$D/shots" && shasum -a 256 -c sha256.txt)
```
