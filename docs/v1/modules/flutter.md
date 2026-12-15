# Flutter macOS 主清单

基准 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，src/render/components/Flutter/{Module.ts,aside.vue,Index.vue,General.vue,AndroidToolchain.vue,CreateProject.vue,EditProject.vue}，共用 LanguageProjects、ServiceManager、VersionManager，src/fork/module/Flutter/{index,android,project,fs-utils,util}.ts。采纳[独立前审](../reviews/flutter-pre.md) FLP01–12，按下列工作项逐步接入。

- FLT1 语言组 20、flutter.svg、项目侧栏及托盘，顺序 General、项目、服务、版本管理、Android。SDK 没有常驻服务，启停属于具体项目。沿用 LanguageProjects、版本缓存和服务监管。空配置和日志映射沿用 c9264299，项目配置与项目日志独立。MCP 按元数据另验。
- FLT2 已安装服务表进入即查。通过共享目录批次和缓存查 flutter、bin/flutter、flutter/bin/flutter，含 FLUTTER_ROOT、默认目录、原版目录、PATH、自定义和受管副本。版本表解析 --version，详情先找 PATH，后备来源和搜索路径可见，--version --machine 失败时用普通文本。
- FLT3 原版仅 Static，Stable 默认与 Beta 切换。每次从 Google releases_macos.json 获取，不读 localStorage，按架构选 ZIP。验证官方 SHA256、归档边界、取消、暂存、验证、发布、卸载和已绑定项目保护。版本与渠道联合标识避免歧义，显示原始版本。原版解包后 git init 不能在用户已有 SDK 上执行。只装官方成品。
- FLT4 General 按 Vue 顶部五项、左 272 详情卡、右侧命令和控制台。SDK、Doctor 和 Android 查询相互独立。精确保留 Doctor 解析、刷新、复制、清除及输出滚动。命令只走原版列出的 SDK 动作，项目命令检查 pubspec.yaml，运行完成后按实际命令刷新。用户主动调用自己的项目工具与由 FlyEnv 构建第三方软件分开，后者不在范围。
- FLT5 Android 页独立检查七项、引导链接、设备列表和状态、目标、断开、详细信息、项目命令。按 310016fa 和 7185d419 限定 macOS 仅 .zshrc，按动作独立返回结果。测试只在隔离 HOME 和临时项目运行，不连接用户设备。
- FLT6 项目表、创建与编辑抽屉按 Vue 520 和 620 宽度、模板、版本、组织、可选注册、目录环境和切页。pub.dev 搜索及版本、配置读取与预览、ID、Firebase、图标、文件写入和警告逐项按 FLP09–12。保留复杂依赖和未知字段，拒绝过期文件及路径越界。
- 模块持有 SDK 传输及操作，项目运行沿用既有项目所有者。切页保留，关闭回收。下载中断清临时数据，发布后等明确结果。命令结束区分退出、取消与未知状态。项目创建成功后配置、目录环境、注册失败分别保留已完成项，禁止重试时覆盖项目。

## 已复核

本机原版 master 干净。macOS 15.0.1 arm64 在临时目录链接原版 src 和 node_modules，对 scripts/flutter-android-test.ts 副本仅保留第二组循环的 macOS=true 分支，原版 tsx 执行退出 0。确认两次修复只写一次 ANDROID_HOME、ANDROID_SDK_ROOT 和 PATH，未建 .bashrc。未测非目标平台。原版 test/test2.ts 为本机手动示例，未访问其数据。首次只读获取官方 macOS 清单返回 147 个 arm64 stable 和 131 个 arm64 beta 条目，均有 SHA256。官方 ZIP 和真实运行结果另记。
