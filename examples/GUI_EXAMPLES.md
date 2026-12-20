# Rust GUI 라이브러리 예제

각 예제는 해당 프레임워크의 의존성과 빌드 설정을 분리한 독립 Cargo 프로젝트입니다. 아래 명령은 저장소 루트에서 실행합니다.

| 라이브러리 | 예제 | 실행 명령 |
| --- | --- | --- |
| egui + eframe | 기존 그래픽/카운터 예제 | `cargo run --example gui_graphics` |
| iced | 상태 관리 카운터와 인사 입력 | `cargo run --manifest-path examples/gui_iced/Cargo.toml` |
| Slint | `.slint` UI와 Rust 콜백 연결 | `cargo run --manifest-path examples/gui_slint/Cargo.toml` |
| Tauri | HTML 화면에서 Rust 명령 호출 | `cargo run --manifest-path examples/gui_tauri/Cargo.toml` |
| gtk4-rs | GTK 버튼 이벤트와 카운터 | `cargo run --manifest-path examples/gui_gtk4/Cargo.toml` |
| GPUI | GPU 가속 카운터와 클릭 이벤트 | `cargo run --manifest-path examples/gui_gpui/Cargo.toml` |
| Floem | 반응형 signal 기반 카운터 | `cargo run --manifest-path examples/gui_floem/Cargo.toml` |

Tauri의 Windows 빌드에는 WebView2와 Visual Studio C++ Build Tools가 필요합니다. gtk4-rs를 실행하려면 GTK4 개발 라이브러리가 설치되어 있어야 하며, 특히 Windows에서는 GTK4 개발 환경 구성이 필요합니다. Linux에서 시스템 패키지 설치 방법은 배포판별 GTK4 문서를 참고하세요. GPUI는 GPU 가속을 사용하므로 호환 가능한 그래픽 환경과 각 플랫폼의 빌드 도구가 필요합니다.
