# MkCert 原版 macOS 视觉基准

固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，复拍时 FlyEnv-Rust 为 c8bc6d9 工作树。先查 MkCert 的 Index.vue、aside.vue、Certs.vue、MkCertStore.ts 和 ServiceManager/base.vue、VersionManager/index.vue、brew/index.vue 及 style/index.scss。原版 be469ded 和 f98e9211 加入批量签发。ui-reference 中未找到按 MkCert 命名的图，因此从固定提交的 Vue 组件实拍。

复用 composer-probe.py 的临时 Electron 宿主、原版主题、Tailwind 和 Element Plus 语言包。使用[内存数据](fixture.json)，保留单个侧栏项。设置已选版本，禁用首次自动跳转。开始复用旧探针时，误沿用禁用 Homebrew 的适配器导致等不到表格，更换为仅关闭 MacPorts 页的专属适配器后通过。窗口均为 Retina 2×，表中宽高按逻辑点记录。

| 状态 | 英文浅色 1200×800 | 中文深色 900×800 |
| --- | --- | --- |
| 服务表，含失败行 | [截图](shots/original-en-1200-light-service.png) | [截图](shots/original-zh-900-dark-service.png) |
| Static 已安装 | [截图](shots/original-en-1200-light-static.png) | [截图](shots/original-zh-900-dark-static.png) |
| Homebrew 未安装该软件 | [截图](shots/original-en-1200-light-brew.png) | [截图](shots/original-zh-900-dark-brew.png) |
| 无站点 | [截图](shots/original-en-1200-light-certs-empty.png) | [截图](shots/original-zh-900-dark-certs-empty.png) |
| 默认和自定义路径 | [截图](shots/original-en-1200-light-certs.png) | [截图](shots/original-zh-900-dark-certs.png) |
| 版本选择 | [截图](shots/original-en-1200-light-options.png) | [截图](shots/original-zh-900-dark-options.png) |
| 批量任务可取消 | [截图](shots/original-en-1200-light-signing.png) | [截图](shots/original-zh-900-dark-signing.png) |
| 任务结束待确认 | [截图](shots/original-en-1200-light-confirm.png) | [截图](shots/original-zh-900-dark-confirm.png) |
| 一项成功一项失败 | [截图](shots/original-en-1200-light-results.png) | [截图](shots/original-zh-900-dark-results.png) |
| 移除所有版本后 | [截图](shots/original-en-1200-light-certs-no-version.png) | [截图](shots/original-zh-900-dark-certs-no-version.png) |

## 实测边界

- [布局记录](shots/layout.jsonl)中的 Service、Static 和 Homebrew 行高约为 53.2、59 和 49.2。证书页头高 59，版本框宽 208，站点卡高 118，含单行报错时高 134，任务页脚高 69。站点卡在两个窗口的宽度依次为 842 和 777。
- 两个测试站点均出现在列表，shop.test 未启用 SSL，使用默认路径。切换至 1.4.3 后，版本框显示新值；点击全部生成时，Certs.vue 仍将环境优先的 1.4.4 和两个站点 id 传给生成器。清空安装列表后空白内容区保留上次版本框文本。
- [交互断言](mkcert-captures.cjs)覆盖两种语言的真实分段切换、空态禁用、下拉操作、批量请求参数及确认后摘要。MkCertStore、版本列表、站点、文件和系统操作由夹具提供。签发中及确认图只展示原版终端容器和操作栏，不包含终端输出。没有运行安装、签发或信任操作。

## 复拍

在 FlyEnv-Rust 根目录、相邻原版已有 Electron 依赖时执行。脚本结束自动清理临时目录。摘要仅校验本组存档，加载动画可能影响下一次截图。

```sh
D=docs/v1/evidence/macos/original/mkcert
python3 -B "$D/mkcert-probe.py" --screenshots-dir "$D/shots"
(cd "$D/shots" && shasum -a 256 -c sha256.txt)
```

[两组回执](shots/renderer.log)通过，[20 张截图摘要](shots/sha256.txt)核对一致。
