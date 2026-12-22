# PPMap

![PPMap](docs/image.png)

[English](README.md) | [中文](README.zh-CN.md) | **日本語** | [한국어](README.ko.md)

PetitPlanet 向けの Windows デスクトップ資源マップアプリです。

## 主な機能

- **インタラクティブマップ**：実行中のゲームプロセスから読み取り専用でスナップショットを取得し、3D 透視地形、移動/回転/ズーム、凡例切り替え、生き物フィルター（星、虹色、キングフィッシュ、未収集）に対応しています。
- **図鑑・レシピ**：[miracleparade.com](https://miracleparade.com) のオンラインデータとアイコンで、図鑑の収集状況やクラフト/料理レシピを確認できます。

## 動作要件

- Windows（64-bit）
- 初回のデータおよびアイコンキャッシュのためのインターネット接続

## ビルド

```powershell
cargo build --release -p ppmap-ui
```

実行ファイルは `target\release\ppmap.exe` に生成されます。

## クレジット

- **元プロジェクト**：[WeskNissenFOX/petitplanet-resource-map](https://github.com/WeskNissenFOX/petitplanet-resource-map)
- **ゲームデータ・アイコン**：[miracleparade.com](https://miracleparade.com)

## ライセンス

本プロジェクトは [**PolyForm Noncommercial License 1.0.0**](https://polyformproject.org/licenses/noncommercial/1.0.0)（[LICENSE](LICENSE)）の下でライセンスされたソフトウェアに基づいています。

```text
Required Notice: Copyright (c) 2026 PetitPlanet Resource Map contributors
```

非商用利用のみ許可されています。サードパーティのゲームデータ・名称・アイコンは PolyForm の対象外であり、それぞれの権利者に帰属します。

## 免責事項

本ツールはゲームメモリへの書き込みやゲームファイルの変更を行いません。ただし、アカウントに対する不利益が生じる可能性があるため、自己責任でご使用ください。
