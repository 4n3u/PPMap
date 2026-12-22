# PPMap

![PPMap](docs/image.png)

[English](README.md) | **中文** | [日本語](README.ja.md) | [한국어](README.ko.md)

适用于 PetitPlanet 的 Windows 桌面资源地图应用。

## 主要功能

- **交互式地图**：以只读方式捕获运行中的游戏进程快照，支持 3D 透视地形、平移/旋转/缩放、图例开关以及生物筛选（星级、幻彩、鱼王、未收集）。
- **图鉴**：使用 [miracleparade.com](https://miracleparade.com) 的在线数据与图标查看图鉴收集进度，并在捕获地图时自动更新。

## 运行要求

- Windows（64 位）
- 首次缓存数据与图标需要联网

## 构建

```powershell
cargo build --release -p ppmap-ui
```

可执行文件将生成于 `target\release\ppmap.exe`。

## 鸣谢

- **原始项目**：[WeskNissenFOX/petitplanet-resource-map](https://github.com/WeskNissenFOX/petitplanet-resource-map)
- **游戏数据与图标**：[miracleparade.com](https://miracleparade.com)

## 许可证

本项目基于 [**PolyForm Noncommercial License 1.0.0**](https://polyformproject.org/licenses/noncommercial/1.0.0)（[LICENSE](LICENSE)）许可的软件。

```text
Required Notice: Copyright (c) 2026 PetitPlanet Resource Map contributors
```

仅限非商业用途。第三方游戏数据、名称及图标不在 PolyForm 许可范围内，其权利归各自所有者所有。

## 免责声明

本工具不会写入游戏内存，也不会修改游戏文件。但仍可能导致账号受到处罚，请自行承担使用风险。
