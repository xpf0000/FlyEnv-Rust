# 原版官方 Command Shortcuts 插件调查

固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，官方插件 `command-shortcuts` 0.1.3，API 1。历史 `b4e114ba` 加入插件。原版目录声明 Windows、macOS、Linux；固定提交的 `artifact.url` 为空，原版构建器只更新摘要并保留 URL。此次从源码构建本地归档。

- `render/controller.ts` 与 `manager.ts` 管理独立 Storage 键 `flyenv-plugin-command-shortcuts-v1`。显式保存目录及命令，支持分别排序、失败回退、损坏数据重试和操作时固定目标。编辑、删除及停用需保留磁盘目录和已有记录。打开目录、打开该目录的终端和执行已选命令是三个独立动作。
- `fork/launch.ts` 在交接前检验目录，分别调用系统 Terminal、PowerShell 和 Linux 终端。插件等待交接结果，命令的输出、退出状态和交互归系统终端。前端挂载不会运行预设。实际 shell 测试用私有临时目录和 `pwd`、`printf` 验证路径字面值、多行及目录缺失时阻止命令。macOS 的 `osascript` 调用由原版测试适配器记录，Windows 和 Linux 用例验证参数。

`python3 tests/parity/verify-original-command-shortcuts.py ../FlyEnv` 在阻断网络、只允许私有目录写入的源码归档内运行。29 项原版测试全部通过，原版构建器及插件契约验证退出 0。实际生成 7z 归档，用原版依赖解包，渲染入口、fork 入口和其余三个文件均与输出逐字相同，私有目录索引摘要与归档 SHA-256 相同。测试副本及归档已回收。

正式接入须先落实插件安装身份、生命周期及能力授予。在项目自己的目录和录入的短命令上验证显式执行、目录交接、失效目标、保存失败、重开及停用后资料保留。系统终端与文件管理器的实际交接及宿主重启后的权限由对应平台验收。独立前审待进行。
