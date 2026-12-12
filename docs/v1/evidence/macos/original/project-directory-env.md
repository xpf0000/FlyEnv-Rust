# 原版 macOS 项目目录环境回放

对应[项目环境 E5–E6](../../../reviews/project-environment-pre.md)。在 macOS arm64、Node 24.14.0、原版已安装 TypeScript 5.9.3 和 pathe 的环境执行 `node --unhandled-rejections=strict tests/parity/verify-original-project-env.mjs ../FlyEnv`，退出 0。脚本用 Git 读取 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 的 `src/render/components/LanguageProjects/Project.ts`、RoadRunner 项目函数和共享计时模块，转译后运行原版方法。文件、目录、localForage、弹窗提交、消息和 ShellInitController 均为内存替身。只比较生成文本，没有执行内容或访问用户配置。

- **生成与更新**。系统版本首次写零字节。首次使用绑定版本，首行为 `#!/bin/zsh`，下一行按安装根、bin、sbin 的顺序拼接存在的目录，接入原 PATH，末尾标注项目 ID，无尾换行。已有空文件不补首行。更新对全文 trim，删除空行和包含本项目标记的行，保留其他项目与手写行，末尾追加新绑定。重复更新不累加。切回系统只清理旧绑定。候选目录全缺失时首次不写，已有时移除旧行，两者仍可返回成功。
- **顺序与回退**。目录未就绪时无写入。RoadRunner 先更新配置端口，配置写失败中断。普通项目先处理 .flyenv，再保存目录、重新读取、按换行同步、等待 shell 初始化。新增在初始化成功前不入项目列表。同步失败或初始化返回空结果时，仅撤回新增目录并重同步，已写的 .flyenv 保留。重复登记的目录不撤回。这覆盖 `42dce943` 的顺序调整以及已删除的 `043533fa:scripts/site-data-directory-test.ts:37–47` 的两项断言。
- **历史缺陷**。匹配标记用子串，短 ID 可误删较长 ID 的行。文件读写抛错后有提示，后续仍可返回成功。按 `src/main/core/AppNodeFn.ts:700–729` 模拟普通读取失败返回空串时，旧内容会被覆盖。目录保存抛错后只在内存中增加目录。新增后若目录列表读取失败，原版清空内存再回退，旧目录也被写成空列表。新版需用严格读取、明确 ID 边界及原快照保护已有数据。

仅验证原版组件算法与调用顺序。实际跨进程持久化、并发、系统目录授权和 shell 启动文件另验。
