# 星布谷地资源地图 · 快照版

<div align="center">

[![Release](https://img.shields.io/github/v/release/WeskNissenFOX/petitplanet-resource-map?style=flat-square&label=Release)](https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest)
[![License](https://img.shields.io/badge/License-PolyForm%20Noncommercial%201.0.0-2f6f4e?style=flat-square)](https://github.com/WeskNissenFOX/petitplanet-resource-map/blob/main/LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/WeskNissenFOX/petitplanet-resource-map/total?style=flat-square&label=Downloads)](https://github.com/WeskNissenFOX/petitplanet-resource-map/releases)

</div>

一个本地运行的星布谷地资源地图：通过 Windows PSS 外部快照读取当前游戏世界，在浏览器里查看地形、3D 模型、植被、矿石、建筑、家具、玩家和其他实体。**不注入 DLL、不写游戏内存、不修改游戏文件。**

本项目为独立工具，与游戏官方无关联。

> **关于实时版**：另有实时监控版本，不需要手动抓取快照，而是随游戏帧实时更新；采用更直接的注入 / 内存读取方式，可能严重违反游戏用户条例；目前暂不提供，是否发布及发布时间仍在评估中。本仓库和 Release 目前只提供外部 PSS 手动快照版。

> **免费、源码公开与赞助声明**：本工具免费发布，源码公开，为独立非商业项目；不销售软件或服务，所有功能免费开放。欢迎自愿赞助支持项目维护：[爱发电](https://afdian.com/a/WNF074)。赞助不意味着购买软件或服务，不提供付费内容、优先支持或商业授权，也不影响下载、功能与更新。禁止任何形式的付费售卖或商业分发。

> **开发中声明**：本软件仍在持续完善中，可能存在任何形式的 Bug、卡顿或数据识别错误；欢迎反馈或提交问题，敬请谅解。

## 核心功能

- **图鉴解锁通告**：每次单次/持续抓取刷新后，右下角会重新生成“图鉴未解锁 / 幻彩生物”通告列表；点击条目可定位到对应生物，支持“全部折叠”；图鉴未解锁的昆虫与海滩生物在地图上带红色描边。
- **生物详情与星级**：鼠标悬停或点击生物，可查看名称、品质、是否图鉴未收集、是否幻彩，以及 1–3 星个体星级；幻彩生物使用 3 星大小并带彩色光效。
- 外部 PSS 只读快照抓取，不注入 DLL、不写游戏内存；
- 自动识别当前 PID / UID，自动发现当前星球并重建地形；
- 支持前往其他玩家星球后重新抓取重建；
- 停止服务会清空全部抓取缓存。

## 下载

- [GitHub Releases（推荐，含源码与 SHA256）](https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest)
- 蓝奏云备用下载：[https://wwapd.lanzn.com/it0pq4k3kkpi](https://wwapd.lanzn.com/it0pq4k3kkpi)（提取码：`dbuq`）

蓝奏云文件与 GitHub Release ZIP 相同，SHA256 应为：

```text
BE9A5F71B888C772F7D6CDD1651C6E08F15EEB5E9098DF0B9599D70D72C970E0
```

如哈希不一致，请以 GitHub Release 为准。

## 界面预览

![软件启动器](docs/screenshots/launcher.png)

![资源地图全貌](docs/screenshots/map-overview.webp)

![资源与矿物显示](docs/screenshots/map-resources.webp)

## 运行环境

- Windows 10/11 64 位（PSS 和进程读取是 Windows 能力）
- **发布包已内置 Python 3.14 运行时、numpy 和 Pillow**，新机器不需要安装 Python 或 pip 依赖
- 游戏已经在世界中运行，且当前账号已进入岛屿

## 启动

1. 解压本目录；
2. 双击 **`星布谷地资源地图.exe`**；
3. 软件启动后会自动启动本地服务并弹出使用公告；
4. 关闭公告后，点击“打开资源地图”在浏览器中打开；
5. 点击 **单次抓取** 获取当前地图；也可以使用 **持续抓取**。

软件启动时会显示使用公告；主界面中的“使用公告”会在软件内直接弹出，不会跳转浏览器。关闭软件窗口或点击“停止服务”会退出后台服务。

软件版解压后不需要执行 `pip install`；从源码运行时使用项目根目录的 `requirements.txt` 安装依赖，再执行 `python snapshot_server.py`。

源码构建发布包时使用 `python build_snapshot_release.py`；默认使用当前 Python 的安装目录作为内置运行时来源，也可以用环境变量 `PP_BUILD_PYTHON` 指定一个已安装 `numpy` / `Pillow` 的 Python 目录。

首次打开时页面是空的：发布包**不携带作者的地形、实体或快照缓存**，每个人的星球地图不同，必须先抓取一次当前账号所在的世界。

支持前往其他玩家的星球：进入对方星球后重新点击“单次抓取”，会自动识别当前世界并重建该星球的地形与资源；返回自己的星球后再次抓取即可恢复。

首次抓取会自动完成：

- 自动查找 `PetitPlanet.exe` 的 PID（不需要手动填 PID）；
- 自动扫描当前世界的 `PlayerSyncData`，根据本地相机位置识别当前玩家并取得 UID；
- 自动发现当前世界，不需要预先准备 `state/config.json` 或 `state/discovery.json`；
- 如果当前世界是多玩家地图，仍会优先选择离本地相机最近的玩家。“自动识别失败”时可设置环境变量 `PP_PLAYER_UID=你的UID` 后重新启动。

第一次抓取或切换地图后需要重建地形，可能比之后慢几秒；后续抓取复用当前地形缓存。

## 图鉴提示与生物星级

- 每次单次/持续抓取刷新后，右下角会重新生成“图鉴未解锁 / 幻彩生物”通告列表；点击条目可定位到对应生物，并支持“全部折叠”。
- 该通告针对昆虫与海滩生物：图鉴未解锁的显示“图鉴未解锁”，幻彩显示“幻彩生物”，两者都有显示“未解锁 · 幻彩”；地图上对应生物带红色描边。
- 鼠标悬停或点击生物可查看信息卡：名称、品质和个体星级（1–3 星）；幻彩生物使用 3 星大小并带彩色光效。
- 个体星级按当前实体模型大小判断：`size_scale=1` 为 1 星，`50` 为 2 星，`99` 为 3 星；鱼影等没有该字段时显示“未知”，不使用图鉴最高星级代替个体星级。
- 图鉴是否未收集和最高星级来自图鉴进度，只用于“图鉴未解锁 / 已解锁”判断，不用于个体星级。

## 停止服务

- 页面右上角有 **停止服务** 按钮：点击并确认后，本地 Python 后台服务会真正退出，不必手动结束进程；
- **每次停止服务都会清空全部抓取缓存**（地形网格、地形图片、实体、UID、发现/指针、图鉴与抓取记录），只保留通用名称表和品质表；下次打开需要重新“单次抓取”；
- 停止后页面会显示“服务已停止”，可以关闭浏览器；
- 只关闭浏览器标签页**不会**停止本地服务；此时可以在软件主界面点击“停止服务”或退出软件；
- 停止后重新双击 `星布谷地资源地图.exe` 即可再次启动。

## 源码仓库与发布包

源码仓库只包含代码、启动器源码和文档，不包含 `runtime/`、`icons/`、`map-assets/`；完整运行资产在 GitHub Release 的 ZIP 中。

从源码构建发布包时，需要先把 Release ZIP 中的 `runtime/`、`icons/`、`map-assets/` 放到项目根目录，再执行 `dotnet build launcher/ResourceMapLauncher.csproj -c Release` 和 `python build_snapshot_release.py`。

## 隐私与数据

- 发布包不包含作者的地形、实时实体、玩家身份或旧会话缓存；每个账号第一次抓取会重建自己的星球地图；
- 不包含 `state/config.json`、`state/discovery.json`、`state/pointers.json`、`state/terrain_identity.json`、`state/codex_objects.json`、`state/live-timeline.jsonl`；
- 图鉴收集进度 `state/star_map.json` 发布时为空白，不携带原账号进度；
- 本程序不联网、不发送遥测；
- 运行后你自己抓取的数据只保存在本机 `state/` 中。如果你在多人地图抓取，抓到的快照会包含当前地图里的其他玩家信息；分享截图或快照前请自行检查；
- 可设置 `PP_PRIVACY=1` 启动快照服务，使抓取结果默认脱敏（玩家名/UID 隐藏、GUID 重新编号）；本发布包没有预设这个变量。

## 已知限制与风险

- 抓取依赖游戏当前版本的内存布局；游戏更新后对象布局或偏移变化会导致抓取失败；
- PSS 快照可能造成短暂卡顿（单次通常约 1–4 秒），自动抓取会周期性地产生卡顿；
- 只能看到当前已加载场景，室内、未加载区域和服务器隐藏状态不可见；
- 需要足够的进程权限；权限不足、游戏未处于世界中、反作弊或系统策略收紧时会失败；
- 读取游戏进程可能不符合游戏的服务条款，存在账号风险；请自行评估并仅在本机使用。

## 常见问题

### 这是官方工具吗？
不是。本项目是独立工具，与游戏官方无关联，未获得官方认可或赞助。

### 为什么第一次打开地图是空的？
发布包不包含任何人的地形、实体、UID 或抓取缓存；第一次必须点击“单次抓取”，工具会自动识别 PID / UID 并发现当前星球。

### 为什么停止服务后还要重新抓取？
停止服务会清空本机全部抓取缓存（地形、实体、UID、图鉴进度、抓取记录等），下次打开需要重新抓取。

### 支持其他玩家的星球吗？
支持。进入对方星球后重新点击“单次抓取”，工具会识别当前世界并重建该星球的地图。

### 为什么有些生物显示“图鉴未收集”或“未知星级”？
图鉴未收集/最高星级来自图鉴进度；鱼影等没有 `size_scale` 的实体不显示个体星级。个体星级按实体模型大小判断，不使用图鉴最高星级代替。

### 实时版会发布吗？
目前暂不提供，是否发布及发布时间仍在评估中；实时版不需要手动抓取快照，而是随游戏帧实时更新。当前仓库和 Release 只发布外部 PSS 手动快照版。

### 需要安装 Python 或手动配置 UID 吗？
不需要。软件版内置运行时；UID 会在首次抓取时自动识别，一般不需要手动配置。

## 版本策略

- 当前版本为 `v1.0.0`，后续版本通过 GitHub Releases 发布；
- 软件不自动更新，需要重新下载对应 ZIP；
- 版本号变更时会同步更新 `README.md`、`RELEASE_NOTES.md` 和 Release 附件。

## 反馈与贡献

- 问题反馈请使用 [GitHub Issues](https://github.com/WeskNissenFOX/petitplanet-resource-map/issues)；
- 提交问题时不要附带个人 UID、昵称、其他玩家信息、完整抓取数据或未脱敏截图；
- 欢迎提交 Bug、兼容性问题和文档修正。

## 素材与许可

- 本项目为非官方独立工具，与游戏官方无关联；游戏图标、地形、地图布局和实体数据归游戏及其权利人所有。
- 代码采用 PolyForm Noncommercial License 1.0.0（非商业源码公开许可），详见 `LICENSE` 和 `THIRD_PARTY_NOTICES.md`。

## 文件说明

| 文件 | 作用 |
| --- | --- |
| `snapshot_server.py` | 本地 HTTP 服务（只绑定 127.0.0.1） |
| `snapshot_view.html` | 地图页面 |
| `snapshot_collect.py` | 单次外部 PSS 快照采集入口 |
| `snapshot.py` | PSS 快照/进程读取封装 |
| `live_collector.py` | 实体/玩家/地形读取逻辑（快照模式下注入 PSS reader） |
| `world_ops.py` | 首次发现世界、自动识别 UID、切换地图重新发现 |
| `runtime_reader.py` / `decode_metadata.py` / `entity_extract.py` | IL2CPP 类型与字段读取 |
| `codex_collector.py` | 图鉴星级读取 |
| `build_terrain_height.py` | TGrid 地形重建 |
| `map-assets/` | 3D 模型、命中蒙版、Three.js |
| `icons/` | 低清图标资源与清单 |
| `state/` | 发布时只有通用品质数据和空图鉴；地形、实体和身份缓存会在本机抓取后生成 |

## 清除本地缓存

如需重置本机身份和缓存：

```powershell
Remove-Item state\config.json, state\discovery.json, state\pointers.json, state\terrain_identity.json, state\codex_objects.json, state\live-timeline.jsonl -ErrorAction SilentlyContinue
```

删除后下一次抓取会重新自动扫描 PID/UID 并重建世界和地形。
