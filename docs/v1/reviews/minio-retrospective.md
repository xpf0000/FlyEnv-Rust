# MinIO 首次迁移复盘

## 范围

未找到更早的 module.minio 复盘。按[前审](minio-service-pre.md)和路径历史重建，从占位基点 `100f523856cb48fea0d68f6d9bae5abaf588cf77`、调查 e611176e 到产品截止 `f4848493866b65b9e48a37b8c1716e2e28a94be9`。其中单模块任务起点 c17d4618，首次交付 48cc4965。原版固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。可见反馈一轮，两张红框图，要求恢复原有字标。没有第二次反馈或变更新设计的依据。

已提交证据见[早期服务](../evidence/macos/minio-service.md)、[增量验收](../evidence/macos/minio-delta.md)和[后审](minio-service-post.md)。未见待提交 MinIO 产品差异。当前工作区已有图标表中其它图标增补、Skill、UI 基准、Homebrew 和工具等修改。实窗沿用工作区，未纳入这些差异。项目记忆中的正式入口审查和组启动经验与仓库记录交叉核对。用户原图仅见本会话，中间 SVG 试改没有独立提交，临时日志不作长期证据。其他会话未知。

## 一次反馈，初验与后审都漏看了图形

1. **触发**。中文浅色，展开侧栏，选中停机的 MinIO。原版 Minio/aside.vue 明定 30×30、零内边距。4c35076a 注册时只指定 icon。48cc4965 的 Aside.tsx 默认 18 点，未指定 contain。[交付时的实窗](../evidence/macos/minio/first-empty.png)中名称和开关正常，图形仅余局部。代码缺项能追到初版，最早版本的像素未单独重放。
2. **放行原因**。起点已有 RustFS 的 30 点等比配置、UI 基准及整窗审查要求。行为清单没有单列 aside.vue。verify-minio-first.py 点真实导航后断言选版、偏好和日志，截图没有图形断言。MIO.ui.frame 比较主区列数和折叠，MIO.ui.controls 验了配置字段，MIO.service.consumers 验了启停。原版对照夹具留空侧栏，后审补拍展开态仍只比主区。旧十项探针不量模块图标，以上检查都能在残缺图形下通过。
3. **返修**。原版 SVG 与仓库素材逐字相同。先改整数 viewBox，再展开路径、转换圆弧，两轮实窗仍残缺，均已撤销。没有证据归因于 SVG 解析器。f4848493 仅在模块声明补 `asideIcon: { size: 30, contain: true }` 即恢复[完整字标](../evidence/macos/minio/sidebar-wordmark.png)。本轮未改产品。

## 其它已在交付前纠正的盲点

- 早期 c8ae64e4 修正路径越界，507a0a34 将长 RELEASE 从 60 点多行收至 24 点以内，保留完整可访问名称。两次都是文本存在却放不进实际空间。几何断言有效，但文字行高不能证明图形完整。
- 9593d0b1 后，目录身份未变仍可能被改坏。f39039a9 补启动前格式重验、临时授权撤销和离线日志，导入改用不同凭据验证遮盖。MIO.core.failure 和 MIO.files.write 保留真实格式及字节反例。
- 组启动成功不保证回页按钮恢复。实窗拆开启动、回页与停止后定位订阅生命周期，8467e2d6 修正，保留 group 脚本。热重载作废的窗口隔离后复跑。选择目录以绑定文件和双端口判定，短连接抽样连续失败后改核浏览器登录页与监听端口。后者仍需人工核对，不能只看 web 脚本退出码。

## 本轮防错与复跑

仅新增检查、记录和一条实测回执。沿用 [目标探针门禁](../migration/README.md#单目标验收)。同一测量函数拒绝旧图 36×34 像素、单块宽 36，接受修复图 60×8、五段宽 17/4/15/2/14。两张历史图的语言和窗口不同，仅比较图标列。两版都用真实导航，不依赖是否安装服务。

```sh
python3 scripts/check-migration.py --probe module.minio --only MinioWordmark --output "$TMPDIR/minio-wordmark.json"
```

macOS arm64、2×、中文浅色、1450×948、独立空根，App.tsx 真实选中后测量，端口 51264 得到与修复图相同读数。临时文件独立，正式[探针记录](../evidence/macos/module.minio-probes.json)只追加本项，保留原十项。未重验全部业务，未改历史结论。

计划只选 MinIO，RustFS 和 ImageCompress 不选。追加前目标检查实际报 `MinioWordmark: missing probe`。自测覆盖缺失、非零、错误命令、过期摘要及合法回执。追加后目标检查、架构检查和 25 项自测通过。未发现仍开放的本轮反馈。像素探针不判断字形细节、相邻文字间距、深色或运行中着色，后审仍需同状态比图。共享图标映射等间接依赖变化也须重新核对。
