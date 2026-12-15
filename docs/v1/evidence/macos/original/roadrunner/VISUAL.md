# RoadRunner 原版 macOS 界面基准

固定 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。先读 RoadRunner 的 Index.vue、aside.vue、ProjectEdit.vue 与 project.ts，再用现有 composer-probe.py 的临时 Electron 宿主挂载原版 Vue、Element Plus、SCSS、Tailwind、原版语言和主题。侧栏只挂 RoadRunner，版本、项目和 PHP 使用[固定数据](fixture.json)。菜单实际点击编辑，抽屉通过原版 AsyncComponentShow 打开，文件内容由内存接口提供。两组均为 Retina 2×。

| 原版状态 | 英文浅色 1200×800 | 中文深色 900×800 |
| --- | --- | --- |
| 项目空表 | [截图](shots/original-en-1200-light-projects-empty.png) | [截图](shots/original-zh-900-dark-projects-empty.png) |
| 项目运行与停止 | [截图](shots/original-en-1200-light-projects.png) | [截图](shots/original-zh-900-dark-projects.png) |
| 新建项目 | [截图](shots/original-en-1200-light-project-add.png) | [截图](shots/original-zh-900-dark-project-add.png) |
| 编辑上半屏 | [截图](shots/original-en-1200-light-project-edit.png) | [截图](shots/original-zh-900-dark-project-edit.png) |
| PHP Worker 配置与端口 | [截图](shots/original-en-1200-light-preset-worker.png) | [截图](shots/original-zh-900-dark-preset-worker.png) |
| PHP 下拉选择 | [截图](shots/original-en-1200-light-php-options.png) | [截图](shots/original-zh-900-dark-php-options.png) |
| 编辑下半屏 | [截图](shots/original-en-1200-light-project-edit-lower.png) | [截图](shots/original-zh-900-dark-project-edit-lower.png) |
| Existing Config | [截图](shots/original-en-1200-light-preset-existing.png) | [截图](shots/original-zh-900-dark-preset-existing.png) |
| Laravel Octane | [截图](shots/original-en-1200-light-preset-octane.png) | [截图](shots/original-zh-900-dark-preset-octane.png) |
| Fileserver | [截图](shots/original-en-1200-light-preset-fileserver.png) | [截图](shots/original-zh-900-dark-preset-fileserver.png) |
| Custom | [截图](shots/original-en-1200-light-preset-custom.png) | [截图](shots/original-zh-900-dark-preset-custom.png) |
| Service | [截图](shots/original-en-1200-light-service.png) | [截图](shots/original-zh-900-dark-service.png) |
| Static | [截图](shots/original-en-1200-light-static.png) | [截图](shots/original-zh-900-dark-static.png) |

## 适配检查

- 两组编辑抽屉宽 600 点，内部卡片宽 576。PHP Worker 的基本信息、RoadRunner、PHP 版本、端口、配置、运行、指定环境变量和 sudo 八卡高度依次为 156、110、72、82、82、160、212、72。五个预设合计宽约 454 点。[测量记录](shots/layout.jsonl)按 CSS 像素存储，含滚动位置对应的元素坐标。
- 新建默认端口 3000，编辑夹具存储 38080，挂载后从 .rr.yaml 的 address 读到 38081。Worker 和 Octane 有 PHP 选择器，Worker、Existing、Fileserver 有配置路径与加号。只有 Custom 可改命令。切换 Octane 后检查所选 PHP、127.0.0.1 及端口。取消后没有提交数据。
- Service 的第三行探测失败。版本页仅有 Static，检查三行版本文案和 GitHub Releases 链接。选择器、剪贴板、系统和网络由边界适配器隔离，截图只覆盖界面状态和上述交互。没有实际下载、写配置或启动进程。

## 重放

仓库根运行以下命令。要求相邻原版仓库已安装依赖，文件系统支持 APFS 克隆。

```sh
d=docs/v1/evidence/macos/original/roadrunner
python3 -B "$d/roadrunner-probe.py" --screenshots-dir "$d/shots"
(cd "$d/shots" && shasum -a 256 -c sha256.txt)
```

[双语断言结果](shots/renderer.log)和[PNG 摘要](shots/sha256.txt)由采集脚本生成。
