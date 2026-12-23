# NodeJS 版本管理后审

对照 [NV1–6](../modules/node-versions.md)、[原版模板实跑](../evidence/macos/original/node-versions/measurements.md)及[正式窗口、官方归档、工具实测](../evidence/macos/node-versions.md)。

- node_versions_original 对照实际变更和回归，nv_unpack 另复核工具流程。NV1–2 关注切换、管理器刷新、目录来源与探测失效。修复显式管理器路径变化后安装修订号未推进以及旧目录异常拖累其他列表。启动扫描保持目录探测。
- NV3–4 补未完成 staging 标记回收、同名非受管文件、发布前目录身份校验、卸载确认过期、绑定安全和在用保护。已验证显式及默认 PATH 项目、创建项目和脚本的启动与卸载互斥。命令别名复用目标检查，本次未单独做 Node 别名同刻写入实测。
- NV5–6 修正 NVM_DIR 与 Homebrew 实际脚本入口、管理器安装与版本任务互斥、重挂后目标变更及晚取消掩盖真实失败。终端替身和本机管理器分别验证，未执行实际管理器在线装卸。
- nv_visual 对照第一轮 32 图指出分段、表格、悬停、路径浮层和成功提示遮挡。第二轮 40 图确认修正，另指出进度轨道与背景同色、发布冲突仅有路径。最后另审 6 张进度、冲突、下载错误图，轨道、占用文案和失败恢复可辨认。英文 37%、中文 38%，原图均 37%。原版受控失败是 25.8.0，本版用 25.8.9999 得到真实 HTTP 404。右下详细提示与原版顶部短提示、中文 HTTP 英文详情、清除键和焦点框、工具提示箭头及终端光标仍有细节差异。目录冲突无原版对应图。

普通路径与实测范围通过。应用代理、旧版偏好导入、真实外部安装和上述差异继续跟踪。

## 9b6fae8d · 原版静态安装复核

独立核对 c39c72df Node/index.ts、9b6fae8d 的默认版本入口及[临时根实测](../evidence/macos/module.nginx/original-installations.md)。mall2 经 AppContext 读到 PhpWebStudy/app/nodejs/v22.21.0/bin/node。env/node 链至版本 bin 时拒绝删除，测试解除链接后卸载成功，FlyEnv 另一根同版仍在。新版内部切换不会改写旧链接。mnode 离线清单与偏好通过。未实测本轮 Node 窗口或在线下载，不变更 NV1–6 的验收状态。
