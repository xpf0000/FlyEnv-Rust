# RoadRunner 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## RR1

[独立前审](../../../../reviews/language-runtime/roadrunner-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/RoadRunner/Index.vue)

PARITY module.roadrunner RR1 RR1-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d RoadRunner Project 首开后切到服务和版本，图标的前景在两端同为 18×12。

PARITY module.roadrunner RR1 RR1-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 桌面没有直接启动默认 8080 实例的服务按钮。独立实例只沿专用 MCP 调用链操作。

## RR2

[独立前审](../../../../reviews/language-runtime/roadrunner-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/RoadRunner/index.ts)

PARITY module.roadrunner RR2 RR2-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d fallback_uses_binary_directory_caches_success_and_retries_failure 验证工作目录、--version 回退 version、缓存命中与重试。正式运行 2025.1.15。

PARITY module.roadrunner RR2 RR2-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d original_banners_and_bare_versions 区分版本前缀和裸版本。损坏路径不能作为新实例的启动凭据。

## RR3

[独立前审](../../../../reviews/language-runtime/roadrunner-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/RoadRunner/index.ts)

PARITY module.roadrunner RR3 RR3-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 官方 2025.1.15 包经 Static 安装，实窗移除先取消再确认，原测试程序仍能响应。

PARITY module.roadrunner RR3 RR3-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d one_env_must_match_the_macos_asset_and_release 拒绝错版本和错平台。取消移除时原安装仍在，确认只移除受管目录。

## RR4

[独立前审](../../../../reviews/language-runtime/roadrunner-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/RoadRunner/ProjectEdit.vue)

PARITY module.roadrunner RR4 RR4-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 专属项目从 Worker 默认进入，切 Fileserver 后登记的命令为 rr serve -c .rr.yaml -w .。正式进程回读 private-fileserver。

PARITY module.roadrunner RR4 RR4-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 配置入口与预设联动，编辑取消不产生替代配置。服务页没有继承项目预设表单或额外 FPM 入口。

## RR5

[独立前审](../../../../reviews/language-runtime/roadrunner-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/RoadRunner/project.ts)

PARITY module.roadrunner RR5 RR5-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 缺配置时显式加号生成文件，启动后修改端口可读回 127.0.0.1 的新地址。相同版本快编会重建缺失的 .flyenv。

PARITY module.roadrunner RR5 RR5-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 外部修改后保存冲突，两次回读保持外部内容。重载后可恢复，launchRevision 不写入项目列表。旧自定义命令和无关配置保留。

## RR6

[独立前审](../../../../reviews/language-runtime/roadrunner-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/RoadRunner/index.ts)

PARITY module.roadrunner RR6 RR6-F a8715b64e8bbe9b2e6c9ee9defabbe160453200d 隔离 MCP 由客户端申请并获准启动、重启和停止，实际 127.0.0.1 的 8080 响应默认页。显式停止发送 INT，超时保留进程，用户重试后释放。

PARITY module.roadrunner RR6 RR6-R a8715b64e8bbe9b2e6c9ee9defabbe160453200d 拒绝操作不改变现有实例。默认站点不能下载 projects.json。外部 PID 不受管，主动退出 143 与信号退出区分，stderr 在 UTF-8 边界截取。

## roadrunner.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/RoadRunner/Index.vue)

PARITY module.roadrunner roadrunner.project-file-bindings roadrunner.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d RoadRunner 的两个项目分别绑定目录。配置先显示 .rr.yaml，再在 First 和 Second 间切换，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.roadrunner roadrunner.project-file-bindings roadrunner.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d RoadRunner 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。 .rr.yaml 的初值仍为 # RR primary 0。
