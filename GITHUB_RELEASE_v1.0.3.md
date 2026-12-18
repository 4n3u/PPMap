# 星布谷地资源地图 · v1.0.3

本版仍为**外部 PSS 只读快照版**：不注入 DLL、不写游戏内存、不修改游戏文件。

## 下载

- GitHub Release：`PetitPlanet-Resource-Map-v1.0.3-windows-x64.zip`（本页附件）
- 蓝奏云备用：https://wwapd.lanzn.com/iwZeo4k7cz4d 密码：hgbq
- SHA256：`e5d325f833d016a9d6adbad81dc99230c2334a65fb7da308907ff6c41b647603`

## 更新摘要

- 更新窗口重做：绿色/奶油风格、按内容自适应高度、圆角裁剪，内容最多 10 行；
- 保留 GitHub、蓝奏云两个手动下载按钮，新增自动下载并安装；
- 自动下载显示进度、速率和完成后文件路径，可打开路径；
- 安装时自动关闭软件、替换程序文件并重启，保留 state 缓存；
- 安装成功后自动删除下载 ZIP 和临时解压目录；取消下载清理 .part；
- 蓝奏云密码不再明文显示，点击下载时复制到剪贴板；
- 更新通知改走 Cloudflare update.json（仅通知，不代理 ZIP），保留 GitHub/蓝奏云下载；
- 工具箱新增“下载完整日志”，导出系统/运行/地图/实体/抓取统计及原始日志；
- 补全胡途指路牌、岛屿宝箱、旅行漂流星及小岛地形/模型修复；
- 继续沿用外部 PSS 只读方式，不注入游戏。

## 更新检查说明

- 更新检查优先读取 Cloudflare 的 `update.json` 通知；
- Cloudflare 不可用时回退 jsDelivr / Fastly / GitHub raw / GitHub API / Atom；
- 下载仍使用 GitHub Release 与蓝奏云，Cloudflare 不代理 ZIP；
- 完整发布说明见仓库：[RELEASE_NOTES.md](https://github.com/WeskNissenFOX/petitplanet-resource-map/blob/main/RELEASE_NOTES.md)。

完整说明与历史版本见 `RELEASE_NOTES.md`。
