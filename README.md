# PPMap

![PPMap](docs/image.png)

**English** | [中文](README.zh-CN.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

A Windows desktop resource map for PetitPlanet.

## Features

- **Interactive Map**: Captures read-only snapshots from the running game process, with 3D perspective terrain, pan/orbit/zoom controls, legend toggles, and creature filters (stars, iridescent, king fish, not collected).
- **Codex**: Browse codex collection progress using live data and icons from [miracleparade.com](https://miracleparade.com), updated automatically with map capture.

## Requirements

- Windows (64-bit)
- Internet access for initial data and icon caching

## Build

```powershell
cargo build --release -p ppmap-ui
```

The executable is generated at `target\release\ppmap.exe`.

## Credits

- **Original Source**: [WeskNissenFOX/petitplanet-resource-map](https://github.com/WeskNissenFOX/petitplanet-resource-map)
- **Game Data & Icons**: [miracleparade.com](https://miracleparade.com)

## License

This project is based on software licensed under the [**PolyForm Noncommercial License 1.0.0**](https://polyformproject.org/licenses/noncommercial/1.0.0) ([LICENSE](LICENSE)).

```text
Required Notice: Copyright (c) 2026 PetitPlanet Resource Map contributors
```

Noncommercial use only. Third-party game data, names, and icons are not licensed under PolyForm and belong to their respective owners.

## Disclaimer

This tool does not write to game memory or modify game files. However, using it may still risk penalties to your account; please use it at your own risk.
