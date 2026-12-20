# v1.0.5 手动发布检查清单

## 本地已完成

- 最终包：release/v1.0.5/PetitPlanet-Resource-Map-v1.0.5-windows-x64.zip
- SHA256：22465693fbdfe3335fc64faf24cf80af2f42b55539ecb329b0308d50f5f4c5aa
- 源码已同步到官方仓库工作区，尚未提交、未推送；
- GitHub Release 已上传；根目录 update.json 已切换为 v1.0.5；

## 需要手动做

1. 创建 GitHub Release v1.0.5；
2. 上传 ZIP、SHA256.txt，粘贴 GITHUB_RELEASE_v1.0.5.md 内容；
3. 蓝奏云链接/密码已填入发布材料，上传后确认可访问；
4. 确认 README.md、README_snapshot.md、RELEASE_NOTES.md 中的蓝奏云链接和密码与本次发布一致；
5. 确认根目录 update.json 已切换为 v1.0.5；
6. 提交并推送源码、README、RELEASE_NOTES、update.json；
7. 等 Cloudflare Worker 缓存过期（约 5 分钟），验证 /update.json 返回 v1.0.5；
8. 用旧版本启动器测试更新通知与手动下载入口。

## 注意

- 根目录 update.json 现为 v1.0.5；GitHub Release ZIP 已确认存在；
- 蓝奏云链接/密码已填入 README、Release 文案和 update 草稿；
- update.v1.0.5.json 只是草稿，替换根目录 update.json 后再提交。
