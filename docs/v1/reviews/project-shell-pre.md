# macOS 项目目录授权及 zsh 初始化独立前审

**APPROVED** · E6 实现准入。审查人 `/root/consul_post`。原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 基线 `5d4ea5f`。先独立提取下列触发点、文件及历史，再与主审和[项目环境前审 E6](project-environment-pre.md)核对。主审接受三项授权保护。此处只验原版。E5 生成内容、E7 进程环境、Rust 接线与产品验收另查。

## 原版及准入断言

1. **读取与同步**。原版 `src/render/components/LanguageProjects/setup.ts:8–15` 按模块缓存实例，首次调用 `initDirs`、`fetchProject`。侧栏、列表、排序、StartupGroup 均可取同一实例。`Project.ts:295–318` 先通过 `src/render/core/DataDirectoryStartup.ts` 的就绪检查，未就绪时共用一次重试。跨模块读取 `flyenv-projects-dirs`。缺键成功且不写文件，空数组则写空文件以撤销，非空时按顺序以 LF 分隔，无末尾换行。读取已有项目、打开文件抽屉、排序或同步授权本身均不安装钩子或启动服务。
2. **写入时机**。`Project.ts:271–294,347–540` 新增依赖数据目录就绪、RoadRunner 专属端口同步、项目环境文件处理、保存目录集合、同步名单、初始化 shell，成功才插入项目。即使是系统版本也走此链。原版 macOS 项目文件异常可能仅提示并继续，后审需验证文件写入失败不会误授目录。目录同步失败跳过初始化，任一失败仅撤销本次加入的路径并重新同步，已有授权保留。已写入的项目文件或加载脚本可能仍在。若回退写入也失败，需报告真实结果，保留重试入口。
3. **编辑和删除**。`Project.ts:184–214,319–346` 完整编辑仅在旧进程确认停止后保存并异步处理环境，原先运行时才恢复。原版更换路径时没有主动清除旧值。`index.vue:575–608` 快编有改动且切换版本或属于 RoadRunner、Swoole CLI 时处理环境。普通备注或端口快编不安装钩子。Flutter `CreateProject.vue:525–545`、`EditProject.vue:530–542` 有独立入口。删除必须确认停止成功，失败保留行和授权。成功移除对应目录并同步，不删除项目文件、不卸载钩子、不额外启动。
4. **所有者和权限**。`Tools/ShellInitController.ts:34–126` 持有共享初始化请求，进度包不中断，终态解绑并释放以便重试。原版 `src/fork/module/Tool/{init,shellProfiles}.ts` 以用户权限写数据根下 `bin/.flyenv.dir`，拷贝内置 macOS 脚本至 `server/shell/flyenv.sh`。仅更新 UserHome 下的 `.zshrc`，不存在才新建，读写失败上抛。清理未注释的双引号 source 旧 `resources/helper/flyenv.sh` 或 `Resources/helper/flyenv.sh` 引用，按完整行判断是否追加，路径转义反斜杠、双引号、美元号和反引号。`src/fork/Fn.ts:290–312` 在 macOS 使用普通文件读写，无提权。未看到主动执行用户配置的步骤。
5. **执行边界**。`src/main/utils/{RunPath,ServerPath}.ts` 的数据根可覆盖，默认旧 PhpWebStudy 目录存在则优先。原版 `static/sh/macOS/fly-env.sh:28–81` 读取顺序不同，先看 HOME 下 `Library/FlyEnv/bin/.flyenv.dir` 再回退 PhpWebStudy。zsh 加载脚本时及 chpwd 时比较 SHA-256，变化才重新解析，去 CR、支持无尾 LF，只采绝对路径，经 zsh `:A` 解析并去尾斜杠。当前 PWD 须与单个条目完全相同且存在文件才 source 本地 `.flyenv`，显示成功或失败。没有子树授权或外部进程自动启动。Rust 的 `crates/platform/src/paths.rs` 数据根不同，读写需使用同一隔离根。测试不得从隔离根回退到真实用户目录。写入端不得接受能拆成多条授权的换行路径，不通过任意目标路径、软链接或提权扩大文件访问。

## 三个独立复现与主审决定

| 原版操作与实际结果 | ADAPT 及后审预期 |
| --- | --- |
| Bun 和 Deno 先后读取 [旧目录, A]。Bun 授 B，再由 Deno 保存 A，B 丢失。 | 串行重读最新有效授权集合。保留旧授权和其他模块的新增授权。已有项目清单不构成补授依据。 |
| Bun、Deno 共用 A，Deno 停止失败时保留。停止成功并删除后 A 被撤销，Bun 仍存在。 | 每项新授权登记模块与项目 ID，删除最后已知引用才撤销本次授权。无本次归属的旧授权保留。 |
| 原版读失败清空实例 allDirs，磁盘暂不变。恢复后直接保存 B，旧目录被覆盖。 | 读取失败停止写入，重试需重新读取。初始化失败仅回退本次新增。明确区分缺键、空集合、读失败。 |

## 证据边界与复跑

`42dce943` 增加就绪和初始化链，`f84aed13` 保护停失败，`96a8f0bf` 收窄 macOS 权限，`93c04fd0` 归集配置失败，`5fb81b4b` 增加新路径优先读取。已阅读固定版 `scripts/shell-init-test.ts:94–111` 的 macOS 单行幂等、无 bashrc 断言以及 `scripts/renderer-operation-boundaries-test.ts:430–475` 的六阶段及控制器断言。另读 `885e2c2b` 删除前 `043533fa:scripts/{site-data-directory-test,flyenv-shell-integration-test}.ts` 的新增顺序及公共失败门槛。未运行这些混合平台脚本。

在 macOS arm64、Node 24.14.0 运行[原版探针](../../../tests/parity/verify-original-project-shell.mjs)，以下命令从 Rust 仓库根执行。

```sh
(
  temporary_home="$(mktemp -d /private/tmp/flyenv-test-e6.XXXXXXXX)" || exit 1
  trap 'rmdir "$temporary_home"' EXIT
  env -i HOME="$temporary_home" TMPDIR="$temporary_home" ZDOTDIR="$temporary_home" \
    PATH=/usr/bin:/bin LC_ALL=C "$(command -v node)" \
    tests/parity/verify-original-project-shell.mjs ../FlyEnv
)
```

探针从 Git 固定提交加载 Project、ForkPromise、Tool/init、shellProfiles 及真实 zsh 脚本。使用内存存储与 IPC 替身，真实临时文件及 `/bin/zsh -dfc`。就绪阻断、同步失败回退、配置读取错误、旧引用清理、路径转义、重复写、无 bashrc 和上表三种原版缺陷均复现预期。仅允许自制标记文件运行，命中顺序为 A、A、B、旧目录。子目录、同前缀、相对路径、撤销后的空名单和两个文件均缺失时无命中。未加载任何用户配置，临时数据已清理。此探针不验证完整 Electron IPC、真实用户会话或 UI。后审需在受控 HOME 验证 Rust 正常入口、跨模块并发与重开、失败回退、目录权限及无多余服务启动。
