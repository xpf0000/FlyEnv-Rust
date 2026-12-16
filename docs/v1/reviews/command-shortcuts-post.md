# 快捷命令 macOS 实现后审

独立审查人 mcp_generation_review，2026-12-16，macOS arm64。审查 FlyEnv-Rust 53bb7aac25e81d6c425967825be1d25471aa9ac7 之后的工作树和新增文件，对照原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c、[已批准的前审](command-shortcuts-pre.md)及[主清单](../modules/command-shortcuts.md)。初审结论 RECHECK_PENDING。以下仅核对 macOS 入口。

## 初审发现

1. **CS04 悬挂链接会被空库保存覆盖。** 在临时配置根把 flyenv-plugin-command-shortcuts-v1.json 设为指向不存在文件的符号链接。实际 AppContext 调用 read 返回空目录，write 返回成功并替换原链接。shortcuts.rs 的 read 先 try_exists 跟随链接，未走 symlink_metadata。指向现有目录的链接及坏 JSON 均能拒绝且保持原状。建议以不跟随链接的元数据检查区分缺失和非法文件，读写均验证。
2. **CS02–04 停用与普通换页共享缓存。** 原版 src/render/core/Plugin.ts 163–187 在停用时从 loadedPlugins 删除对应条目，重启用后重新导入，普通进出页面则复用。迁移初版 src/plugins/Registry.tsx 和 render/manager.ts 使用固定单例，remove 后仍保留 initialized 和旧目录。停用时若从备份恢复另一份有效目录，再启用会继续看到已删除的命令，后续编辑可能覆盖恢复的数据。需要在实际移除时使控制器失效，未完成的读取不能重新发布旧目录，普通换页仍复用。此项由源码和控制器加载断言确认，初审未运行 NSH 热切换。
3. **CS15 畸形校验和终端回包被当作成功。** 临时替换桥为返回 false、null、空对象的实现，保留原 manager.ts 的 handoff、控制器和 path.ts。三种值均会使 run 成功和 openFolderPath 进入打开阶段。bridge.request 只作 JSON 解析与类型断言。validateDirectory 和 openTerminal 应明确要求 true，openPath 最终确认仍兼容原版 true、空串、错误串。模拟观察超时能返回 launchUnknown，拒绝重复点击，迟到结果不覆盖成功重试。
4. **CS15、18 尚在启动时的应用退出。** admission.rs 为应用请求安装取消作用域，退出等待 30 秒。初版 shortcuts.rs 的 wait 仅等待启动器 60 秒，未检查当前取消信号。如果系统自动化授权仍悬而未决，退出可能先超时。建议在派发前及轮询期间检查取消，回收属于本次请求的启动器，将可能已交接的终端状态报告为不确定。不得杀掉用户的终端会话。此为时序分析，未向系统请求自动化权限。

## 源码核对

- CS01–02。原版 Module.ts、aside.vue 使用 console 组第 5 位，30 点图标容器内两边各 6 点留白，非服务、非托盘。新入口按已验证的目录项目注册，使用 18 点图标和中英标题。AppModules.remove 会检查占用、解除模块和处理当前路由。宿主对包名、模块名、正式来源、0.1.3 声明、启用偏好、安装身份和冲突再次验证，未从归档加载脚本。安装替换用写锁，读与交接用读锁，启动器等待发生在释放读锁后。
- CS03–05。原版 b4e114ba 包含现有控制器、版本 1 目录和测试。readCatalog 检查全目录唯一非空 ID、非空字段、路径及命令 NUL，忽略旧目录图标。控制器合并加载请求、写入期间拒绝二次保存，深拷贝并先写后发布。路径和命令逐字保存，名称和说明裁掉首尾空白。宿主以私有临时文件同步后替换。初审缺口见前两项。
- CS06–08。按原版 FolderDialog.vue、CommandDialog.vue、Index.vue 核对两个对话框与删除确认。560 和 640 点宽、首字段聚焦、组合输入状态、失焦必填、多行回车、关闭遮罩禁用、选择目录期间禁保存、异步返回时检查挂载状态。确认删除交给控制器按 ID 更新目录，未调用目录删除。系统选择器、IME、键盘焦点仍归实窗验收。
- CS09–12。按 Index.vue、FolderCard.vue、FolderAvatar.vue、avatar.ts、lang 核对标题、卡片层级、248 点滚动区、行内按钮顺序、占位提示、标题截断、四组渐变及字符首码点。窗口宽度 1280、1536 切换列数。两级拖动分别持有临时顺序，全页共享禁止其他动作的状态，取消或失败回到控制器已发布顺序。加载中当前使用正文旋转图标，原版为 v-loading 遮罩。视觉差异与真实拖动另验。
- CS13–15。按原版 manager.ts、controller.ts、path.ts 和 f84aed13 的共享请求终态语义核对。目录打开和终端按不同映射防重复。目录终端按目录 ID 交接，预设按命令 ID 交接，原路径和完整命令即时复制。Rust 单回包代替进度消息，观察超时不重放。目录校验通过后才允许 Finder 派发，成功不弹提示。异常和超时边界见第三、四项。
- CS16–18。对照 fork/terminal.ts、fork/launch.ts，目录必须绝对且 stat 为目录，目录链接保留原拼写。省略命令才是纯目录模式。带命令时以 if cd 成功为前提执行整段文本。单引号路径字面量再经 AppleScript 反斜线、引号和换行转义，绝对路径 /usr/bin/osascript 后分别传 -e 与脚本，未使用外层 shell。系统 Finder 由 /usr/bin/open 派发。成功仅说明启动器已交接，不推断用户命令的退出码。

## 验证记录

1. 原版运行 `node --import tsx --test --test-name-pattern='^(?!Linux |Windows )' plugins/command-shortcuts/tests/*.test.ts`，Node 报告 29 项通过，包括纯字符串构造断言，无其他平台实机测试。原版引入提交 b4e114ba，查阅了删除前 043533fa 的宿主路由断言。另运行 `python3 -B docs/v1/evidence/macos/original/command-shortcuts/verify.py`，英中各 18 个状态通过。
2. 将原版 controller、avatar、path 三个测试文件复制到一次性目录，只重定向 renderer 导入到本仓库，path 测试保留原版 fork 目录校验，19 项通过。另以信号和 PanResponder 代理回放本版 reorderGroup，命令、单列、双列、三列各验证位移、互斥、失败回滚和终止清理。模拟不能替代 NSH 手势测试。
3. `cargo test --offline --locked -p flyenv-application --lib plugins::shortcuts` 初审 4 项通过。仅在临时目录以合成多行命令验证引号路径和目录失效后无落盘。未执行用户预设，未启动 Finder、Terminal 或 NSH。
4. 以 17:23 的 libflyenv_application-9fbb9cf14cb72c1a.rlib 链接一次性 Rust 入口，仅透传 AppContext::request。用 tests/ui/verify-command-shortcuts.py 的 profile 在临时 HOME 读取本地正式归档清单，创建空脚本及合成安装记录。独立验证首次读取、写入及重读、禁用时拒绝读写与目录校验、重启用恢复、卸载后数据保留和入口不可用。缺安装令牌、变更清单、重算令牌后的未审声明、非正式来源、停用和畸形安装记录均拒绝执行，恢复合法记录后数据完整。六种非法路径均拒绝，带中文、美元、引号、反斜线及尾空格的实际目录与其链接均通过校验。临时文件已清理。
5. 以上不含从真实归档完成安装事务、macOS 系统自动化拒绝、实际终端工作目录标记和 UI 同状态验收。普通开关与真实归档安装分开记录。

## 修正复核

2026-12-16 17:28，独立复核以上四项修正，通过。审查范围为宿主、控制器、UI 源码及以下合成夹具，真实窗口和系统 Terminal 交接单独验收。

- 复用 17:27 新宿主的临时根 AppContext 探针。悬挂的符号链接和指向目录的链接分别读写，均返回 invalidCatalog，链接仍存在。损坏的 JSON 不被覆盖。再次确认停用拒绝读写及校验、重启用保留数据、卸载后读入口失效且文件保留。
- Registry 中 command-shortcuts.dispose 释放安装代次，重建控制器。隔离桥模拟旧目录校验尚未完成就释放，后续 openPath 未执行。旧控制器挂起读取，再次移除和重建后，新实例先收到一行，旧实例迟到的空目录只更新旧对象。新实例仍为一行。普通连续两次 load 仍只读一次。
- 对 validateDirectory 和 openTerminal 分别重放 false、null、空对象及 true。前三种均失败，路径确认失败后未调用打开器。true 成功。模拟观察超时、重复拒绝及迟到结果不覆盖新状态再次通过。openPath 保留字符串确认兼容。
- 检查 spawn 前取消和 wait 内取消分支。新测试使用 /bin/sleep 作为测试进程，取消后返回 launchUnknown，并拒绝取消作用域中的第二次派发。只操作所属子进程，没有关闭已交接的系统终端。
- 使用下列命令独立复跑 7 项全部通过。归档摘要 3b2073b7229c3551753d151f621d87412d5cd3f2ceb1db2fb3c8901308419ae2。子进程用合成许可、临时根和本地回环市场完成真实归档安装、坏数据保护、未声明方法拒绝、停用重开、重启用、同版重装、清单变更拒绝、卸载后保留数据。没有执行包内 JavaScript。

```sh
FLYENV_TEST_SHORTCUTS_ARCHIVE="$(cd ../FlyEnv && pwd)/dist/plugins-release/command-shortcuts-0.1.3.flyenv-plugin" cargo test --locked --offline -p flyenv-application --lib -- --include-ignored plugins::shortcuts licensing::market_flow::approved_shortcuts
```
