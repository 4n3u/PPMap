# 星布谷地资源地图 · 快照版 v1.0.4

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

## 版本更新

### v1.0.4（当前版本）

- 新增鱼类真实图标与鱼影显示：鱼影按对应鱼种图标绘制，带鱼种名称、个体星级、品质与炫彩描边；
- 生物筛选计数改为按鱼影组计算：同一鱼影组内的多个实体只计 1 个，避免鱼群数量虚高；
- 鱼类纳入生物详情、筛选、图例与右下角“未解锁 / 幻彩”提示；
- 图例支持一键显示/隐藏滑块；指南针下增加“点击指南针内坐标锁定视角”提示；
- 工具箱 AutoFish 仅保留“自动钓鱼”入口，点击打开外部 GitHub 项目页；不再内置或分发 AutoFish 源码与可执行文件；
- 1450/1455 及权限、进程内存、worker 超时、PSS 释放等错误增加详细资源日志与 worker 阶段记录；
- 继续采用外部 PSS 只读快照，不引入直读、注入、桥接或其它读取后端。

### v1.0.3

- 新增启动器云更新检查：启动时及工具箱手动检查 GitHub Releases；发现新版本时展示最多 10 行更新摘要；保留 GitHub、蓝奏云两个手动下载入口，并提供自动下载安装；
- 新增星海旅行小岛（Islet）地图抓取：支持 64×64 等小地图 TGrid，按 TGrid 的本地到世界原点把地形放到正确的地图位置；
- 每个小岛的 TGrid 内容、位置和资源独立识别；切换小岛/主星球后重新抓取即可重建当前地图；
- 修复星海旅行“旅行漂流星/星屿露珠（大）”被归为设施而无法在收集物中显示的问题；紫色旅行漂流星现在按收集物显示并带品质信息；
- 补全“胡途指路牌”“岛屿宝箱”“珍稀岛屿宝箱”的名称与图标；指路牌使用专用路牌图标，宝箱继续使用原生宝箱图标；
- 为胡途指路牌和岛屿宝箱建立低多边形 3D 模型：胡萝卜形指示牌、三片绿叶和金色发条钥匙；木质宝箱、兔形顶徽、锁扣、侧把手和铰链；珍稀宝箱使用同类模型；模型整体放大 20%，并按地图朝向旋转 180°；
- 原生图标请求失败时自动重试，避免昆虫等实体在首次请求失败后长期退化成默认图标；
- 修复星海小岛夹缝/悬崖地形被四角最高值填成实心、玩家显示在顶上的问题：小地图改用四角高度中位数，并把格心原点按 origin+0.5 取整（如 383.5→384、415.5→416），避免半格偏移让树/栅栏悬浮；主地图 832×416 行为保持不变；
- 停止抓取时仍不引入 TTL；图鉴、菜谱长期缓存保留。

### v1.0.2

- 持续抓取在游戏进程启动后的前 30 秒自动等待，避免在游戏加载/初始网络同步阶段执行 PSS 快照；游戏先启动再开服务时不受影响；
- 修复鱼缸/生态缸/海鲜桶/昆虫桶/鱼篓内展示的生物被当成野外生物并进入“图鉴未解锁”提示的问题；容器内生物不再显示为野生实体，容器本身显示正确名称；
- 地形变更改为按原始地形数据内容哈希检测：有效的地形编辑或换图会重建，仅对象地址变化不会误触发重建；地形构建临时文件成功后自动删除；
- 地形重建前提前释放 PSS 克隆，避免 16 GB 机器上克隆与地形图像重建的内存峰值重叠；
- 菜谱资料扩充到 157 道，包含材料与紫/金品质要求、厨具、体力、风味、口味、难度和描述，新增难度筛选；
- 图鉴 317 条补齐出没地、星系/地区、季节、时间、天气等刷新条件；
- 新增图鉴、菜谱“清除缓存”按钮；图鉴星级与菜谱已学改为长期缓存，停止服务/退出软件保留，抓取时只增不减；
- 工具箱加入图鉴、菜谱、星光小站快捷入口，改为 4×2 槽位并保留一个占位位置；
- 修复 PSS 空壳进程残留、抓取时地图缩放/筛选重置、自动抓取后地形未刷新、图鉴解锁状态偶发回退、生物图标随视角被地形遮挡等问题；
- 矿物、礁石使用静态坐标缓存，海草不再进入地图；抓取失败退避，避免 1450/1455 连续重试；
- 持续抓取/快捷键抓取也会刷新图鉴星级与地形元数据，同时保持当前视角和筛选。

### v1.0.1

本版集中处理了反馈较多的问题，并优化了地图性能与筛选方式：

- 去掉写死的游戏路径，自动定位 `global-metadata.dat`；
- 首次抓取增加结构自检，异常实体不再导致整页空白；
- 修复中心广场下沉、菌类显示、图鉴解锁和部分生物品质错误；
- 地形改为 WebGL 缓存渲染，3D 实例按变化更新，旋转/平移/缩放不再重画整张地图；
- 新增独立“生物”筛选卡片，支持类型、星级、品质和只看未解锁；
- 修复 WebGL 地形的南北悬崖穿模和瀑布闪烁；
- 新增“打开日志”，完善游戏进程身份校验和本地服务安全防护。

完整变更见 [RELEASE_NOTES.md](RELEASE_NOTES.md)。

### v1.0.0

首次发布的快照版。由于存在写死游戏路径、部分地形广场沉降、菌类显示等问题，建议使用后续版本。

## 核心功能

- **图鉴解锁通告**：每次单次/持续抓取刷新后，右下角会重新生成“图鉴未解锁 / 幻彩生物”通告列表；点击条目可定位到对应生物，支持“全部折叠”；图鉴未解锁的昆虫与海滩生物在地图上带红色描边。
- **生物详情与星级**：鼠标悬停或点击生物，可查看名称、品质、是否图鉴未收集、是否幻彩，以及 1–3 星个体星级；幻彩生物使用 3 星大小并带彩色光效。
- 外部 PSS 只读快照抓取，不注入 DLL、不写游戏内存；抓取前校验游戏进程的完整映像路径与创建时间，再自动识别 UID、发现当前星球并重建地形；
- 支持前往其他玩家星球后重新抓取重建；
- 支持星海旅行小岛（Islet）小地图抓取：按小岛 TGrid 的原点单独重建地形与资源；
- 停止服务会清空地图、实体、地形、UID、发现/指针等会话缓存；图鉴与菜谱长期进度保留，可在对应窗口手动清除；结构诊断文件保留。

## 性能设计

- 地形在抓取后构建为独立的 WebGL 缓存层；旋转、平移、缩放只更新相机，不再每帧重画数万个地形格。
- 3D 模型实例只在实体数据变化时更新矩阵/颜色；单纯改变视角不重复上传。
- 地名/模型映射等每帧查询做了缓存；浏览器不支持 WebGL 时会自动回退到原 Canvas 2D 地形渲染。
- 地图界面仍使用同一套 2D 图标、问号/图鉴品质样式、标签、提示和命中检测。

## 下载

- [GitHub Releases（推荐，含源码与校验值）](https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest)
- 蓝奏云备用下载：https://wwapd.lanzn.com/ikdVf4k93x6b 密码：hmbh

蓝奏云文件与 GitHub Release ZIP 相同；SHA256 请以 GitHub Release 说明和 Release 附件中的 `SHA256.txt` 为准。如不一致，请使用 GitHub Release。

## 界面预览

![软件启动器](docs/screenshots/launcher.png)

![资源地图全貌](docs/screenshots/map-overview.webp)

![资源与矿物显示](docs/screenshots/map-resources.webp)

## 运行环境

- Windows 10/11 64 位（PSS 和进程读取是 Windows 能力）
- **发布包已内置 Python 3.14 运行时、numpy 和 Pillow**，新机器不需要安装 Python 或 pip 依赖
- 游戏已经在世界中运行，且当前账号已进入岛屿

路径与管理权限说明：

- 不需要修改 `decode_metadata.py` 里的游戏路径。软件会从运行中的游戏模块和进程自动定位 `global-metadata.dat`；
- 如果自动定位失败，可设置环境变量 `PP_GAME_DIR` 指向 `PetitPlanet.exe` 所在目录，或设置 `PP_GLOBAL_METADATA` 指向 `global-metadata.dat`；
- 如果游戏以管理员身份运行，本软件也需要以管理员身份运行，否则读取游戏进程会被系统拒绝。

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

- 自动校验并查找 `PetitPlanet.exe` 进程（PID + 完整映像路径 + 创建时间，不需要手动填 PID）；
- 自动扫描当前世界的 `PlayerSyncData`，根据本地相机位置识别当前玩家并取得 UID；
- 自动发现当前世界，不需要预先准备 `state/config.json` 或 `state/discovery.json`；
- 如果当前世界是多玩家地图，仍会优先选择离本地相机最近的玩家。“自动识别失败”时可设置环境变量 `PP_PLAYER_UID=你的UID` 后重新启动。

第一次抓取或切换地图后需要重建地形，可能比之后慢几秒；后续抓取复用当前地形缓存。

## 生物筛选

- 页面顶部的“全部生物类型 / 全部品质”下拉框已移除，改为右侧独立的 **生物** 卡片，交互方式与图例一致。
- 类型：昆虫、鱼影、海滩生物，可多选；默认全选。
- 星级：全部、1 星、2 星、3 星、炫彩，单选。
- 品质：全部、白、紫、金，单选；鱼影不参与品质筛选，炫彩不使用白/紫/金品质筛选（此时品质选项禁用）。
- 只看未解锁：只显示图鉴未解锁的生物；开启时暂时忽略类型/星级/品质筛选，其他图例类别不受影响。
- 图例中不再重复出现昆虫、鱼影、海滩生物及其子类；图例“重置”和生物“重置”分别只重置各自筛选。

## 图鉴提示与生物星级

- 每次单次/持续抓取刷新后，右下角会重新生成“图鉴未解锁 / 幻彩生物”通告列表；点击条目可定位到对应生物，并支持“全部折叠”。
- 该通告针对昆虫与海滩生物：图鉴未解锁的显示“图鉴未解锁”，幻彩显示“幻彩生物”，两者都有显示“未解锁 · 幻彩”；地图上对应生物带红色描边。
- 鼠标悬停或点击生物可查看信息卡：名称、品质和个体星级（1–3 星）；幻彩生物使用 3 星大小并带彩色光效。
- 个体星级按当前实体模型大小判断：`size_scale=1` 为 1 星，`50` 为 2 星，`99` 为 3 星；鱼影等没有该字段时显示“未知”，不使用图鉴最高星级代替个体星级。
- 图鉴是否未收集和最高星级来自图鉴进度，只用于“图鉴未解锁 / 已解锁”判断，不用于个体星级。

## 日志与诊断

- 主界面底部提供“打开日志”，直接打开 `state/launcher.log`；
- 日志只记录阶段摘要、错误、路径/类型自检和抓取/地形/图鉴状态，不记录逐帧实体移动等噪声；
- 日志文件超过约 2 MB 时会自动只保留最近 3000 行；
- 浏览器关闭或刷新时产生的 ConnectionResetError 不再作为异常堆栈写入日志；
- 结构报告见 `state/schema-audit.json`、`state/schema-types.json` 和 `state/capture-analysis.json`；
- 抓取失败时会记录失败阶段，例如 `stage=capture` 或 `stage=audit`，便于定位是 PSS 读取还是结构自检的问题；
- 每次地图/图鉴/菜谱抓取都会在 `state/capture-resources.jsonl` 记录抓取前后的系统提交额度、物理内存、内核池、进程/线程/句柄数、系统盘剩余空间、游戏进程内存计数、触发来源、耗时、错误码和 worker 阶段；该文件只记录计数和错误上下文，不读取游戏内存内容；
- 1450 / 1455、权限不足、进程内存分配失败、PSS 释放失败等错误会同时写入 `state/capture-failures.jsonl`，包含 `error_code`、`error_category`、worker traceback、worker 的标准输出/错误、PSS 阶段、系统与游戏内存计数；错误分类不会再把所有带 `PssCaptureSnapshot` 字样的错误一律当作页面文件不足；
- 发生 1450/1455 时，日志仍会记录当次系统提交 Limit/Avail、物理内存、PetitPlanet 进程数和游戏 PrivateUsage；这些是系统级计数，也会受其它程序影响。

- 生物品质优先按 `config_id` 的官方品质表判断，再回退中文名称匹配；用于避免同名/简繁/别名导致品质显示错误。

## 首次抓取自检

首次抓取，或检测到游戏的 `global-metadata.dat` 发生变化时，软件会先执行一次完整结构自检：

- 核对关键 IL2CPP 类型索引是否仍指向预期类；
- 对全部元数据类型做全量解码和摘要统计；
- 对本次抓取的所有实体做字段统计，记录缺失字段、未知字段和异常值；
- 丢弃坐标无效的实体，并把非有限数转为 `null`，避免浏览器 `JSON.parse` 失败导致整张地图空白；
- 将报告写入 `state/schema-audit.json`、`state/schema-types.json` 和 `state/capture-analysis.json`。

如果关键类型不匹配，会直接报错停止抓取，而不是用错位字段继续渲染。

## 停止服务

- 页面右上角有 **停止服务** 按钮：点击并确认后，本地 Python 后台服务会真正退出，不必手动结束进程；
- **停止服务会清空地图会话缓存**（地形网格、地形图片、实体、UID、发现/指针等），保留图鉴与菜谱长期进度以及通用名称表、品质表和结构诊断报告（`schema-audit.json`、`schema-types.json`、`capture-analysis.json`）；下次打开需重新“单次抓取”；图鉴/菜谱进度可在各自窗口手动清除；
- 停止后页面会显示“服务已停止”，可以关闭浏览器；
- 只关闭浏览器标签页**不会**停止本地服务；此时可以在软件主界面点击“停止服务”或退出软件；
- 停止后重新双击 `星布谷地资源地图.exe` 即可再次启动。

## 源码仓库与发布包

源码仓库只包含代码、启动器源码和文档，不包含 `runtime/`、`icons/`、`map-assets/`；完整运行资产在 GitHub Release 的 ZIP 中。

从源码构建发布包时，需要先把 Release ZIP 中的 `runtime/`、`icons/`、`map-assets/` 放到项目根目录，再执行 `dotnet build launcher/ResourceMapLauncher.csproj -c Release` 和 `python build_snapshot_release.py`。

## 本地服务安全

- 服务只监听 `127.0.0.1`；每次请求校验 `Host`，只接受本机地址，拒绝 DNS Rebinding 形式的域名 Host。
- 所有写操作（抓取、停止、配置）要求同源 `Origin` 和自定义请求头 `X-PetitPlanet-Action`，浏览器跨站页面无法直接触发抓取或停止。
- 响应带 `X-Frame-Options: DENY`、`Content-Security-Policy: frame-ancestors 'none'` 等头部，禁止被其他页面嵌入点击劫持。
- 地图页面不执行游戏数据中的 HTML；名称、玩家昵称和悬浮提示按文本或转义 HTML 输出。

## 隐私与数据

- 发布包不包含作者的地形、实时实体、玩家身份或旧会话缓存；每个账号第一次抓取会重建自己的星球地图；
- 不包含 `state/config.json`、`state/discovery.json`、`state/pointers.json`、`state/terrain_identity.json`、`state/codex_objects.json`、`state/live-timeline.jsonl`；
- 图鉴收集进度 `state/star_map.json` 发布时为空白，不携带原账号进度；
- 地图抓取服务只监听 127.0.0.1、不上传本地抓取数据、不发送遥测；启动器会访问 GitHub Releases 检查新版本；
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
停止服务会清空地图会话缓存（地形、实体、UID、发现/指针等），图鉴与菜谱长期进度保留，可在对应窗口手动清除；结构诊断报告（`schema-audit.json`、`schema-types.json`、`capture-analysis.json`）会保留；下次打开需要重新抓取地图。

### 支持其他玩家的星球吗？
支持。进入对方星球后重新点击“单次抓取”，工具会识别当前世界并重建该星球的地图。

### 为什么有些生物显示“图鉴未收集”或“未知星级”？
图鉴未收集/最高星级来自图鉴进度；鱼影等没有 `size_scale` 的实体不显示个体星级。个体星级按实体模型大小判断，不使用图鉴最高星级代替。

### 实时版会发布吗？
目前暂不提供，是否发布及发布时间仍在评估中；实时版不需要手动抓取快照，而是随游戏帧实时更新。当前仓库和 Release 只发布外部 PSS 手动快照版。

### 需要安装 Python 或手动配置 UID 吗？
不需要。软件版内置运行时；UID 会在首次抓取时自动识别，一般不需要手动配置。

## 版本策略

- 当前版本为 `v1.0.4`，后续版本通过 GitHub Releases 发布；
- 启动器会检查 GitHub Releases（API→Atom→update.json 备用源）；发现新版本时提示下载；v1.0.3 起更新窗口提供自动下载、进度/速率、打开下载目录和自动安装重启；
- 需要重新下载对应 ZIP 后手动覆盖程序文件（保留 `state` 缓存）；
- 版本号变更时会同步更新 `README.md`、`RELEASE_NOTES.md` 和 Release 附件。

## 反馈与贡献

- 问题反馈请使用 [GitHub Issues](https://github.com/WeskNissenFOX/petitplanet-resource-map/issues)；
- 交流 QQ 群：`643227695`（仅交流；问题反馈优先 GitHub Issues，加入时请按群验证提示回答）；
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
| `game_process.py` | 游戏进程完整路径/创建时间校验与身份比较 |
| `live_collector.py` | 实体/玩家/地形读取逻辑（快照模式下注入 PSS reader） |
| `world_ops.py` | 首次发现世界、自动识别 UID、切换地图重新发现 |
| `runtime_reader.py` / `decode_metadata.py` / `entity_extract.py` | IL2CPP 类型与字段读取 |
| `codex_collector.py` | 图鉴星级读取 |
| `field_audit.py` | 首次抓取结构自检、实体字段校验与 JSON 安全清理 |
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


## 完整日志导出（支持用）

工具箱·设置 → 下载完整日志。会生成一个 TXT 并自动打开所在目录。

默认保存到：

```
%LOCALAPPDATA%\PetitPlanetResourceMap\logs\PetitPlanet-完整日志-YYYYMMDD-HHMMSS.txt
```

内容包含：

- 操作系统、CPU 核心、内存总量/已用/占比、页面文件、**提交限制 Commit Limit 已用/可用**、程序/游戏进程内存/线程数、磁盘可用空间；
- 启动器版本、游戏进程检测结果、服务监控/抓取状态；
- 本次服务的抓取请求次数、来源（手动/快捷键）和自动抓取执行次数；
- 地图 terrain 字段、名称表规模；
- 已抓取实体总数、分类统计、config Top 80、玩家与附近玩家记录；
- capture-analysis、schema-audit、terrain、live-latest 原始 JSON；
- launcher.log、live-timeline.jsonl 等运行日志；
- 每次抓取前后的 capture-resources.jsonl（含系统提交量、物理内存、内核池、进程/线程/句柄、游戏进程内存计数、错误码、worker 阶段和输出）；
- 每次 1450/1455 抓取失败时自动写入的 capture-failures.jsonl（含 error_code/error_category、worker traceback、当次 commit、物理内存和 PetitPlanet 进程数）；
- state 文件清单。

报告可能含玩家昵称/UID/机器名，请只提供给制作组。

## Cloudflare 备用更新源

更新检查顺序：GitHub API → Releases Atom → `update.json`：

1. `PP_UPDATE_MANIFEST_URL` 自定义覆盖；
2. `https://840746612.xyz/petitplanet/update.json`；
3. jsDelivr；
4. Fastly；
5. GitHub raw。

`cloudflare/` 目录提供了部署说明和 `petitplanet/update.json`。需要用户把该 `update.json` 和对应 ZIP 上传到 Cloudflare R2/Pages，并让 `download_url` 指向 Cloudflare 地址。当前测试时该路径返回 404，说明尚未部署。


## 工具箱免责声明

工具箱内部分数据与工具功能可能来自他人或外部项目，与地图资源软件本身无关；请自行确认来源、授权与使用风险。


## 自动钓鱼入口

工具箱 → **自动钓鱼** 现在只打开外部 GitHub 页面：

<https://github.com/xiaoyangcheng84-svg/petit-planet-autofish>

本工具不再内置、打包或分发 AutoFish 的可执行文件与源码；自动钓鱼功能由上述外部项目独立提供。
