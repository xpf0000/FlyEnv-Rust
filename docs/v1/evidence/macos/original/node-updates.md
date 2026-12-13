# 原版 Node 项目依赖检查

2026-12-13 在 macOS arm64、Node v24.14.0 上连续三次通过。原版提交 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。从仓库根执行，默认原版仓库为 `../FlyEnv`，也可将路径作为首个参数传入。

```sh
node tests/parity/original-renderer/node-updates-probe.cjs
```

[探针](../../../../../tests/parity/original-renderer/node-updates-probe.cjs) 核对固定提交的 `src/fork/module/Node/index.ts:461–476` 及 `yarn.lock:7482`，直接调用原版已安装的 `npm-check-updates@18.3.1` 的 `run({packageFile, cwd})`。子进程清空继承环境，使用独立临时 HOME、PREFIX、TMPDIR 和模拟项目，仅允许连接本次回环注册表。无下载安装、项目脚本或真实用户配置。每次检查均验证清单内容未变化。

| 输入 | 实测结果 |
|---|---|
| `latest=2.3.4`，另有 `2.7.3` | `^2.0.0 → ^2.3.4`，`1.2 → 2.3`，`1.x → 2.x`，`npm:@org/data@~1.0.1 → npm:@org/data@~2.3.4`。同版、较新版、已覆盖的 `2.x` 均无建议。 |
| `latest=3.0.0-beta.2` | 稳定版取 `2.7.3`，`3.0.0-beta.1` 可升 beta.2。 |
| 同名依赖及其他字段 | prod/dev 选较低下界，相同下界后项胜。另查 optional、packageManager，跳过 peer、`*`、`latest`、`file:`、`workspace:`。原版表格只显示 prod 和 dev。 |
| 项目和 cwd 都有模拟 .npmrc | cwd 注册表优先于项目，项目优先于环境。项目的 scope 仍生效，别名请求为 `/scope/%40org%2Fdata`。 |
| 混合成功及 404、空表、坏文件 | 并发峰值 8。首次缺包实际收到 8 次请求，结果保留其他建议。仅缺包或空表返回 `{}`。不存在的 cwd、损坏或缺失的文件均抛错。 |
| 同进程修改 latest 为 4.1.0 | 重查发出 0 个请求。换到另一项目及注册表，同名包仍报 `~2.3.4`，新包报 `4.1.0`。再指定不同 cwd 才重新取得 `4.1.0`。 |

最后一项可在依赖包源码映射 `src/package-managers/npm.ts:566–593` 核对。缓存键排除了 packageFile。原版 `ForkManager.ts:535–580` 会复用空闲进程，故手动刷新和项目隔离需要专门验证。上述请求次数和陈旧结果供差异复核使用。

本探针只验证原版调用所用依赖库。未启动 Electron、执行抽屉写入、测试真实注册表认证或其他平台。
