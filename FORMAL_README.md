# 星布谷地资源地图 · v1.1.0 正式发布包

本包是 **源码 + 接口 + 数据 + 渲染器** 形式的正式发布包，**不是可直接运行的工具**。

- 不含 EXE、Python 解释器或顶层 `DLLs`、`Lib` 标准库；
- 不含可直接打开的 HTML 页面、CSS、控件布局或现成 UI；
- 不含图标文件；
- 不含参考其它项目后自制的低多边形模型；
- 不含启动器源码、工具箱入口、星空小站和自动钓鱼；
- 不含完整构建教程，也不提供可直接构建出完整软件的步骤。

请先阅读本文件末尾的运行环境、接口和限制说明。

## 一、运行环境

- Windows 10/11 x64；
- CPython **3.14.x 64 位**，本包按 CPython 3.14.7 验证；
- `numpy` 和 `Pillow`：本包在 `Lib/site-packages` 中保留了测试过的依赖副本，使用前请确认 Python 版本与位数匹配；也可以按 `requirements.txt` 自行安装；
- 游戏以管理员运行时，调用方同样需要管理员权限；
- 如果系统缺少 VC++ 运行库，请自行安装 Microsoft Visual C++ 2015–2022 Redistributable x64。

本包没有随附 Python 运行时。用户需要自行安装 Python、部署 `Lib/site-packages`，并自行运行、调用或封装程序。本包不提供完整的编译、打包、生成 EXE 或发布流程。

### 运行时组件说明

- Python 安装包自身会提供 `python.exe`、`python3.dll`、`python314.dll`、`vcruntime140*.dll`；
- Python 安装包的 `DLLs/` 提供 C 扩展模块（如 `_ctypes`、`_socket`、`_ssl`、`_hashlib`、`pyexpat`、压缩扩展等）；
- Python 安装包的 `Lib/` 提供标准库（`http.server`、`json`、`struct`、`threading`、`subprocess`、`pathlib` 等）；
- 本包的 `Lib/site-packages/` 提供：
  - `numpy`：数组、数值计算；
  - `numpy.libs`：numpy 的 OpenBLAS/MSVC 原生库；
  - `PIL` / Pillow：PNG/WebP 等图片读写、图标与地形图处理；
  - `typing_extensions.py`：类型标注兼容辅助；
  - `*.dist-info`：包元数据。

本包不提供上述 Python 标准库和顶层 `DLLs` 文件；它们应由用户自己的 Python 安装提供。

## 二、目录与文件

| 文件/目录 | 用途 |
| --- | --- |
| `snapshot_server.py` | 本地 HTTP 接口、单次抓取调度、Codex 抓取、自动抓取循环、状态/错误记录、抓取子进程管理；对外入口包括 `capture_now()`、`codex_capture_now()`、`set_auto()`、`status()`、`clear_all_caches()`。 |
| `snapshot_collect.py` | 地图/Codex 抓取的业务入口；`capture(pid=None, refresh_terrain=False)` 返回地图状态，`capture_codex(pid=None)` 返回星图；同时处理地形名称、静态缓存、地形有效性检查。 |
| `snapshot.py` | Windows PSS 快照封装；`Snapshot` 类负责创建/读取/释放 PSS 快照。 |
| `capture_worker.py` | 单次抓取子进程入口；每个 PSS 抓取在独立进程中完成，进程退出后释放快照资源。 |
| `field_audit.py` | IL2CPP 类型审计、严格 JSON 清洗、抓取分析；入口包括 `clean_state()`、`audit_capture()`、`preflight()`、`dumps_json()`；结构缓存写入 `state/schema-types.json.gz`。 |
| `decode_metadata.py` | 读取游戏 `global-metadata.dat` 并解析类型信息；入口包括 `metadata_path()`、`ensure_data()`、`typeinfo()`、`set_metadata_hint()`。 |
| `runtime_reader.py` | 运行时对象/字段读取；`Reader` 类根据国服/国际服 profile 选择 metadata/type-table 槽位和字段规则；国际服类型名读取 `state/schema-types.json.gz`。 |
| `live_collector.py` | 快照模式下的世界采集、玩家/实体/鱼影数据；`Collector`、`connect()` 等。 |
| `world_ops.py` | 世界发现、类扫描、地形数组读取；入口包括 `discover_world()`、`scan_class()`、`extract_terrain()`。 |
| `build_terrain_height.py` | 将地形数组构建为地图地形数据；`main()`。 |
| `codex_collector.py` | 图鉴/星级数据抓取，`collect()`、`star_path()`；按账号 UID 保存星图。 |
| `fish_shadow_info.py` | 鱼影群、鱼影星级与具体生物信息；`collect(snap, reader, entities, fast=None, meta=None)`。 |
| `game_process.py` | 定位游戏进程、校验进程身份；`find_game_process()`、`current_game_identity()`、`identity_matches()`。 |
| `game_profile.py` | 读取手动/自动区服设置；`get_profile()`。 |
| `entity_extract.py` | 实体字段读取工具；`fields()`。 |
| `capture_diagnostics.py` | 错误分类、内存/进程诊断、JSONL 轮转写入；`classify_error()`、`memory_snapshot()`、`append_jsonl()`。 |
| `renderer/snapshot_view.js` | 从原 HTML 中拆出的渲染器与控件代码；包含地形/模型/图标渲染、筛选、详情、通知、抓取控制和新旧数据对比接口。**本包不提供 HTML/CSS 布局，也不提供可直接运行的页面。** |
| `map-assets/` | 渲染数据：地形贴图、hitmask、Three.js、项目自制模型和映射。参考站低多边形模型已移除；`models-3d.json` 只保留 `custom/` 与 `crop/` 模型，缺失模型按渲染器回退到方块/通用家具模型。 |
| `map-assets/vendor/three.min.js` | 渲染器使用的 Three.js。 |
| `state/terrain_names.json` | 地形名称表。 |
| `state/quality_by_name.json`、`state/quality_by_config.json` | 生物品质查询表。 |
| `state/codex_catalog.json` | 图鉴目录数据。 |
| `state/recipe_catalog.json` | 菜谱本地字典数据。 |
| `Lib/site-packages/` | 第三方依赖包（numpy、Pillow、typing_extensions 等）。 |
| `LICENSE`、`THIRD_PARTY_NOTICES.md` | 许可与第三方说明。 |
| `requirements.txt` | 第三方依赖声明。 |

## 三、主要接口

### 1. 抓取与 PSS

```python
import snapshot_collect

state = snapshot_collect.capture(refresh_terrain=False)
stars = snapshot_collect.capture_codex()
```

- `capture()` 会在子进程中执行 PSS 快照，返回地图状态对象。
- `capture_codex()` 只读取图鉴进度，不重建地图。
- PSS 的使用入口是 `snapshot.Snapshot`；不再提供启动器按钮式的“发起 PSS”入口。
- `snapshot_server.py` 提供本地 HTTP 接口和抓取调度，但不随包提供启动器，也不提供自动拉起 Python 服务的入口。

### 2. 区服与 metadata

```python
import game_profile
import field_audit
import runtime_reader

profile = game_profile.get_profile()  # auto / domestic / international
report = field_audit.audit_capture(state)
reader = runtime_reader.Reader(snapshot)
```

- 可用 `PP_GAME_PROFILE` 或 `state/game_profile.json` 指定 `auto` / `domestic` / `international`。
- `field_audit.audit_capture()` 会检查当前 metadata 与预期类型；国际服使用精简可信类型表并写入 `state/schema-types.json.gz`。
- `runtime_reader.Reader` 在国际服读取压缩类型表；国服直接走 metadata 解析。区服选错时会出现 `SchemaMismatchError`、读取异常或错误字段结果。

### 3. 鱼影锚定

鱼影实体的坐标与具体生物信息通过 `fish_shadow_info.collect()` 获取；源码保留，不提供直接 UI 入口。调用前应先完成快照、实体提取和 `Reader` 初始化。

### 4. 品质、星级、图鉴

- 图鉴进度：`codex_collector.collect()`；
- 星级/图鉴状态：`state/star_map.json`、`state/star_map_<UID>.json`；
- 生物品质：`state/quality_by_name.json`、`state/quality_by_config.json`；
- 运行时实体字段由 `runtime_reader.Reader` 和 `entity_extract.fields()` 读取。

上述功能保留源码和接口，不提供直接入口。

### 5. 新旧数据对比

```javascript
const result = window.diffSnapshots(oldMapData, newMapData);
// result.added   新出现的实体
// result.removed 已经消失的旧实体
// result.common  两轮都存在的实体
// result.oldCount / newCount
```

`diffSnapshots()` 只做新旧数据比较，不自动改地图、不自动删除旧实体、不自动刷新整图。正式包不提供可直接打开的地图页面，也不提供把比较结果自动写回地图的流程；调用方可以自行开发筛选/确认逻辑。

### 6. 渲染器

`renderer/snapshot_view.js` 保留了 `applySnapshot()`、`render()`、`initTerrain()`、`initStars()`、`diffSnapshots()`、`captureOnce()` 等函数和控件代码，但：

- 不提供 HTML/CSS；
- 不提供控件布局；
- 不提供直接可用的页面；
- 需要调用方自行准备 DOM/画布/服务，并按函数需要的 DOM 元素 ID 接入。

## 四、组合调用与冲突

| 组合 | 作用 | 可能冲突 |
| --- | --- | --- |
| `snapshot_collect.capture()` + `field_audit.audit_capture()` | 抓取并验证当前地图数据 | metadata/区服不匹配会触发 `SchemaMismatchError`；同一时间只能有一个抓取任务。 |
| `snapshot_collect.capture_codex()` + `codex_collector.collect()` | 刷新图鉴和星图 | 与地图抓取共享 `_codex_busy`/`_busy` 互斥；星图按 UID 保存，UID 错误会写到错误账号。 |
| `world_ops.extract_terrain()` + `build_terrain_height.main()` | 读取地形数组并构建地形 | 旧版 names-only `terrain.json` 会被判定无效并重建；地图实例变化时需要重新抓取。 |
| `live_collector` + `fish_shadow_info.collect()` | 采集实体和鱼影 | 鱼影依赖实体/快照上下文；缺少 EntityData 时星级会回退或未知。 |
| `runtime_reader.Reader` + 国际服类型表 | 读取国际服对象/字段 | 缺少 `schema-types.json.gz` 或 profile 选错会退化为 `Type#` 或读取失败；需先确认区服。 |
| `snapshot_view.js` + `map-assets` + `icons` | 渲染地图 | 本包不提供图标；缺少 `icons/manifest.json` 时图标回退为矢量或空；渲染器需要调用方提供 DOM/布局。 |
| `snapshot_collect.capture()` 与 `snapshot_view.js` 的 `applySnapshot()` | 将新数据应用到地图 | 正式包没有自动调用链；直接调用会替换整份数据，不等同于新旧对比；旧实体需调用方筛选。 |
| `snapshot_server` 与抓取子进程 | HTTP 接口和 PSS 生命周期 | 固定使用本机 8791 端口；服务/抓取并发由 `_busy`/`_codex_busy` 互斥；抓取失败会清理临时输出，服务被强杀时由 Job Object 结束子进程。 |
| `snapshot_collect` 与 `state/terrain.json` | 地形缓存 | `terrain.json` 的旧格式/损坏文件不是可复用缓存；正式包不携带任何个人地形或星图缓存。 |
| `Lib/site-packages` 与 Python 3.14 | 第三方依赖 | `.pyd` 按 cp314 编译，Python 版本/位数不匹配会导入失败；不要混用其他 Python ABI。 |

## 五、图标获取与接入

本包不提供图标文件。图标需要从游戏文件中自行提取，并放入调用方自己的 `icons/` 目录。

1. 从游戏资源中定位 `UISprite/Load/Item` 下的物品/生物图标贴图；使用任意支持该游戏资源格式的导出工具导出为 PNG；
2. 保留原始资源名，建议同时保留 `_b`（大图）和 `_s`（小图）变体；去掉扩展名后作为 stem；
3. 生成 `icons/manifest.json`，至少包含：
   - `by_config`：`config_id -> PNG 文件名`；
   - `by_stem`：原始 stem -> PNG 文件名；
   - 可选 `custom`、`missing_configs` 等附加映射；
4. 图标文件名与 manifest 中的文件名必须一致；如果使用 `snapshot_server.py` 的静态文件路由，文件应位于 `icons/`；
5. 缺少图标时，渲染器的图标函数会回退到矢量图形或空图标；部分生物可能因此显示为回退图标。

图标资源属于游戏及其权利人；提取、使用和再分发前请自行确认授权与用途。本包不包含任何游戏图标。

## 六、缺失内容和恢复方式

正式包刻意不包含以下内容：

- 启动器 EXE、Python 运行时、顶层 `DLLs` 和 `Lib` 标准库；
- 可直接使用的 HTML 页面、CSS、控件布局；
- 图标文件；
- 参考其它项目后自制的低多边形模型；
- 启动器源码、工具箱里的“星空小站”和“自动钓鱼”；
- 鱼影锚定、品质/星级/图鉴、PSS、Python 服务启动等功能的直接 UI/入口；
- 完整构建和打包教程。

源码模块、接口和自制资源仍然保留。能阅读代码的使用者可以自行增加 UI、接入接口、恢复入口、实现新旧数据筛选和更新地图；这属于使用者的自行开发，不是本包开箱即用的功能。

## 七、许可与声明

- 本项目代码采用 PolyForm Noncommercial License 1.0.0；允许非商业使用，**禁止任何盈利及商用行为**；
- 项目自制模型的知识产权归原作者所有；允许使用，但禁止商用，原作者保留相关权利；
- 参考其它项目后自制的低多边形模型不在本包中；
- 游戏图标、地形、地图布局和实体数据归游戏及其权利人所有；
- 本工具通过 Windows PSS 外部快照读取游戏数据，不注入 DLL、不写游戏内存、不修改游戏文件；但仍可能违反游戏用户协议或触发反作弊机制，存在账号风险，请自行评估并承担；
- 本项目为第三方非官方工具，与游戏官方无关联。

## 八、限制

- 本包不是可直接运行的工具，不提供成品 UI；
- 本包不含完整构建教程，不提供完整文件拼装顺序和打包流程；
- 需要自行安装 Python、部署依赖、准备 DOM/页面、处理图标和自行编写调用入口；
- 不保证后续版本的安全性与更新时效性。

## 九、集成接口附录

### 9.1 渲染器 DOM 契约

`renderer/snapshot_view.js` 是传统浏览器脚本，不是 ES Module。加载顺序：

1. 调用方自行准备下列 DOM 元素和画布；
2. 加载 `map-assets/vendor/three.min.js`；
3. 加载 `renderer/snapshot_view.js`；
4. 通过 `/api/...` 提供数据接口（或自行替换为等价数据源）。

脚本加载后会直接访问部分元素、创建 2D/WebGL 上下文并绑定事件；缺少核心元素会在初始化时抛错。它不会生成 HTML/CSS，也不提供布局。

**画布与核心容器（应优先提供）**

`stage`、`terrain`、`map`、`entities`、`models2d`、`terrain3d`、`models3d`

**玩家/详情/提示**

`subtitle`、`detailBody`、`hoverBox`、`tip`、`pin`、`playerGrid`、`playerTitle`、`playerStamina`、`staminaBar`、`playerTool`、`playerPrivacyToggle`、`otherPlayers`、`otherPlayersCount`

**图例/通知**

`legend`、`legendAllToggle`、`noticePanel`、`noticeList`、`noticeToggle`、`rainbowBanner`、`rainbowBannerName`、`announcement`、`announceClose`、`announceGithub`、`announceVersion`、`appTitleVersion`

**生物筛选**

`bioHint`、`bioIconScale`、`bioIconScaleValue`、`bioQualities`、`bioStars`、`bioTypes`、`bioUncollected`、`bioReset`

`bioTypes`、`bioStars`、`bioQualities` 是筛选芯片的容器，内部按钮由 JS 动态生成。

**相机/视图/主题**

`compassDeg`、`compassRose`、`mapCompass`、`extentSelect`、`orthoToggle`、`labelToggle`、`resetView`、`rotLeft`、`rotRight`、`tiltUp`、`tiltDown`、`zoomIn`、`zoomOut`、`viewUnlock`、`themeToggle`、`mouseModeToggle`

**抓取/服务**

`monitorBtn`、`autoCaptureBtn`、`captureInterval`、`stopServerBtn`

**事件入口**

脚本会为 `monitorBtn`、`autoCaptureBtn`、`stopServerBtn`、`mouseModeToggle`、`orthoToggle`、`themeToggle`、筛选容器、视图控制等绑定 `click` / `change` / `input` 事件。调用方若使用自己的控件，应复用相同 ID 或在加载脚本后自行绑定等价接口；不要在没有 DOM 契约的情况下只加载脚本。

**初始化/函数入口**

- `initTerrain()`：请求 `/api/terrain`，应用地形元数据；
- `initStars()`：请求 `/api/stars`，应用星图；
- `initQuality()`、`initIcons()`、`initSiteSprites()`、`initModels3D()`、`initTerrainGL()`：加载品质、图标、站点精灵和 3D 渲染器；
- `applySnapshot(data, refit=false)`：用一份地图数据替换当前状态；不自动调用；
- `diffSnapshots(oldData, newData)`：纯比较函数，不改状态；
- `captureOnce(silent)`：调用 `/api/snapshot/capture`；正式包不要求自动调用；
- `render()`、`renderMap()`、`clearRenderCaches()`：重绘/清缓存入口。

### 9.2 HTTP API 表

`snapshot_server.py` 默认监听 `127.0.0.1:8791`。除静态资源和部分 GET 外，写操作要求请求头 `X-PetitPlanet-Action: 1`；服务还会校验 Host/Origin。正式包不含 `snapshot_view.html`，所以 `/`、`/index.html`、`/snapshot_view.html` 不是可用的 UI 入口。

| 方法 | 路径 | 请求/说明 | 返回 |
| --- | --- | --- | --- |
| GET | `/api/health`、`/api/monitor/status`、`/api/snapshot/status` | 无 | `status()`：`ok`、运行/抓取状态、最后抓取时间、最后错误等 |
| GET | `/api/live` | 无 | `state/live-latest.json` 地图状态；没有抓取结果时可能不存在 |
| GET | `/api/terrain` | 无 | 地形元数据 JSON |
| GET | `/api/stars` | 无 | `state/star_map.json` |
| GET | `/api/theme` | 无 | `{"theme":"light\|dark"}` |
| GET | `/api/quality`、`/api/quality-config` | 无 | 品质表 |
| GET | `/api/auto/status` | 无 | 自动抓取状态 |
| GET | `/map-assets/*` | 静态资源 | 允许的图像/JSON/JS/字体文件 |
| GET | `/icons/*` | 静态资源 | 调用方自行准备后的图标文件/`manifest.json` |
| POST | `/api/snapshot/capture?terrain=1` | `X-PetitPlanet-Action: 1`；可选 `X-PetitPlanet-Trigger: manual\|hotkey\|auto`；`terrain=1` 强制刷新地形 | 成功 `{"ok":true,"state":...}`；失败 HTTP 500 + 错误字段 |
| POST | `/api/theme` | JSON `{"theme":"light"\|"dark"}` | `{"ok":true,"theme":"..."}`；非法主题 400 |
| POST | `/api/codex/capture` | `X-PetitPlanet-Action: 1` | 抓取 Codex/星图结果 |
| POST | `/api/codex/cache/clear` | `X-PetitPlanet-Action: 1` | 清理星图/Codex 缓存结果 |
| POST | `/api/auto` | JSON `{"on":true\|false,"interval":秒}`，5–3600 秒 | 自动抓取状态 |
| POST | `/api/shutdown` | 需要 `X-PetitPlanet-Stop: 1`；等待正在进行的抓取 | `{"ok":true,"stopping":true,"cache_cleared":true}` |
| POST | `/api/config/player_uid` | JSON `{"player_uid":正整数}` | 状态对象；非法 UID 400 |

常见错误：

- `403 forbidden_host` / `forbidden`：Host/Origin 校验失败或缺少动作头/停止头；
- `400 bad_json` / `invalid_theme` / `invalid_player_uid`：请求体/字段不合法；
- `404 not_found`：路径不存在，或正式包没有 HTML 页面；
- `500`：抓取/IO/内部异常；抓取失败的响应包含 `ok:false` 和错误分类字段。

### 9.3 数据字段

#### `state/live-latest.json`

顶层字段示例：`captured_at`、`pid`、`frame`、`player`、`players`、`entities`、`summary`、`timing`、`fish_aux`、`bag_fish`、`fish_entitydata`、`fish_groups`、`capture_analysis`。

- `entities[]`：`guid`、`serial`、`grid_xy`、`world_xyz`、`rotation_xyzw`、`asset_path`、`category`、`config_id`、`is_active`、`hp`、`count`、`state`、`gadget_state`、`color_id`、`detail_case`、`is_fish_king`、`level`、`size_scale`、`out_config_id` 等；
- `player`：`guid`、`world_xyz`、`grid_xy`、`rotation_xyzw`、`stamina`、`max_stamina`、`tool_equip_cfg_id`、`current_tool_cfg_id`、`other_hand_cfg_id`、`player_uid`、`nickname`、`uid`；
- `summary`：`active`、`with_transform`、`with_asset`、`with_proto_state`、`categories`；
- `fish_groups`：鱼影组；`fish_aux`、`bag_fish`、`fish_entitydata` 为鱼影/背包/鱼的补充数据；
- `capture_analysis`：实体数、丢弃数、字段审计摘要。

#### `state/terrain.json`

完整地图缓存使用 `terrain_id`、`grid_region`、`grid_types_b64`、`grid_heights_b64`、`grid_overlay_b64` 以及名称表；只有名称、没有网格数据的文件会被判定为 names-only 缓存并触发重建。正式包不携带个人地形/星图缓存。

#### `state/star_map.json` / `star_map_<UID>.json`

`{ "config_id": maxStars }` 形式的图鉴最高星级表；`star_map_owner.json` 记录当前星图 UID。切换账号时应按 UID 区分，不要混用不同 UID 的星图。

#### `state/schema-types.json.gz`

gzip 压缩的 JSON 数组；每项为 `{ "type_index": int, "namespace": str, "name": str }`。国际服读取它作类型名回退；国服抓取后也会生成，便于后续切换。

#### 其它数据

- `state/quality_by_name.json`、`quality_by_config.json`：名称/配置到品质的映射；
- `state/codex_catalog.json`：图鉴基础目录；
- `state/recipe_catalog.json`：菜谱字典；
- `map-assets/models-3d.json`：模型 key -> parts/几何描述；正式包只保留 `custom/` 与 `crop/`；
- `map-assets/site-map.json`：`byConfig`、`byToken`、`selected`、`furnitureModels`、`cropKeys` 等映射；正式包已按保留模型过滤；
- `state/static_entities.json`、`terrain_identity.json`、`terrain_hash.json`、`live-timeline.jsonl`、`capture-resources.jsonl`、`capture-failures.jsonl` 属于运行时缓存/诊断文件，不属于静态数据，正式包不携带。

### 9.4 最小 Python 调用示例

以下示例只演示接口顺序，不包含部署/构建步骤。请先让 Python 能找到本包和 `Lib/site-packages`，并确保游戏已在世界中、进程权限足够。

```python
import sys
from pathlib import Path

PKG = Path(r"<本包目录>")
sys.path.insert(0, str(PKG))
sys.path.insert(0, str(PKG / "Lib" / "site-packages"))

import snapshot_collect

state = snapshot_collect.capture(refresh_terrain=False)
print(state["captured_at"], len(state["entities"]))
```

需要单独刷新图鉴时：

```python
stars = snapshot_collect.capture_codex()
print(len(stars))
```

需要跑审计/清洗时：

```python
import field_audit
report = field_audit.audit_capture(state)
```

### 9.5 最小 JS 接入示例

前置条件：调用方已按 9.1 准备 DOM、画布和事件入口，加载 `/map-assets/vendor/three.min.js` 与 `renderer/snapshot_view.js`。脚本本身会自动初始化；以下只演示数据/函数调用，不是完整页面。

```javascript
// oldData 为上一轮地图状态（来自 /api/live 或你自己的缓存）
const oldData = window.__previousMap;

// 正式包不自动刷新整图；这里只做新旧对比
const resp = await fetch("/api/snapshot/capture", {
  method: "POST",
  headers: { "X-PetitPlanet-Action": "1" }
});
const fresh = await resp.json();
if (fresh.ok) {
  const diff = window.diffSnapshots(oldData, fresh.state);
  console.log("新增", diff.added.length, "消失", diff.removed.length);
  // 由调用方决定是否 applySnapshot(fresh.state)、是否按 diff 手动删除旧实体
}
```

`applySnapshot(data, refit=false)` 会整份替换地图状态并重绘；是否调用、何时调用、如何把 `diff.removed` 从地图中移除，都属于调用方的实现，不是本包的自动行为。

### 9.6 图标 manifest 示例

```json
{
  "by_config": {
    "41001": "41001_Cre_3fish_sansejinli_b.png"
  },
  "by_stem": {
    "41001_Cre_3fish_sansejinli": "41001_Cre_3fish_sansejinli_b.png"
  },
  "custom": {},
  "missing_configs": []
}
```

图标提取步骤：

1. 从游戏资源包中定位 `UISprite/Load/Item` 资源；使用你信任的 Unity AssetBundle 提取工具导出 PNG；
2. 保留资源名；`_b` 为大图、`_s` 为小图；文件名去掉 `.png` 后为 stem；
3. 对同一 stem 的变体去重，优先保留 `_b`；按 config 前缀建立 `by_config`，按 stem 建立 `by_stem`；
4. 若某生物找不到原生图标，可以在 `custom` 中指定替代文件；缺失列表写入 `missing_configs`；
5. 将 PNG 放入 `icons/`，将 manifest 保存为 `icons/manifest.json`；请求 `/icons/manifest.json` 和 `/icons/<file>.png` 验证；
6. 图标缺失时渲染器会回退到矢量图标或空图标；不同游戏版本的资源名可能变化，需重新提取并更新 manifest。

### 9.7 接口错误与冲突速查

| 场景 | 表现 | 处理 |
| --- | --- | --- |
| 区服/游戏不匹配 | `SchemaMismatchError`、读取异常或字段错误 | 用 `game_profile` 设置 `domestic/international`，或改为 `auto` 后重新抓取 |
| 同时发起地图和 Codex 抓取 | `capture_in_progress` | 等前一个抓取结束；不要并发调用 |
| PSS 提交内存不足 | `commit_limit`/`system_resources` | 释放内存/页面文件，降低自动抓取频率，不要连续重试 |
| 缺图标 manifest | 图标回退/空 | 按 9.6 提取并补齐 `icons/manifest.json` |
| 缺 `schema-types.json.gz` | 国际服类型名退化 | 重新抓取生成，或先运行本国服审计生成类型表 |
| 旧 `terrain.json` 只有名称 | 地形消失/重建 | 交给抓取流程重建完整地形；不要将旧 names-only 文件当完整缓存 |
| Python 版本/位数不匹配 | `.pyd` 导入失败 | 使用 CPython 3.14.x 64 位；不要混用其他 ABI |
| 使用了参考站模型/图标 | 本包不提供这些文件 | 自行取得合法授权并放入对应数据/`icons` 目录；本包不代为分发 |
| 直接调用 `applySnapshot` | 整份替换地图，可能移除未包含的旧实体 | 先用 `diffSnapshots` 对比并自行决定保留/删除 |
| 启动器/工具箱/HTML 缺失 | 正常现象 | 本包不含这些内容；自行接入或构建调用方 |

