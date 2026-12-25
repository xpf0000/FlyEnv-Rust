# Node 项目登记独立前审

Reviewer visual。行为编号 `node.project-registration`。**准入未运行项目的登记、编辑、检索、删除和实盘重开子段。** 已对照[首段范围](../modules/node-projects.md)以及 c39c72d 的 Nodejs/Index、Nodejs/projects/index、LanguageProjects/{index,ProjectEdit,Project,ProjectItem,ports,setup,ASide} 和独立 LanguageProject runner。项目是原版第一个页签，安装运行时为另一个入口。原版登记还可能写入项目文件、初始化 shell 和停止/重启进程；私有元数据阶段须在界面或能力清单上区分这些效果。

| 入口 | 固定原版与后审条件 |
| --- | --- |
| 新增 | 默认 UUID、isService=true、commandType=command、port 3000；路径必填，服务还要求对应命令/运行文件及有效端口。未选 Node 可保留空绑定。选择 bin 时只列有版本且 enable 不为 false 的实际安装；同时更新 binBin、binPath、binVersion。新项目 unshift 排在最前。未激活且现有项目数大于 2 时禁止再新增；第三条可添加，第四条受限。许可证状态由真实 owner 提供，或保留未激活限制并登记该依赖。 |
| 编辑、删除 | 编辑是单独草稿，取消不写。原版先停止目标；返回成功才应用变更，原有运行状态要恢复，编辑运行实例可能再启动。删除是有确认的移出列表，仅在 stop 成功后才移除行及 allDirs 中记录。不能删除项目目录、package.json、.flyenv、配置、日志、PID 文件或脚本。新版须在打开对话框时确定身份；按 ID/revision 处理选中行改变、带过滤列表、同名/同路径、过时确认与并发操作。 |
| 检索与端口 | 原版查询先 trim，再对 path、comment、binVersion 做字符串包含匹配；保留原排序。主端口及所有附加端口必须为 1–65535 整数，允许规范化十进制字符串；附加项不能重复或等于主端口，保留顺序。旧数据中错误的数字/类型不生成链接。原版停止的项目也能进入配置表单。 |
| 落盘与失败 | 原版用 localForage 的 flyenv-node-projects 和共享 flyenv-projects-dirs。新增先等 setDirEnv 成功后才入表；目录确认、平台 .flyenv 中按项目 ID 标记的环境行以及 shell 初始化属真实副作用。新版可先以 Rust 私有根原子保存纯登记，但需单独保留此差异。磁盘失败、两窗口冲突、删后迟到保存、开启/刷新失败均不能默默成功；既有未知属性、既有目录与其他项保留原值。未实现的运行、排序、包脚本、依赖、外部文件读写、端口打开、全局 npm/.npmrc 和项目脚手架各自验收。 |

历史包括 bae40f9f 的附加端口及旧数据兼容、d8a5e65e/30c799ab 的启动组与真实状态收尾、96a8f0bf 的权限边界。用隔离加载器实际调用固定 Project.ts 的 addProject、action(edit)、delProject，只提供内存存储、可控确认/stop/setDirEnv 与模拟表单。独立实测环境前置失败不加行；三次添加顺序 c,b,a，第四次被拒；编辑停止失败保留旧备注，成功后才存；取消删除和停止失败都保留三行，确认并成功后为 c,a，存储键与结果一致。另运行原版 scripts/language-project-ports-test.ts，通过表单、旧数据、链接、快速编辑、PID 等断言。更宽的 renderer-operation-boundaries-test 在本 pin 已因与 Node 无关的侧栏 el-switch 断言失败，不作此工作包的通过证据。

后审须有正常 App.tsx 的新根→新增→保存→退出重开→按搜索编辑→取消与确认删除，逐项核对磁盘、角色/权限边界，以及临时用户目录包括 .flyenv、package.json 和自定义配置/日志的原字节。跨平台、外部旧 localForage 导入与运行项目的 stop-and-restart 另验。

PARITY {"target":"module.node","behavior":"node.project-registration","platform":"macos","reviewer":"visual","categories":["DATA","FILESYSTEM","FAILURE","WORKFLOW"],"legacy":"c39c72dfa6bbfcd61c65fae29231b99460e8bc7c","source":"src/render/components/LanguageProjects/Project.ts","expected":"项目登记、编辑、筛选、移除和失败恢复保留私有项目数据与并发冲突边界。","scope":"项目登记、编辑、筛选、移除和失败恢复保留私有项目数据与并发冲突边界。","forward":"node.project-registration.forward","reverse":"node.project-registration.reverse","start":"3cca37462e839e5d330dd2ed3ff314ec2deebfe0","dirty":{}}
