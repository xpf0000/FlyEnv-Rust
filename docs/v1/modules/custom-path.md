# 已安装表和组合版本页的扫描目录

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。适用 macOS。主审已读 render/components/ServiceManager/{customPath.vue,setup.ts,index.vue}、VersionManager/{all.vue,setupAll.ts}，对照现有 Directories、Installations、Nginx Store、Redis 选择器、VersionPreferences 和 NSH OpenDialog。e7f62fe6 扩至 Composer 等入口，42dce943 增加数据目录就绪时重试。043533fa 的脚本检索 customPath、customVersionDir 未找到专门窗口测试。原生窗口原已有[目录选择证据](../evidence/macos/service-table.md)，旧式草稿加手动保存时序需替换。

| 行为 | ADAPT 与验收 |
|---|---|
| CD1 | 入口目录图标 600 ms 顶部悬停说明 bin/sbin，版本源切换不隐藏。按模块载入已登记目录，不得使用尚未读取的空数组覆盖旧值。初读失败提供重试。原版 host-edit custom-path 对话框顶栏关闭，右上 +，只读路径、文件夹、细叉删除，无底部确认。实测宽度优先于模板声明。验空、已有、长路径、键鼠与中英文深浅色。 |
| CD2 | 仅单选目录。原版允许创建和显示隐藏，NSH 0.8.1 OpenDialog::folders 未显式提供这两个开关，需区分平台实际能力。取消或空结果不变。添加排末、替换保序、删仅登记。同路径替换不写。原版允许重复，检查已有后端的规范化和去重。目录本人、bin、sbin 及一级子目录按既有探测边界，目录别名按真实路径去重。 |
| CD3 | 每次有效修改即保存，保持弹窗，关闭变更过的列表才触发一次重扫。原版 deep watch + nextTick 发起 saveConfig，清 installedFetched，unmount 回传 true。Service 的 fetchInstalled(true) 与 all 的 fetchInstalled() 都不是 fresh。保留新版串行化和等待在途后的刷新，避免旧结果。选择或写入中锁定冲突操作、失败保留已保存结果及错误，重试不丢其他偏好。模块卸载后不再更新旧页面，已确认的写入保留。 |
| CD4 | 复测普通 Nginx、Redis 与通用 provider（Node、Composer），扫描目录改动前后的真实可执行文件、偏好重开、后端拒绝非授权路径、失败独立、旧扫描收尾、未变关闭不重扫。系统选择器与组件夹具分开记录。 |

交叉审查补充。原版 AppStore 已初始化，e7f62fe6 对缺失模块和 dirs 做缺省。ServiceManager/base 的短提示单独保留。重复登记按行区分，删除其一仍能发现另一行。X、Esc、遮罩关闭等价。新增后删回初值仍触发一次刷新。已有成功再失败，按最后一次成功值刷新。重扫失败不回滚已写入的登记。原版发起写入即失效，未处理持久化失败。新版显式等保存完成并保留重试能力。
