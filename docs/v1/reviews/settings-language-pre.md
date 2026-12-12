# 设置语言的前置调查

行为 `settings.language-selection` 与 `settings.language-commit`。独立审查者 `inventory`。固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，macOS。下文收录主代理的签名包实测与独立复核的原版失败路径。

- `Setup/Common.vue` 挂载 `Setup/LangSet/index.vue`。后者从 `src/lang/catalog.ts` 和 `LangSetup` 提供预装与自定义语言列表、重新扫描与打开语言目录。原版目录包含 34 个内置键，涵盖 `zh`、`zhhant`、`pt`、`pt-br`；正规化保留具体键并支持传统中文区域别名。`LanguageRepository` 读取清单、支持英文本地回退，验证语言目录身份及自定义元数据。
- `src/render/core/LanguageService.ts` 通过生产 IPC 准备语言和组件语言，确认本次请求仍为最新后提交。收到成功应答后，渲染层才更新翻译和组件语言；失败从 `LangSet` 通知。`LanguageCoordinator` 管理准备令牌、失效时间、持久化、原生菜单刷新和进程间通知，原版主进程对磁盘失败的完整回滚仍需独立核对。
- 历史 `7196f85c` 与 `746b42ec` 引入协调提交及内置和自定义包接入。`885e2c2b` 删除旧脚本。本轮从其父提交 `043533fa41973ca81e9bb3863a99314fb637bbe3` 的干净临时归档运行 `tsx scripts/language-{coordinator,repository,main-integration}-test.ts` 三个脚本，均退出 0。覆盖过期和迟到令牌、自定义发现、落单读取、无效输入及主 IPC 接线；原版测试中的持久化为受控依赖。
- 原生 `src/lang/index.ts` 目前提供 `en` 与 `zh-CN`，`src/store/Preferences.ts` 在桥接 `settings.save` 前即应用选择。签名包 `9fcd5da` 的隔离设置实测保存被拒后界面变为中文，磁盘保留英文，恢复文件并重开回到英文。正常保存三个外观设置及重开通过。已有并发保存队列、设置持久化及主题存储需要随对应变更验证。[签名包证据](../evidence/macos/packaged-onboarding-9fcd5da.md)

## 独立复核与裁决（macOS arm64）

**批准分别迁移英中切换的提交顺序。** 原版语言选择框绑定 `appStore.config.setup.lang`。同值或切换中直接返回，只有 `switchLocale` 成功才更新选择，失败弹出错误并释放忙状态。渲染层同步准备主进程词典和 Element Plus 词典，通过请求序号过滤过期结果，取得提交确认后才更新二者。原生应用可复用现有串行队列和 Rust 持久化，不需要移植 Electron 的令牌协议。

固定原版的主进程存在一处例外。在私有设置文件上制造真实 `ENOTDIR` 后，源 `LanguageCoordinator.commit` 先调用 `applyLanguagePayload` 和 `setServerLocale`，随后 `persist` 失败。Vue 主进程词典与 `Server.Lang` 均已切换，`snapshot/bootstrap` 和磁盘仍是旧值。原生菜单/托盘的专用刷新和托盘/在线 fork 的专用发布调用数均为零。失败已消费令牌，重新 prepare 再提交成功。此结论针对原版方法与实际 Vue i18n，未把普通全局 `Server` 的防抖观察器当成一次语言广播，也没有声称重放了完整 Electron 窗口。历史协调器用例的 `persist` 成功回调只记录值，其抛错断言是防止启动回退覆盖偏好；没有验证 commit 写盘失败后的各消费者。原生端应保持上一次成功语言，避免复刻原版主进程提前变更。

- 队列应接收本次手势的局部改动，轮到本项时再与最新成功值合并。Rust `settings.save` 成功返回的规范设置一次性传给 `applySettings`，统一更新翻译 signal、NSH `setLocale`、主题/强调色和托盘样式。失败要在原语言提示，保持已提交选择，并允许下一项继续；配置加载的迟到响应也不应覆盖较新的成功提交。
- macOS 窗口须覆盖先排语言、再排主题或托盘样式的两种结果。首项失败时后项不得隐式持久化失败语言；首项成功时后项不得用过时全量快照将语言改回。重复/连续手势需有明确终态。核对设置页、侧栏、至少一个模块、退出确认、实际托盘菜单与重开值。Rust 的 `Settings::is_chinese` 由 AppLog 按落盘设置选择诊断文案；NSH 模块/路由标签与 `Tray.ts` 从当前语言取值。保存成功和失败都要覆盖这些读取路径的边界。已有签名包拒写回归入口位于 `ce8e116`，用于对照修复前后的正常窗口。[包内设置实测](../evidence/macos/packaged-onboarding-9fcd5da.md)
- **完整语言目录仍须单独后审。** 原版 `Application.ts` 分别使用 `Server.Static/lang` 与 `resolve(Server.BaseDir, "../lang")`。已在临时根从固定源码生成 34 个内置包。原版 `zh-CN → zh`、`zh_TW → zhhant`、`pt-BR → pt-br`，且像 `en-domain` 会归成 `en`。原生当前只存 `en`、`zh-CN`。后续须给旧值明确兼容规则并确认模块、托盘、AppLog 等英中二选一的消费方。
- 自定义列表按子目录名/元数据 `lang` 一致且 `label` 为字符串列出，按代码排序，内置同名优先。列表只读元数据，发现一项不代表其翻译可加载。按需加载该目录顶层普通 `.json` 对象，按文件名构成命名空间，忽略 `index.json` 与嵌套目录。加载后命中缓存，主动刷新当前仍存在的自定义语言会失效缓存并重新应用。启动选项缺失/损坏时回退英文并提示一次，保留原偏好；当前自定义项消失后，单纯刷新列表不会自动重设偏好。
- 打开目录前仅当当前语言恰为 `zh` 时生成中文模板，其余含繁体、自定义都取英文。原版以 `wx` 补写缺失文件，保留原元数据和译文；成功后打开用户语言根。模板与内置资产目录分开，同名模板不会覆盖包内词典。后审应单测模板失败、真实打开位置、受管目录身份和只读内置资源，不能用菜单显示了 34 个名字替代真实翻译与回退。

### 私有目录复跑

在 FlyEnv-Rust 仓库根执行。需要固定原版检出及其已安装的开发依赖。测试直接运行原版资产构建、仓库、协调器和 Vue i18n。临时数据包括翻译资源与设置；使用 `ENOTDIR` 让拒写对当前用户权限不敏感。已得到 `failed commit [ 'zh', 'zh', 'en', 'en', 0, 0 ]` 和最后的通过信息。

<details>
<summary>展开可执行命令</summary>

```sh
(
  cd ../FlyEnv || exit 1
  test "$(git rev-parse HEAD)" = c39c72dfa6bbfcd61c65fae29231b99460e8bc7c || exit 1
  probe_dir=$(mktemp -d) || exit 1
  trap 'rm -f "$probe_dir/replay.mts"; rmdir "$probe_dir"' EXIT
  cat > "$probe_dir/replay.mts" <<'PROBE'
import assert from "node:assert/strict"
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises"
import { tmpdir } from "node:os"
import { join } from "node:path"
async function run() {
const { buildLanguageAssets } = await import(join(process.cwd(), "scripts/build-language-assets.ts"))
const { LanguageRepository } = await import(join(process.cwd(), "src/main/core/LanguageRepository.ts"))
const { LanguageCoordinator } = await import(join(process.cwd(), "src/main/core/LanguageCoordinator.ts"))
const { applyLanguagePayload, getActiveLocale } = await import(join(process.cwd(), "src/lang/runtime.ts"))
  const root = await mkdtemp(join(tmpdir(), "flyenv-locale-"))
  try {
    const builtInRoot = join(root, "bundled"), customRoot = join(root, "lang")
    await buildLanguageAssets({ sourceRoot: "src/lang", outputRoot: builtInRoot })
    const repo = new LanguageRepository({ builtInRoot, customRoot })
    assert.equal(Object.keys((await repo.ready()).locales).length, 34)
    const zh = await repo.initializeCustomTemplate("zh")
    await writeFile(join(zh, "index.json"), JSON.stringify({lang:"zh", label:"keep"}))
    await repo.initializeCustomTemplate("zh")
    assert.equal(JSON.parse(await readFile(join(zh, "index.json"), "utf8")).label, "keep")
    assert.deepEqual(await repo.listCustom(), [])
    const custom = join(customRoot, "zz-demo"); await mkdir(custom)
    await writeFile(join(custom, "index.json"), JSON.stringify({lang:"zz-demo", label:"Demo"}))
    await writeFile(join(custom, "base.json"), "[]")
    assert.equal((await repo.listCustom())[0].locale, "zz-demo")
    await assert.rejects(repo.load("zz-demo"), /Invalid custom locale namespace/)
    const settings = join(root, "settings.json"); await writeFile(settings, "en")
    let server = "", refresh = 0, publish = 0, blocked = true
    const c = new LanguageCoordinator({repository:repo, runtime:{apply:applyLanguagePayload},
      setServerLocale:v=>{server=v}, refreshNativeUi:()=>{refresh++}, publish:async()=>{publish++},
      persist:v=>writeFile(blocked ? join(settings, "denied") : settings, v)})
    await c.initialize("en"); const prep = await c.prepare("zh")
    await assert.rejects(c.commit(prep.token), {code:"ENOTDIR"})
    const state = [getActiveLocale(),server,c.bootstrap().payload.locale,await readFile(settings,"utf8"),refresh,publish]
    assert.deepEqual(state,["zh","zh","en","en",0,0]); console.log("failed commit",state)
    await assert.rejects(c.commit(prep.token), /Unknown language preparation/)
    blocked = false; await c.commit((await c.prepare("zh")).token)
    assert.deepEqual([await readFile(settings,"utf8"),c.snapshot().locale,refresh,publish],["zh","zh",1,1])
    console.log("34 bundled locales, custom listing, template preservation and retry passed")
  } finally { await rm(root, {recursive:true,force:true}) }
}
run().catch(error=>{console.error(error); process.exitCode=1})
PROBE
  ./node_modules/.bin/tsx --tsconfig tsconfig.json "$probe_dir/replay.mts"
)
```

</details>
