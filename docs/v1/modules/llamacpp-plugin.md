# llama.cpp 0.2.11 · macOS

基准为 FlyEnv c39c72d 的 plugins/llamacpp。以[独立前审 LCP01–32](../reviews/llamacpp-plugin-pre.md)逐项验收。历史 95d534ba、76857069 的路径与登记，edb77cf9 的后端和层数，be084cfc 的目录，旧版 043533fa 的 fork 亲和、运行探测和插件契约，与当前 16 个测试文件均纳入。旧行为与 V2 冲突时采用当前入口，逐项保留回归输入。

| 范围 | 迁移与验证 |
| --- | --- |
| LCP01–03 | 仅官方验包后接入 ai 第 70 位服务，侧栏和服务内操作共用同一份选择、忙碌与错误，无托盘。按 render/Index.vue 的单选、五页、已选模型弹层、端点复制和运行标签直转。设置页保留挂载，离开时保护草稿。 |
| LCP04–07 | fork/release.ts、runtime.ts、LlamaCpp/index.ts。仅原版静态 macOS arm64 Metal。稳定版沿用从首个有有效构建的分页取结果。当前 GitHub 门槛为前十页，超出时查官方最新稳定版。预发布取首屏。支持上游稳定版附带的校验指针，实际发布目录按底层 build tag 管理。验证官方 HTTPS、标签、文件、长度、摘要、暂存探测、manifest 和原子目录替换。同目标共享进度并拒绝重复安装，不同目标可并行安装，卸载经 ModuleMutationGate。变更当前运行时需停成功，启动与变更互斥。测试损坏包、备份恢复、旧版 manifest 和真实版本探测。 |
| LCP08–15 | render/models、controller 及 fork/models、localModel*。保留 Hugging Face 搜索、仓库树分页、许可、角色、进度和取消。下载、取消与登记由同一模块持有，终态发布后回收。部分成功只重试登记。核对目录根身份、分片、子链接、下载散列、sidecar 和扫描上限。遗失文件保留配置，重新出现恢复。V2 下载不自动替换已选模型。 |
| LCP16–18 | fork/gguf、modelReferences 与 profiles。按预算读取元数据及张量目录，明确区分未知和损坏，核对主文件、投影、draft、模板、额外参数引用。只允许删除用户确认且未被引用的受管文件，未知运行状态保护文件。 |
| LCP19–24 | render/profiles、settings 下各页面、shared/settings、validation、launchOptions。由 Rust 保存 V2 与模型登记，读取旧设置仅限已授权源，禁止自动探查真实用户数据。测试旧值迁移、过期修订、兄弟配置、离页保存/放弃/继续、独立 API 密钥文件和服务端点、投影/聊天/推理/采样/投机解码。按原版字段语义保留 0、false、-1 与未指定，切后端保留休眠项。 |
| LCP25–27 | fork/capabilities、launchArguments、prepareLaunch 与 shared/extraArguments。运行时能力缓存与设备时限独立，保留 b10545 缩进用例。预览防抖 300ms，忽略过期结果。预览和启动共用校验和 argv，显示环境影响并隐藏秘密。 |
| LCP28–32 | render/launchController、controller、fork/LlamaCpp、config、observation、render/logs。变更门控持有快照，预检后切换，失败仅在确认已停后以旧快照恢复一次。沿用现有进程监管，保留带私有 API 密钥文件的非回环监听，通配地址转回环，测试只用回环。受验健康请求通过才发布运行态，失败清理，观察结果单独报告，旧观察不能覆盖新启动。真实小模型测试 /health、/props、/v1/models、换模型、停止与两份日志。 |
| LCP33 | 首次设置时从用户选定的旧版副本导入。通过 Electron 读取原版持久化的 V1 或 V2，原生插件预览后复制 GGUF 及运行时，重绑定位置并原子提交配置与选择。冲突向导入者报告，原数据和目标已有配置保留。重开清理未完成的暂存，密钥与外部模板重新授权。 |

仅在隔离测试目录运行。主程序保持普通用户权限，禁止调用未验证的二进制、导入真实口令、改变系统设置或构建第三方运行时。原版 Vue 窗口和 NSH 同状态窗口分别存证，未实际执行的测试保持待验。

[真实官方包冷装、双版本切换及回收](../evidence/macos/llama-runtime/README.md) · [旧数据副本证据](../evidence/macos/llama-legacy/README.md)
