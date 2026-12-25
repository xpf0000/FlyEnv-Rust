# Node 项目登记独立后审

Reviewer visual，行为 `node.project-registration`。**macOS arm64 已通过未运行项目的新增、绑定、编辑、筛选、移除和失败恢复。** 实测使用正常 App.tsx、私有 FlyEnv 数据根、四个临时项目目录和实际的 /opt/local/bin/node 22.14.0。[工作包](../modules/node-projects.md) · [原版行为前审](node-projects-pre.md)

| 场景 | 独立运行结果 |
| --- | --- |
| 新增、绑定与版本归属 | 从空列表新增服务。缺少目录、缺少命令、主附端口重复均留在表单；修正后磁盘主端口为 3001、附加为 3100 和 3200。编辑时选择实扫 Node 后，项目文件含所选 bin、路径和实际版本，模块全局偏好保持未选。点击 +2 出现两个附加回环地址，再点击收起。 |
| 筛选、额度与删除 | 增加两个非服务项目，新项排在最前。第四条触发额度提示。按 second 搜索只保留第二项；取消编辑不写盘。重开同一根后，取消移除保留第二项；确认才删除，筛选结果立即变空，清空搜索后其余两项仍在。 |
| 冲突与故障恢复 | 第二个 AppKit 进程内，编辑打开期间独立更新磁盘；旧 revision 保存被拒，原草稿和外部修改均保留。确认重载后只改备注，再保存成功。第三个进程首次读取已损坏的 JSON 时禁用添加、保留刷新，原字节仍为 `{`；修复文件后在原页刷新即恢复同一 ID。每个项目的已有 .flyenv、配置、日志和 package.json 均逐字节检查。 |
| 文件与跨进程边界 | 独立重跑 `cargo test -p flyenv-application --test node_projects`，4/4 通过。两个 AppContext 对同一根的真实读取和写入竞争返回 inUse；释放前任后，后者读到新结果，旧 revision 仍被拒。固定文件被替换为链接时保存失败，外部文件保留原字节。修改备注保留项目顶层未知字段。 |

## 相同实际项目的两版面板

两次截屏后分别读取 AppKit 正在使用的 projects.json。固定原版 c39c72d 的 Nodejs/projects/index.vue 和 LanguageProjects/index.vue 直接接收这两份项目记录，两边均为英文浅色、2× 屏幕像素。原版使用真实 Vue、Element Plus、端口校验函数、表格和搜索。存储、平台入口、未打开的模态窗口使用隔离适配；原版增删改的函数执行结果另见前审。

| 状态 | 原版 | AppKit | 可见差异 |
| --- | --- | --- | --- |
| 1519×934，三项，备注依次为 third、second、first | [原版面板](../evidence/macos/original/node-projects/original-node-projects-wide.png) | [正常窗口](../evidence/macos/node-projects-wide.png) | 原版面板 (294,80) 1203×834 点，七列，行高约 49.2 点。满三项显示锁，+2 与主链接同一行。AppKit 以四列展示，备注位于路径下，主附链接纵向排列，编辑、移除直接可见。添加按钮保留额度提示。 |
| 860×640，移除第二项，服务备注 accepted edit | [原版面板](../evidence/macos/original/node-projects/original-node-projects-narrow.png) | [正常窗口](../evidence/macos/node-projects-narrow.png) | 原版面板 (59,80) 779×540 点，保留七列表格，路径、备注截断，右侧操作需要横向滚动。AppKit 将同一项目改为纵向布局，完整路径、备注、版本、地址和操作均可见。 |

原版两次均逐行断言真实路径、备注、主端口与 +2；输入 third entry 后只有一行。复跑命令为 `python3 tests/parity/verify-original-renderer.py --views node-projects --node-fixtures docs/v1/evidence/macos/original/node-projects --screenshots-dir /tmp/flyenv-original-node-projects`。[原版 DOM 读数](../evidence/macos/original/node-projects/node-projects-renderer.log) · [宽窗数据](../evidence/macos/original/node-projects/wide.json) · [窄窗数据](../evidence/macos/original/node-projects/narrow.json)

两次主树 AppKit 验证受并行开发热重载中断。独立复验在冻结的 bce253a 登记 UI 和 12ab24f 后端上，使用同一热构建目录。三个真实 AppKit 进程在一次完整 `tests/ui/verify-node-projects.py` 工作流中全部通过；取证副本仅在两次截屏后导出当时磁盘 JSON。未点击外部浏览器或系统目录选择器。系统许可、导入原版 localForage、项目 .flyenv 写入、快速编辑、运行时 stop/restart、包脚本、Windows 和 Linux 另验。原版定义的 configPath/logPath 子项含 name、path；额外的未知子项属性不在此轮无损保留结论内。
PARITY module.node node.project-registration visual APPROVED 7e43b4fc01f8b4766a115382e92ce567d5490abaa34ce860af83542022303b74
