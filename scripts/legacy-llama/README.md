# 从旧版 FlyEnv 迁移 llama.cpp

同一工具也支持[导出已安装版本备注](Version%20Notes.md)。

退出旧版 FlyEnv，分别复制 Electron 用户资料目录和 `server/llama-cpp` 数据目录。macOS 的资料目录通常在 `~/Library/Application Support/FlyEnv`。从 PhpWebStudy 升级的安装可能仍使用 `~/Library/Application Support/PhpWebStudy`。资料副本需要包含 `IndexedDB`。保留数据副本中的 `models` 和 `runtimes`，供后续原生导入使用。旧版若指定自定义模型目录，另外复制该目录或放进数据副本的 `models`。在 `--source-models-root` 填写复制前的绝对路径。

打开 macOS ZIP 中的 `Migration Tools/llama.cpp`，或在源码检出中进入 `scripts/legacy-llama`。导出需要 Python 3 和独立 Electron。实测 Electron 39.8.10。

```sh
python3 export.py \
  --electron '/path/to/Electron.app/Contents/MacOS/Electron' \
  --profile-copy '/path/to/backup/electron-profile' \
  --data-copy '/path/to/backup/llama-cpp' \
  --source-models-root '/old/original/server/llama-cpp/models' \
  --source-runtimes-root '/old/original/server/llama-cpp/runtimes' \
  --include-runtime-selection \
  --output '/path/to/backup/llama-cpp-legacy.json'
```

两个 `--source-…-root` 参数填写旧安装使用的路径，即使旧路径已不存在。导出的 JSON 保留原始模型绝对路径，后续导入用它们匹配数据副本。`--include-runtime-selection` 从资料副本的 `user.json` 读取已选运行时的路径和版本，可省略。输出目标应为两份副本之外的新文件。

导出器把 `IndexedDB` 复制到临时 Electron 会话，只读取 llama.cpp 的存储键。有效 V2 优先，缺失或过期才读取 V1，损坏的 V2 会报错。描述文件保留 API 密钥文件的路径引用。密钥文件、许可、PID、日志和模型二进制留在各自的源位置。导出结束会清理临时会话。Electron 仅用于这一步，FlyEnv Rust 本身独立运行。

在 FlyEnv Rust 中安装官方 llama.cpp 插件。首次配置前打开 **llama.cpp → 设置 → 导入旧版数据**。选择导出的 JSON 和数据副本。把自定义模型单独备份时，再选择该模型副本。预览后核对候选数量与提示，再确认复制。确认会整体提交。损坏或包含不支持链接的备份会失败并保留现有数据，可修好副本后重试。

目标须使用初始设置，且导入的模型目录、同版本运行时不能与现有数据冲突。导入只接受自己信任的运行时备份，应用后续会执行这些文件以检查能力或启动服务。旧密钥文件和自定义聊天模板需重新选择。非回环监听在恢复 API 密钥之前仍无法启动。模型原文件缺失时保留对应设置。模型和运行时占用的磁盘空间取决于备份内容。

在相邻 `../FlyEnv` 已安装开发依赖时，可运行 `python3 tests/parity/llama-legacy/run.py`。夹具使用固定原版提交 `c39c72d` 写入实际 Electron 存储，在 macOS arm64 验证 V2 优先、缺失及过期回退、损坏拒绝、运行时选择、两份副本只读和拒绝覆盖现有输出。
