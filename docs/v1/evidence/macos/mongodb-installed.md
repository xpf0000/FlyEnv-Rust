# MongoDB 安装与选择

macOS arm64 正常 App.tsx，私有数据根。通过服务页读取两套既有 Homebrew 服务器的真实版本 7.0.34 和 8.2.9。选择 7.0，在 8.2 行保存备注，退出后直接核对 preferences.json。第二个进程重开，确认同一版本仍选中、另一行备注仍在，详情中的二进制路径与实际安装一致。[正常服务页](mongodb-installations.png)

执行 `python3 tests/ui/verify-mongodb-installed.py --mongod /opt/homebrew/opt/mongodb-community@7.0/bin/mongod --mongod /opt/homebrew/opt/mongodb-community@8.2/bin/mongod --screenshots-dir /tmp/flyenv-mongo-ui`，两个窗口各有一段 AppKit 测试通过。
