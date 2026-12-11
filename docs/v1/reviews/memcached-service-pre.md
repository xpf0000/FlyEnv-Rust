# Memcached 普通服务前审

固定原版 `c39c72d`。首段准入安装表、私有回环上的真实前台服务、原生偏好与启动诊断。显式的选项文档和诊断日志面板属于此次原生增强。

| 行为 | 原始来源和历史 | 可证伪的验收 |
| --- | --- | --- |
| MEM-INSTALL | `src/fork/module/Memcached/index.ts::allInstalledVersions` 合并自定义目录及常规包根、去重，对 Unix `memcached` 或 Windows `memcached.exe` 执行 `-V`。按实际版本排序，探测失败保留错误。在线 Windows 来源是 nono303；旧压缩结构兼容 libevent-2.1/x64、cygwin/x64。Homebrew 和 MacPorts 各有独立来源查找。 | 扫描使用共享发现批次、缓存和真实 banner；仅已扫且身份保持的规范二进制可启动。未选版本不自动写偏好。静态/包管理安装及 Windows 平台另验。 |
| MEM-RUN | `4ce79270` 移除 `-d` 后，`_startServer` 交 `serviceStartSpawn` 执行 `-P <模块目录>/memcached.pid -vv`。后者为同一子进程写 PID，Unix 以非 shell 前台方式运行。编译版 1.6.42 的 `-h` 称 -P 仅用于 -d，实测前台 -P 仍创建真实 PID 文件。 | 一份模块主管直接拥有所选进程，不采用进程名停止。真实 TCP version、stats.pid 与主管 child PID 一致才发布 running。占用端口冷启动或改端口重启保留外来监听，重启失败预检保留旧服务。退出回收，缓存按引擎语义消失。 |
| MEM-FILES | `c9264299` 中模块明确返回空 getConfigFiles/getLogFiles。原版只有 Service、Versions 两个主 tabs；`ServiceStart.ts` 实际捕获 stdout/stderr 到 `memcached-<version>-start-{out,error}.log`。`86ff55af` 和 `c1e56ebc` 限定失败诊断包含退出状态及本次 stderr，避免旧日志污染。 | 文档作为直接 argv 的受管表示，作用域为已验证 bin，不执行 shell；只允许回环 TCP、UDP 关闭、有限资源选项。原生读取/清空两个实际描述符的日志，保持原版详细级别。服务尚未启动时允许草拟选项，两个日志按缺失处理。 |
| MEM-UI | `src/render/components/Memcached/{Index.vue,Module.ts}` 缓存/队列组第 10 项，托盘、服务开关、Versions。安装/更新、来源、其他平台单列。 | 正常窗口通过共享服务表启动，当前版本与实际所有者分别显示。更换页面或关闭窗口遵循共享所有权。 |

实际在 macOS arm64 运行 `python3 tests/parity/verify-original-memcached.py /opt/homebrew/opt/memcached/bin/memcached`。Memcached 1.6.42 的 TCP VERSION 与 STATS PID、SET/GET/DELETE、详细日志、TERM 退出全部通过。测试显式添加 `-l 127.0.0.1 -p <可用端口> -U 0`，全部文件位于临时目录。为避免原版默认的跨接口监听，产品模板同样限定回环并关闭 UDP。缓存条目无需持久化，关闭后的选项和诊断文件需保留。
