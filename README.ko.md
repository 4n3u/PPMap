# PPMap

![PPMap](docs/image.png)

[English](README.md) | [中文](README.zh-CN.md) | [日本語](README.ja.md) | **한국어**

PetitPlanet용 Windows 데스크톱 자원 지도 앱 입니다.

## 주요 기능

- **인터랙티브 지도**: 실행 중인 게임 프로세스에서 읽기 전용으로 스냅샷을 캡처하며, 3D 투시 지형, 이동/회전/확대·축소, 범례 토글, 생물 필터(별 등급, 오색, 왕물고기, 미수집)를 지원합니다.
- **도감**: [miracleparade.com](https://miracleparade.com)의 실시간 데이터와 아이콘으로 도감 수집 현황을 확인할 수 있으며, 맵 캡처 시 자동으로 갱신됩니다.

## 요구 사항

- Windows (64비트)
- 최초 데이터 및 아이콘 캐싱을 위한 인터넷 연결

## 빌드

```powershell
cargo build --release -p ppmap-ui
```

실행 파일은 `target\release\ppmap.exe`에 생성됩니다.

## 크레딧

- **원본 프로젝트**: [WeskNissenFOX/petitplanet-resource-map](https://github.com/WeskNissenFOX/petitplanet-resource-map)
- **게임 데이터 및 아이콘**: [miracleparade.com](https://miracleparade.com)

## 라이선스

이 프로젝트는 [**PolyForm Noncommercial License 1.0.0**](https://polyformproject.org/licenses/noncommercial/1.0.0)([LICENSE](LICENSE))에 따라 배포되는 소프트웨어를 기반으로 합니다.

```text
Required Notice: Copyright (c) 2026 PetitPlanet Resource Map contributors
```

비상업적 용도로만 사용할 수 있습니다. 서드파티 게임 데이터, 명칭 및 아이콘은 PolyForm 라이선스 대상이 아니며 각 권리자에게 귀속됩니다.

## 면책 조항

이 도구는 게임 메모리에 쓰기 작업을 하거나 게임 파일을 수정하지 않습니다. 하지만 계정에 대한 불이익을 초래할 가능성이 있으며 개인의 책임 하에 사용하세요.
