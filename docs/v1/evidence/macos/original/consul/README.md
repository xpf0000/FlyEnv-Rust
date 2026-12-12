# Consul 原版 macOS 视觉基线

独立采集 `consul.server-lifecycle` 的 [C1、C2、C4、C5、C8](../../../../reviews/consul-pre.md)。固定 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，探针基线 `2fe5b9022f8531777ced69969ab3d6594a291a57`。macOS arm64，英文浅色，窗口 1200 × 800，PNG 2400 × 1600，坐标为逻辑点。左侧预留 280 点，不评估侧栏。原版离屏 Electron 只加载本地归档的 Vue 页面和样式，ServiceManager 的安装状态来自只读夹具，Config、Logs 通过白名单读取独立文件。版本页只核对标签与顺序。

| 原版同窗状态 | 行为和画面 |
| --- | --- |
| [停止](original-consul-stopped.png) | Service、Version、Configuration、Log 四个标签。Consul 标题、目录添加与右侧刷新保持可用，左侧无 Web 和数据目录。服务行显示启动三角及更多操作。当前版本和路径蓝色，路径单行截断。 |
| [运行](original-consul-running.png) | 左侧增加绿色 Web 图标、Data Directory、可点击的主版本目录及铅笔按钮。运行行出现绿色暂停与重启。卡片 (294,88) 884×692，首行 (295,201.2) 882×53。点击目录与 Web 图标后断言实际传给 shell 的完整目录和回环 URL，未打开 Finder 或浏览器。 |
| [配置](original-consul-config.png) | 点击第三个标签，显示 JSON 源码，行号、缩略图及语法着色。可见 Monaco 的完整值等于 `consul-2.json`。底部定位、保存、加载默认一组，导入、另存一组，计五个图标。 |
| [日志](original-consul-log.png) | 点击第四个标签，读取固定的共享 `consul.log`，可见 Monaco 的完整值与文件相同。底部定位、刷新和清空三个图标。两个编辑器均在 (303,97)，866×605，工具栏 (295,710) 882×69。 |

[四态测量](consul-renderer.log)和[长路径测量](consul-long-path-renderer.log)记录元素类别、x、y、宽、高及是否横向溢出。历史 `34b874db` 把 Web 和目录放入由运行状态控制的同一个 tool-left。对照 `885e2c2b^` 中的 `scripts/service-web-panel-test.ts` 源码后，探针直接点击原版按钮验证请求。原版历史脚本本轮仅读取。

[长路径](original-consul-long-path.png)另用 2.0.3 视觉夹具，`baseDir` 为 `/service-proof/private/workspaces/long-path-` 加六次 `workspace/` 及 `data`，JSON 指定 `ports.http` 为字符串 `65192`。点击请求 `http://127.0.0.1:65192/ui/` 和完整的 `consul/consul-2-data` 路径。尽管原版目录文字带有 truncate 样式，实测其宽 981.375 点，超出 884 点卡片，铅笔和刷新被裁切。原生端应保留单行截断和完整路径提示，并保持两个操作可达。

## 输入与边界

第一次采集使用 2.0.3 静态安装行，`/service-proof/app/consul/2.0.3`，`baseDir` 默认为 `/service-proof`，JSON 按原版 macOS `Consul.initConfig` 的四个字段生成，未指定端口，Web 请求回退 8500。日志仅为明确标有 visual fixture 的两行长短样文。两次探针退出 0，未启动 Consul 或执行软件变更。状态输入、只读目录和 Web 请求记录仅供界面对照，不能证明服务、文件写入、版本扫描、目录选择或浏览器已在系统上执行。

使用新版窗口脚本导出的私有快照重跑。快照目录包含 `consul-profiles.json`（首项为所选版本，rows 提供 version、path、bin、enable，baseDir 提供配置根）、对应主版本的 JSON 和 default、共享日志。探针只复制这四个文件。

```sh
python3 tests/parity/verify-original-renderer.py --views consul \
  --original-checkout ../FlyEnv --consul-fixtures "$shots/fixtures" \
  --screenshots-dir "$(mktemp -d)"
```
