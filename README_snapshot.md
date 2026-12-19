# 星布谷地资源地图 · 快照版 v1.0.4

<div align="center">

[![Release](https://img.shields.io/github/v/release/WeskNissenFOX/petitplanet-resource-map?style=flat-square&label=Release)](https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest)
[![License](https://img.shields.io/github/license/WeskNissenFOX/petitplanet-resource-map?style=flat-square&label=License)](https://github.com/WeskNissenFOX/petitplanet-resource-map/blob/main/LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/WeskNissenFOX/petitplanet-resource-map/total?style=flat-square&label=Downloads)](https://github.com/WeskNissenFOX/petitplanet-resource-map/releases)

</div>

一个本地运行的星布谷地资源地图：通过 Windows PSS 外部快照读取当前游戏世界，在浏览器里查看地形、3D 模型、植被、矿石、建筑、家具、玩家和其他实体。**不注入 DLL、不写游戏内存、不修改游戏文件。**

本项目为独立工具，与游戏官方无关联。

> **免费、源码公开与赞助声明**：本工具免费发布，源码公开，为独立非商业项目；不销售软件或服务，所有功能免费开放。欢迎自愿赞助支持项目维护：[爱发电](https://afdian.com/a/WNF074)。赞助不意味着购买软件或服务，不提供付费内容、优先支持或商业授权，也不影响下载、功能与更新。禁止任何形式的付费售卖或商业分发。

> **开发中声明**：本软件仍在持续完善中，可能存在任何形式的 Bug、卡顿或数据识别错误；欢迎反馈或提交问题，敬请谅解。

## 版本更新

### v1.0.4（当前版本）

- 新增鱼类真实图标与鱼影显示：鱼影按对应鱼种图标绘制，带鱼种名称、个体星级、品质与炫彩描边；
- 生物筛选计数改为按鱼影组计算：同一鱼影组内的多个实体只计 1 个；
- 鱼类纳入生物详情、筛选、图例与右下角“未解锁 / 幻彩”提示；
- 图例支持一键显示/隐藏滑块；指南针下增加“点击指南针内坐标锁定视角”提示；
- 其他界面与稳定性优化。

完整版本历史见 [GitHub Releases](https://github.com/WeskNissenFOX/petitplanet-resource-map/releases)。

## 核心功能

- **鱼类与鱼影**：地图按鱼种显示真实图标，显示鱼种名称、个体星级、品质与炫彩状态；鱼影组计数按组计算。
- **图鉴解锁通告**：每次单次/持续抓取刷新后，右下角会重新生成“图鉴未解锁 / 幻彩生物”通告列表；点击条目可定位到对应生物，支持“全部折叠”。
- **生物详情与星级**：鼠标悬停或点击生物，可查看名称、品质、是否图鉴未收集、是否幻彩，以及 1–3 星个体星级；幻彩生物使用 3 星大小并带彩色光效。
- 外部 PSS 只读快照抓取，不注入 DLL、不写游戏内存；
- 支持前往其他玩家星球后重新抓取重建；
- 支持星海旅行小岛（Islet）小地图抓取。

## 下载

- [GitHub Releases（推荐，含源码与校验值）](https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest)
- 蓝奏云备用下载：https://wwapd.lanzn.com/ikdVf4k93x6b 密码：hmbh

蓝奏云文件与 GitHub Release ZIP 相同；SHA256 请以 GitHub Release 说明和 Release 附件中的 `SHA256.txt` 为准。如不一致，请使用 GitHub Release。

## 界面预览

![软件启动器](docs/screenshots/launcher.png)

![资源地图全貌](docs/screenshots/map-overview.webp)

![资源与矿物显示](docs/screenshots/map-resources.webp)

## 运行环境

- Windows 10/11 64 位；
- 发布包已内置 Python 运行时和所需依赖，新机器不需要安装 Python 或 pip 依赖；
- 游戏已经在世界中运行，且当前账号已进入岛屿；
- 如果游戏以管理员身份运行，本软件也需要以管理员身份运行。

## 启动

1. 解压下载的压缩包；
2. 双击 **`星布谷地资源地图.exe`**；
3. 软件启动后会自动启动本地服务并弹出使用公告；
4. 关闭公告后，点击“打开资源地图”在浏览器中打开；
5. 点击 **单次抓取** 获取当前地图；也可以使用 **持续抓取**。

首次打开时页面是空的：发布包不携带作者的地形、实体或快照缓存，每个人的星球地图不同，必须先抓取一次当前账号所在的世界。

进入其他玩家星球或星海旅行小岛后重新点击“单次抓取”，会自动识别当前世界并重建地形与资源；返回自己的星球后再次抓取即可恢复。

## 生物筛选

- 页面右侧独立的 **生物** 卡片支持类型、星级、品质和只看未解锁筛选。
- 类型：昆虫、鱼影、海滩生物，可多选；默认全选。
- 星级：全部、1 星、2 星、3 星、炫彩，单选。
- 品质：全部、白、紫、金，单选；鱼影不参与品质筛选，炫彩不使用白/紫/金品质筛选。
- 只看未解锁：只显示图鉴未解锁的生物；开启时暂时忽略类型/星级/品质筛选，其他图例类别不受影响。
- 图例与生物筛选各自支持重置和显示/隐藏。

## 图鉴提示与生物星级

- 右下角提示和图例支持显示/隐藏。
- 个体星级根据实体模型大小判断；缺少对应数据时不显示个体星级。
- 图鉴是否未收集和最高星级来自图鉴进度，不用于替代个体星级。

## 停止服务

- 页面右上角 **停止服务** 可以退出本地后台服务；
- 停止服务会清空当前地图会话缓存，图鉴与菜谱长期进度保留，可在对应窗口手动清除；
- 只关闭浏览器标签页不会停止本地服务；
- 重新双击 `星布谷地资源地图.exe` 即可再次启动。

## 隐私与数据

- 发布包不包含作者的地形、实体、玩家身份或旧会话缓存；
- 地图抓取服务只监听 `127.0.0.1`，不上传本地抓取数据，不发送遥测；
- 运行后抓取到的数据只保存在本机；
- 多人地图抓取结果可能包含其他玩家信息，分享截图或快照前请自行检查。

## 已知限制与风险

- 抓取依赖游戏当前版本的数据结构；游戏更新后可能导致抓取失败；
- PSS 快照可能造成短暂卡顿（单次通常约 1–4 秒）；
- 只能看到当前已加载场景，室内、未加载区域和服务器隐藏状态不可见；
- 需要足够的进程权限；权限不足、游戏未处于世界中或系统策略收紧时会失败；
- 请自行评估使用本工具可能带来的账号风险，并仅在本机使用。

## 常见问题

### 这是官方工具吗？

不是。本项目是独立工具，与游戏官方无关联，未获得官方认可或赞助。

### 为什么第一次打开地图是空的？

发布包不包含任何人的地形、实体、UID 或抓取缓存；第一次必须点击“单次抓取”，工具会自动识别当前玩家和世界。

### 为什么停止服务后还要重新抓取？

停止服务会清空地图会话缓存；图鉴与菜谱长期进度保留。下次打开需要重新抓取地图。

### 支持其他玩家的星球吗？

支持。进入对方星球后重新点击“单次抓取”，工具会识别当前世界并重建该星球的地图。

### 为什么有些生物不显示星级？

个体星级根据实体模型大小判断；缺少对应数据的生物不显示个体星级。

### 需要安装 Python 或手动配置 UID 吗？

不需要。软件版内置运行时；UID 会在首次抓取时自动识别。

## 版本策略

- 当前版本为 `v1.0.4`，后续版本通过 GitHub Releases 发布；
- 启动器会检查更新并在发现新版本时提示下载；
- 版本更新时会在 GitHub Release 提供完整说明和校验值。

## 反馈与贡献

- 问题反馈请使用 [GitHub Issues](https://github.com/WeskNissenFOX/petitplanet-resource-map/issues)；
- 交流 QQ 群：`643227695`（仅交流；问题反馈优先 GitHub Issues）；
- 提交问题时不要附带个人 UID、昵称、其他玩家信息、完整抓取数据或未脱敏截图；
- 欢迎提交 Bug、兼容性问题和文档修正。

## 素材与许可

- 本项目为非官方独立工具，与游戏官方无关联；游戏图标、地形、地图布局和实体数据归游戏及其权利人所有；
- 代码采用 PolyForm Noncommercial License 1.0.0（非商业源码公开许可），详见 `LICENSE` 和 `THIRD_PARTY_NOTICES.md`。
