# Bun 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## BD1

[独立前审](../../../../reviews/language-runtime/bun-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Bun/Index.vue)

PARITY module.bun BD1 BD1-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 侧栏 Bun 打开 Bun Projects，切到 Service 再到 Version，三种宽度均能返回项目。

PARITY module.bun BD1 BD1-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 行内三点菜单由项目 ID 定位。服务表无项目启停列，软件包来源仅有 Static。

## BD2

[独立前审](../../../../reviews/language-runtime/bun-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Bun/index.ts)

PARITY module.bun BD2 BD2-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d verify-bun-deno 的两个实际进程分别报告 1.3.14、1.2.23。安装表以实际路径生成不同的行。

PARITY module.bun BD2 BD2-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 移走用于测试的 bun 后旧环境按钮不能写 PATH，恢复并刷新才可设定。无效行无选择按钮，缓存命中仍受文件指纹约束。

## BD3

[独立前审](../../../../reviews/language-runtime/bun-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Bun/index.ts)

PARITY module.bun BD3 BD3-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d Bun 的 zip 从私有缓存发布，再由正式版本页移除。only_bun_prepares_completions 在 bin 目录验证命令、环境及非致命退出。

PARITY module.bun BD3 BD3-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d only_the_receipted_relative_link_can_leave_with_bun 拒绝替换过的 bunx。补全程序的 HOME 隔离，不允许安装脚本跨到用户的真实配置。

## BD4

[独立前审](../../../../reviews/language-runtime/bun-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectItem.ts)

PARITY module.bun BD4 BD4-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 两个项目同时监听，各自回复 Bun 版本。重开后切换版本保留手改的 .flyenv 头，再启动回读 1.3.14。

PARITY module.bun BD4 BD4-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 停掉一个项目仍能从另一个端口得到原响应。快编备注不重启，完整编辑与授权另按共享保存链验收。

## BD5

[独立前审](../../../../reviews/language-runtime/bun-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Code/index.ts)

PARITY module.bun BD5 BD5-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d AppContext 冷启动可在项目页访问前按两行不同的 bin 启动。MCP 目录中 Bun 可查，安装进入审批。

PARITY module.bun BD5 BD5-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 拒绝安装无发布，普通项目能力不自动注册 MCP 独立服务。CodePlay 的 JS 与 TS 回退分支已随工具入口移除。

## language.runtime-note-removal

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/VersionDeleteController.ts)

PARITY module.bun language.runtime-note-removal language.runtime-note-removal.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d runtime-archive 的正常行与坏行各做一次卸载，先读本地回执、显示各自冻结备注、确认后删除，最后各清一次目标身份并刷新。

PARITY module.bun language.runtime-note-removal language.runtime-note-removal.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 受管树被替换时只查询目录凭据，未发起卸载或清备注。提交后来源离线不需要再次卸载，坏行的记录不替代原版本。

## bun.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-1-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Bun/Index.vue)

PARITY module.bun bun.project-file-bindings bun.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Bun 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.bun bun.project-file-bindings bun.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Bun 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。
