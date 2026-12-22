# Third-Party Notices

## Project Code

This project is based on software originally created in [WeskNissenFOX/petitplanet-resource-map](https://github.com/WeskNissenFOX/petitplanet-resource-map) and licensed under the [**PolyForm Noncommercial License 1.0.0**](https://polyformproject.org/licenses/noncommercial/1.0.0) ([LICENSE](LICENSE)).

```text
Required Notice: Copyright (c) 2026 PetitPlanet Resource Map contributors
```

The PolyForm license applies only to original project code and does not cover third-party game data, icons, or open-source dependencies listed below.

## Game Data & Icons

- Game metadata, localized names, and icons displayed in the app are fetched at runtime from the [miracleparade.com](https://miracleparade.com) API and cached locally at `%LOCALAPPDATA%\PPMap\cache\`.
- No third-party game assets, icons, or static data tables are bundled in this repository.
- All game content, names, and icons remain the property of their respective copyright holders.

## Local Game Process Data

- Terrain layout, entity positions, fish shadow info, and codex progress are read in read-only mode directly from the user's running game process memory.
- No game files or memory are modified, and no captured game assets are redistributed.

## Open-Source Dependencies

This project depends on third-party libraries declared in [Cargo.toml](Cargo.toml) and pinned in [Cargo.lock](Cargo.lock) (including `gpui`, `gpui_platform_windows`, `tokio`, `reqwest`, `serde`, `serde_json`, `image`, `windows`, `anyhow`, `thiserror`, `chrono`, `tracing`, `directories`, `lru`, `sha2`, `hex`, `open`, `smallvec`, and `winresource`). Each dependency is governed by its own respective license.

## Non-Affiliation

This is an independent, noncommercial project. It is not affiliated with, endorsed by, or sponsored by the game's developer/publisher or by `miracleparade.com`.
