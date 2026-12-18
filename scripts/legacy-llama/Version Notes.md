# 导出旧版 FlyEnv 的安装版本备注

退出旧版 FlyEnv，把 Electron 用户资料目录复制到备份位置。macOS 通常使用 `~/Library/Application Support/FlyEnv`，从 PhpWebStudy 升级的安装也可能使用 `~/Library/Application Support/PhpWebStudy`。资料副本需要包含 `IndexedDB`。

在终端进入 macOS ZIP 解包后的 `Migration Tools/llama.cpp`，或源码检出的 `scripts/legacy-llama`。准备 Python 3 和独立的 Electron，以下命令以实测的 Electron 39.8.10 为例。替换三处路径，确保输出目录已经存在。

```sh
python3 export.py --version-notes \
  --electron '/path/to/Electron.app/Contents/MacOS/Electron' \
  --profile-copy '/path/to/backup/electron-profile' \
  --output '/path/to/backup/flyenv-installed-version-notes.json'
```

导出器在临时 Electron 会话中读取指定资料副本的 `flyenv-installed-version-notes`，完成后清理临时会话。原版安装和资料副本保持原样。JSON 保留备注正文及对应的模块、完整版本、可执行文件和安装目录。若旧版没有保存备注，该 JSON 包含空的备注表。输出须使用资料副本外的新文件，文件权限为 `0600`。

在 FlyEnv Rust 设置页的旧版版本偏好导入中，选择生成的备注 JSON，核对预览后确认。应用以原生扫描发现的安装身份匹配备注。同一次导入也可以选择旧版 `user.json`，其中保存扫描目录和已选版本。
