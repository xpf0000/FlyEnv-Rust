# 已安装版本表第一段后置审查

独立 reviewer `inventory` 对照 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 ServiceManager、[前审](service-table-pre.md)及[首段清单](../modules/service-table.md)，检查真实生产 diff、缓存/授权与两个已接入模块。结论为 **macOS 部分通过**。已验证发现/刷新、真假行、运行与选择分离、Nginx 备注与扫描目录持久化、响应式表和真实服务。Finder 窗口最终路径与系统目录选择器仍待可解锁桌面核验。

## 发现及修正

1. `InstalledController.refreshStatus()` 曾误读仅在 `scan` 中存在的局部 `report`，从 Redis 配置页能看到 `Operation failed · report is not defined`，真实工作流在保存后等待成功提示超时。实现者移除错误引用；真实 RESP、HTTP 与三个 PTY 的独立回归证据已提交。[初次回归及复验](../evidence/macos/redis-concurrent-services.log)
2. 旧 `InstalledList.items` 在整次扫描失败时保留最近一次成功结果，这是原有缓存合同。初版 ServiceManager 将未与 issue 同名的旧结果继续作为正常可选择/可启停行。用生产 `InstallationsController` 依次返回成功和 `items=[旧行], issues=[], error=失败`，修复前仍有一个可选行。修复后旧行单独显示，活动选择暂时为空，check/start/restart 不受理。已受监管的运行实例仍能按其真实身份停止。
3. 同样的测试用两个版本相同但 bin 不同的结果，显式选第二个，制造失败、再返回成功。第一版修正把选中重置到首个 bin；最终实现只在新成功列表仍包含原 bin 时恢复。独立实跑从旧结果的 `selected="/one"` 变为 `selected="/chosen-two"`，失败期间可执行行始终为零。运行代次和模块失效后清理另由 `Installed.test.tsx` 验证。
4. 原候选的行内备注在写入期间允许用户继续输入，第一次完成会关闭输入并丢失后续编辑。修订后提交期间锁住该次输入，窄窗详情按打开/关闭代次处理完成和失败。独立 AppKit 探针在真实 Note 组件上悬停保存 Promise，再确认输入状态并释放，保存结果为发起时的草稿。持久化工作流同时验证 Enter 成功、Escape 后另一行没有写入；失败时保留编辑与错误显示由生产代码复核。

## 资源与独立证据

- `InstallationScan` 将问题行单列。缺失文件、解析不出版本、系统探测失败及独立有效候选各有结果。旧 list/scan 接口及缓存保留上次成功快照，新 UI 只允许当前可信行执行。正常/诊断行定位仅接受模块标识及发现过的 bin。Rust 按本模块最新可用缓存取 installDir，再确认 bin、目录当前存在、canonical 路径及包含关系；任意路径、跨模块和失效目录无法直接转为宿主打开请求。该动作是浏览目录；服务动作另有模块自己的二进制校验。独立运行 `cargo test -p flyenv-application --test service_directories --test installed_lists`，2/2 通过。
- 独立运行 `tests/ui/verify-service-table.py`。临时目录放入两份同版 nginx、一份版本不可识别的可执行程序。两次 AppKit 应用启动均通过。选择第二个有效 bin，在第一个写备注，查看失败行且没有启动入口；窄窗通过详情读取完整 bin。重启后读取实际 `nginx-preferences.json` 确认 bin 与备注各自归属；移除扫描目录后重新扫描，显示中的受影响行消失，三个文件仍存在。备注键当前为 Nginx 范围内的 bin；原版四元键兼容、清理及 Redis 备注持久化未取得本轮证据。
- 独立执行 `nsh test tests/architecture/Installed.test.tsx --target macos`（1/1）和 `nsh test tests/ui/ServiceTable.test.tsx --target macos`（2/2）。后者使用无 service 的 provider 验证动态列、路径打开失败/重试、窄窗详情及模拟 chooser 的取消、选择、替换、移除。这些试验使用应用实际组件，但模拟 chooser 的成功不等于系统面板确认。
- 对比实际 AppKit 宽图 2400×1600、窄图 1720×1280。宽图显示可辨识的版本、路径、备注、环境、别名与运行列，问题行显示诊断；窄图保留版本、路径、服务与操作，详情可查隐藏字段完整值。图来自应用内渲染。[宽图](../evidence/macos/service-table-wide.png) · [窄图](../evidence/macos/service-table-narrow.png)
- macOS arm64，`CGSessionCopyCurrentDictionary` 再次报告屏幕锁定；只读查询专属测试名的 Finder 窗口超时（AppleEvent -1712）。Rust 路径结果、宿主 OpenDialog/打开目录接线已核对。尚无 Finder 最终显示哪个目录的 OS 证据，也没有从系统面板亲自新增/替换/取消扫描目录的结果。Windows、Linux、PATH/别名修改、删除与专属 EXT 保留既有分段状态。

完成选择恢复与备注修订后，再以全新临时数据根运行 `python3 scripts/verify-redis.py --screenshots-dir <temp>`，三个 AppKit 套件全部通过。真实 Redis 8.6.0 在 57915 返回 PONG，CONFIG GET timeout 等于 23；同时 Nginx 1.27.5 在 57946 响应 HTTP 200。停 Nginx 后 Redis 继续响应；两份日志、两个配置文件及最终两个端口关闭均通过独立断言。这里使用隔离验证注册中的真实模块 runtime。
