# Cloudflare 通知代理（仅更新通知，不代理下载）

目标：当用户连不上 GitHub 时，仍然能通过 Cloudflare 拿到"有没有新版本 / 更新内容 / 蓝奏云入口"。

下载通道保持不变：

- GitHub 下载：`update.json` 里的 `download_url` 指向 GitHub Release ZIP；
- 蓝奏云下载：`update.json` 里的 `lanzou_url` / `lanzou_password`；
- 自动下载仍从 GitHub 取 ZIP；Cloudflare 只负责更新信息，不托管、不转发 ZIP。

## 需要部署什么

只需要一个 Worker，提供：

```text
https://dl.840746612.xyz/update.json
或
https://840746612.xyz/petitplanet/update.json
```

Worker 从 GitHub raw 读取仓库根目录 `update.json`，再从 GitHub README 提取蓝奏云链接和密码，合并进返回的 JSON；不修改 `download_url`，不处理 ZIP 请求。

README 取值顺序：

1. `README.md`（GitHub 仓库首页显示的 README）；
2. 如果 `README.md` 没有蓝奏云信息，再读 `README_snapshot.md`。

因此以后升级版本时：

- **不需要再改/重新部署 Cloudflare**；
- 只在 GitHub 更新 `update.json`（version / summary / download_url / html_url）和 README 的蓝奏云链接、密码；
- push 后等 Worker 缓存过期（约 5 分钟）；
- 旧版 1.0.3 会继续通过同一个 Cloudflare 地址收到 1.0.4 的更新信息，并从 README 拿到新的蓝奏云链接。

`update.json` 里的 `lanzou_url` / `lanzou_password` 现在只是 README 缺失时的兜底；将来可以留空或保留旧值，Worker 会用 README 覆盖。`cloudflare/petitplanet/update.json` 也不再需要为 Worker 单独维护。

## 第 1 步：准备根目录 update.json

1. 根目录 `update.json` 已设为 v1.0.4；
2. `download_url` 是 GitHub Release ZIP；
3. 把 v1.0.4 蓝奏云链接和密码放进 `README.md`（或当前的 `README_snapshot.md`）；
4. commit + push 到 `main`。Worker 会读取 update.json 和 README，并合并 Lanzou 字段。

`cloudflare/petitplanet/update.json` 是同样内容，可供将来用静态托管/R2 只托管清单时使用；现在 Worker 方案不需要上传它。

## 第 2 步：创建 Worker

1. Cloudflare → Workers & Pages → Create → Create Worker；
2. 名称 `petitplanet-mirror`；
3. Deploy；
4. Edit code，粘贴 `cloudflare/worker.js`；
5. Deploy。

## 第 3 步：绑定地址

推荐绑定子域名：

1. Worker → Settings → Domains & Routes → Add → Custom Domain；
2. 填 `dl.840746612.xyz`；
3. 等状态 Active；
4. 测试 `https://dl.840746612.xyz/update.json`。

也可以用根域名路由：

- Worker → Settings → Triggers → Routes → Add route；
- 路由 `840746612.xyz/petitplanet/*`；
- 如果提示 DNS 记录不存在，给 `@` 添加一条已代理的占位 A 记录（例如 `192.0.2.1`，橙色云）。

## 第 4 步：验证

```powershell
Invoke-WebRequest https://dl.840746612.xyz/update.json -UseBasicParsing
```

应返回 JSON，`version` 为 `v1.0.4`，`download_url` 是 GitHub Release ZIP。

不需要测试 Cloudflare ZIP 地址；Cloudflare 不提供 ZIP。

## 启动器检查顺序

1. `PP_UPDATE_MANIFEST_URL` 自定义测试覆盖；
2. `https://840746612.xyz/petitplanet/update.json`；
3. `https://dl.840746612.xyz/update.json`；
4. jsDelivr；
5. Fastly；
6. GitHub raw；
7. 以上清单全部不可用时，回退 GitHub Release API / Atom。

注意：Cloudflare 清单现在是首选通知源，GitHub API/Atom 是回退。因此发布前不要把根目录 `update.json` 提前改成未发布版本，否则用户会先看到更新通知，但 GitHub ZIP 尚无对应文件。

## 上线清单

- [ ] `update.json` version=1.0.4；
- [ ] `download_url` 指向 GitHub v1.0.4 ZIP；
- [ ] README 中有当前版本的蓝奏云链接和密码；
- [ ] Worker 返回 JSON 200；
- [ ] GitHub ZIP 实际存在；
- [ ] 用 v1.0.2 启动器测试：能收到通知；能打开 GitHub / 蓝奏云手动下载；
- [ ] 在 GitHub 不可达但 Cloudflare 可达的网络中测试：仍能收到通知。

Cloudflare 只做通知，不改变 GitHub 和蓝奏云两个下载入口。
