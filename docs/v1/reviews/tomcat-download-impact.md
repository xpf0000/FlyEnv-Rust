# Tomcat 共享下载增量复核

/root/review 仅续审 nginx.goal.cache-retry。对照 75bc79e8，managed_zip.rs（Git blob 8b61ad1a）新增 Publisher 缓存准备和重试选择。Nginx 的 download.rs 只引用该文件内未改动的 cached_archive 和 directory_entry_matches。cached_release 仍自行判定损坏，复核目录和源文件身份后仅抓取一次。权限错误、链接及缓存替换不会走新的发布者逻辑。

[原缓存双向回执](../evidence/macos/module.nginx/retry.md) 的坏包重取、中断无残件及并发替换零抓取仍适用。共享默认重试夹具通过只证明 Publisher 默认分支，本次没有重跑 Nginx 网络或实窗。
