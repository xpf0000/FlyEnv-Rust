# Neo4j 原版 macOS 实拍

固定 FlyEnv 4.21.2 提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。在隔离 Electron 拍摄英文浅色 1200×800 与中文深色 900×800，2×。两种语言均按实际尺寸核对，共 32 张画面、32 条布局记录和 6 条请求轨迹。

## 复拍

探针使用相邻原版 checkout 已安装的 Electron 与 Vite。独立交付的脚本和仓库中的公共隔离宿主配合使用。

```sh
python3 -B tests/parity/original-renderer/neo4j-probe.py \
  --original-checkout ../FlyEnv \
  --screenshots-dir /tmp/flyenv-neo4j-original
```

| 原版状态 | 英文浅色 | 中文深色 |
| --- | --- | --- |
| 服务停止、启动、运行 | [停止](original-en-neo4j-service-stopped.png) · [启动](original-en-neo4j-service-starting.png) · [运行](original-en-neo4j-service-running.png) | [停止](original-zh-neo4j-service-stopped.png) · [启动](original-zh-neo4j-service-starting.png) · [运行](original-zh-neo4j-service-running.png) |
| JDK 下拉与不兼容 | [下拉](original-en-neo4j-java-dropdown.png) · [缺兼容或不支持](original-en-neo4j-java-missing-and-unsupported.png) | [下拉](original-zh-neo4j-java-dropdown.png) · [缺兼容或不支持](original-zh-neo4j-java-missing-and-unsupported.png) |
| 等待外开浏览器 | [等待](original-en-neo4j-browser-opening.png) | [等待](original-zh-neo4j-browser-opening.png) |
| Static 和单配置 | [Static](original-en-neo4j-version-static.png) · [配置](original-en-neo4j-config.png) | [Static](original-zh-neo4j-version-static.png) · [配置](original-zh-neo4j-config.png) |
| 四路日志 | [neo4j.log](original-en-neo4j-log-neo4j.png) · [start-out](original-en-neo4j-log-start-out.png) · [start-error](original-en-neo4j-log-start-error.png) · [debug.log](original-en-neo4j-log-debug.png) | [neo4j.log](original-zh-neo4j-log-neo4j.png) · [start-out](original-zh-neo4j-log-start-out.png) · [start-error](original-zh-neo4j-log-start-error.png) · [debug.log](original-zh-neo4j-log-debug.png) |
| 无安装四页 | [默认版本](original-en-neo4j-no-installation-default.png) · [服务](original-en-neo4j-no-installation-service.png) · [配置](original-en-neo4j-no-installation-config.png) · [日志](original-en-neo4j-no-installation-log.png) | [默认版本](original-zh-neo4j-no-installation-default.png) · [服务](original-zh-neo4j-no-installation-service.png) · [配置](original-zh-neo4j-no-installation-config.png) · [日志](original-zh-neo4j-no-installation-log.png) |

## 布局与操作

- 服务表源码和 DOM 都有八列，顺序为 Version／Path／Remark／Java／Env／Alias／Service／Action。Java 列宽 160。下拉有 `w-[140px]`，在实际单元格中为 134×24。中文窗口初始可见范围里，固定末端列覆盖 Alias，但列仍在 DOM。服务卡头始终高 59。Web 入口运行时按钮 26×26，等待时 20×20。
- 自动绑定先选扫描列表中的推荐 Java 21.0.6，下拉的实际显示顺序为 25.0.1、21.0.8、21.0.6。选择 25 后，真实 store 持久化 JDK 路径，真实 aside 扩展给启动记录传该 JDK 与 SHA256 实例路径。启动和运行中下拉被禁用。仅有 Java 25 时，5.26 行的警告链接指向 `/java`，5.22 行始终显示不支持。
- 模拟敏感 `portinfo` 的进度，移到版本页再返回，等待状态仍在。终态只产生一次 `http://127.0.0.1:17474` 记录。Static 刷新只请求静态目录，官网链接与 Vue 一致。未运行时没有浏览器按钮。
- 配置直接挂单编辑器。英文编辑区 (303,87) 866×615，中文 (68,87) 801×615。两组都查 `.default`，模拟原版 fork 没有生成该文件时，恢复默认按钮禁用。日志有 61.5 点的卡头，英文编辑区 (303,148.5) 866×553，中文 (68,148.5) 801×553。两种配置页和日志页底栏均 y710、高 69。日志稳定标签顺序为 start-out、start-error、neo4j.log、debug.log，初始仍选中 fallback 的 neo4j.log。零字节 start-error 显示空内容，缺失 debug.log 显示无日志并禁用底栏。

探针启动真实 Neo4j 的 Vue 页面、配置与日志组件、Java 绑定 store、浏览器 controller 和侧栏 setup，保留原版主题与 Monaco，并以 Main.vue 同一 locale 加载器给 Element Plus 配置语言。中文空服务表实际显示“暂无数据”。侧栏用原版展开／折叠布局占位。服务状态、文件、浏览器地址、持久化和 IPC 在内存中隔离回放。没有启动 Neo4j、下载上游归档或使用真实账户登录。详见 [布局](layout.jsonl)、[请求](requests.jsonl) 与 [渲染记录](neo4j-renderer.log)。
