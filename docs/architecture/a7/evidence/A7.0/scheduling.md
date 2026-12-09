# A7.0 原版取证 · A7.3 懒初始化、版本缓存与状态调度

对照原版 `c39c72df` 和 Rust 基线 `6c971095`。以下原版路径相对相邻 FlyEnv 仓库；历史测试可用 `git -C ../FlyEnv show <commit>:<path>` 取回。A7.0 记录现状，A7.3 的实施和验收另行记录。

## 启动与首次使用

- Renderer 的真实入口是 `src/render/App.vue::initializeWhenAllowed/init/initializeModules`。数据目录 ready 后，给平台模块创建或复用轻量响应式 Module，绑定方法和 show/hide 观察。init 按侧栏配置筛出可见服务，批量调用 fetchInstalled 并 Promise.all。无可见服务时直接结束，后续可见性变化也可触发扫描（`src/render/core/Module/Module.ts::watchShowHide`）。所以原版确实存在启动扫描扇出，不能用它证明注册 64 个模块时只有默认页需要 I/O。
- `src/main/core/lazy/LazyRuntime.ts::load/peek` 复用正在加载的 Promise，成功才发布，失败清空 pending 供重试。OptionalRuntimes 把 PTY、OAuth 等改成动态 import。Capturer 没有快捷键且尚未加载时跳过，等待工厂后再读最新配置（`1e5051d3`），避免配置在等待窗口更新后被旧值覆盖。历史 `c8d352df:scripts/main-process-lazy-runtime-test.ts` 断言并发同一 Promise、未完成 peek 为空、失败重试；`836be585` 把策略接入可选工具。LazyRuntime 本身没有插件停用或实例代次接口。
- `src/fork/BaseManager.ts::init/exec` 初始化仅清插件缓存，实际命令按模块 import，命中则复用实例；doRun 仍会在每个请求上调用 target.init，且不等待它可能发起的异步后台工作。`f84aed13` 的代码注释说明提前导入 Cron 和重量级安装工具会拖慢无关 worker 命令。NSH 可复用 Rust Registry 的每项锁和惰性工厂，不需要复刻模块分支表。

## 版本扫描、目录缓存和持久化

- `Module.fetchInstalled` 在数据目录未就绪时返回 false 或等待 ready 后重试；已取成功可复用，新调用加入同一模块的等待者队列。fresh 等待旧批次结束后发新请求，同时合并保护 current 和 notes 的限制。内建走 app-fork:version/allInstalledVersions，插件走自己的通道。60 秒 UI 超时撤监听并唤醒等待者返回 false，迟到回包跳过；插件身份改变亦拒绝旧回包。布尔 isPlugin 检查不能识别禁用后重启相同类型的实例。源码合并同路径和版本的已安装项时保留运行状态。历史修复 `18a88e5b` 解决不支持的模块卡在 fetching；当前缺键以 false 结算，可重试。
- `src/fork/module/Version/index.ts::allInstalledVersions` 在每个批次开头清空进程内 versionDirCache，按 flag 调用模块，最后按 key 汇总。目录子项缓存在 `src/fork/util/Version.ts` 被多个目录枚举步骤复用；Nginx、Redis 的 allInstalledVersions 将候选二进制探测组成 Promise.all。汇总层会把单模块 Promise 拒绝记录后折成空列表，因此 renderer 收到的某些空列表并不能证明目录确实为空。Rust 实施应分别保留最后成功结果、空结果及错误。
- `src/main/core/ForkManager.ts` 普通 worker 数量上限取 CPU 数，优先空闲 primary，满时轮转到已有 worker 继续发送；专用 worker 又有独立路径。这个上限不限制单批或多批合计的版本子进程数。Renderer 的 60 秒也只停止等待。需要在 Rust 探测执行处对跨模块同时运行的实际工作计数，队列取消和已启动子进程终止、回收分别验证。
- `src/fork/util/Version.ts::versionBinVersionOutput` 等调用 `util/BinVersionCache.ts::BinVersionCacheAccess.run`。指纹为 realpath、mtimeMs、size，Windows 归一化大小写及分隔符，只取常规文件。无指纹、无 provider、get 超时或命中值形状不对都执行 loader，只有通过对应校验的值才 set。普通版本值要求非空字符串。Client 的 2 秒超时按 requestId 清 pending。客户端并没有按指纹合并同时 miss 的 loader。
- `ForkItem → BinVersionCacheBridge → ForkManager.binVersionCacheStore` 跨 worker 共用主进程数据。Store 等待 load，检查 schemaVersion 1，按指纹验证，写入后默认 2 秒防抖；Electron store 名 bin-version-cache。flush 等前一写入并按 revision 继续写并发产生的新快照，失败保留 dirty，退出调用 flush。`53800878:scripts/bin-version-cache-test.ts` 覆盖并发 flush、坏输入、超时及无效版本。路径、mtime 和大小相同的替换可能碰撞；也没有从持久化命中推断当前 PATH 仍选中该文件的依据。
- A7.3 应让显式刷新重新枚举候选，安装或删除成功后使候选快照失效；PATH、自定义根变化或软链接改向也应重新解析。二进制成功值可在重新核验指纹后共用；同身份并发 miss 合并，失败释放槽。测试同路径替换、不同探测规则、安装成功但刷新失败、删除和恢复，避免原路径复用时渲染过期列表或修改用户选中项。

## 后台状态和空闲回收

- `src/render/components/{Nginx,Redis}/aside.vue → core/ASide.ts::AsideSetup` 将 serviceRunning、serviceFetching 和禁用原因暴露给开关。Aside/Index.vue 的 trayIsRunning 汇总模块、已安装实例、自定义服务和启动组；独立监听系统图标变化，trayStore 深度监听、序列化去重并发送 APP:Tray-Store-Sync，tray.main.ts 接收。历史 `fc51bfce` 修复非默认组运行服务未点亮托盘；`0f2d2ff2` 修复托盘启动组来源。Rust 后台状态应覆盖不可见的真实运行实例，并保留执行中与已运行的区别。
- `components/StartupGroup/class/StartupGroupManager.ts` 按成员去重加载所需模块，按精确目标解析 running/executing/stopped/invalid，Runner 聚合部分运行状态并逐项处理失败。`src/main/core/ForkItem.ts` 把实际请求交给 ForkIdleLifecycle 计数，任务开始取消回收、最后任务结束才计时；pin 防止专用服务 worker 被当成空闲，终态驱动 pin/unpin，childExited/dispose 清计数及定时器。primary 180 秒、transient 10 秒是原版策略值。历史 `a36f299f:scripts/fork-idle-lifecycle-test.ts` 注入 scheduler 验证，测试文件后来在 `885e2c2b` 删除。Rust 应单独判断后台服务、下载、PTY、脏文档的所有者及持有期，切页只改变观察者需求。

## Rust 基线与后续可复现检查

`src/app/Bootstrap.ts` 对每个新增定义 initialize，1500ms 时钟遍历所有 tick。Nginx initialize 激活包管理器、查询状态并在 loadProfile 后 scan；Redis initialize 并行 scan 和查询状态。两者 tick 均请求状态。Rust 的 `crates/application/src/registry.rs::get` 对单模块创建加锁，manifest 不触发构造，但首次状态查询就会取实例。前端 `src/core/Module/ModuleInstalledItem.ts` 已有模块内 scanQueue、statusQueue 和操作修订号；保留这些行为并把扫描结果的有效期扩展到模块代次。Nginx 和 Redis 探测均调用 `crates/platform/src/process.rs::version_output` 等待命令，尚缺共享缓存和超时回收。

同目录 baseline.cjs 在 A6 源码注入 64 个轻量定义及手动时钟，baseline.json 记录 64 次 initialize、首拍 64 次 tick。它统计生命周期回调，不能换算成 64 次真实 OS 探测。后续需在真实入口分别计数工厂、scan、status、候选探测、同时活跃数、空闲计时器，并对比冷启动与复访。可控门闩覆盖同页并发首次访问、失败重试、刷新期间 PATH 或注册代次改变、隐藏运行中进程异常退出、等待和执行中的取消及回收。保留默认 Nginx 页面、Redis 侧栏操作和跨页文档状态。

本次在原版 HEAD 运行 `node_modules/.bin/tsx scripts/homebrew-upgrade-refresh-test.ts` 与 `node_modules/.bin/tsx scripts/startup-group-runner-test.ts`，均退出 0。前者实际验证受限刷新合并、失败报告、旧查询结束后发新查询及保留配置。历史 lazy、idle、cache 测试按提交读取，未在历史版本重跑。原版源码中的平台分支不构成 Windows/Linux 实测。
