# Dearby 코어

Dearby 클라이언트(웹 · 어드민 · iOS · Android)가 함께 쓰는 규칙 계산입니다. Rust로 한 벌만 쓰고 플랫폼마다 불러 씁니다.

- 규칙의 기준은 계약 문서(`dearby-contracts`)입니다. 문서와 이 코드가 다르면 문서가 맞습니다.
- 화면과 통신은 여기에 없습니다. 값을 받아 값을 돌려주는 계산만 둡니다.
- 색 · 글자 · 모서리 같은 디자인 값은 디자인 시스템(`dearby-design-system`)이 기준이고, 이 저장소가 다루지 않습니다.

## 들어 있는 것

| 모듈 | 하는 일 | 계약 문서 |
| --- | --- | --- |
| `recruitment` | 모집 예정 · 모집 중 · 모집 마감 | `02-states-policies.md` "모집 기간" |
| `progress` | 진행 예정 · 진행 중 · 지난 항목 | `02-states-policies.md` "진행 예정 · 진행 중 · 지난 항목" |
| `dday` | 한국 시간의 날짜로 센 남은 날 수와 `D-3` · `4시간 19분 후` 글자 | |
| `schedule_line` | 활동 목록 행의 일정 줄(`모집 마감 D-8`, `모집 17:00 마감`)과 날짜 소제목. 문구까지 정한다 | |
| `moment` | 서버가 주는 날짜와 시각(시각을 모르면 마감 23:59, 시작 00:00) | |
| `exchange` | 명함 교환 QR의 주소 `https://<웹 주소>/x#<코드>` 만들기와 읽기 | 서버 `card-exchange.md` "QR에 넣는 것" |
| `recurrence` | 반복 규칙(매주 · 격주, 요일, 기간)과 쉬는 날에서 일정이 열리는 날짜 | `02-states-policies.md` "반복 일정", "쉬는 날과 보강" |
| `handle` | 핸들 형식 검사와 소문자로 바꾸기, 형식 안내 한 줄 | `05-profile.md` "핸들" |
| `date` | 달력 날짜 계산(다른 모듈이 쓴다) | |

아직 없는 것: 구분 항목을 고른 뒤의 활동 내용 계산, 시간표의 겹침, 캘린더 파일 만들기. 서버의 응답 모양이 계약 문서에 맞춰 정해진 뒤에 넣습니다.

## 구조

| 경로 | 내용 |
| --- | --- |
| `crates/core` | 규칙. 다른 라이브러리에 기대지 않습니다. 테스트도 여기에만 둡니다. |
| `crates/ffi` | Swift와 Kotlin에서 부르는 연결(UniFFI). 규칙을 두지 않습니다. |
| `crates/wasm` | 웹에서 부르는 연결(WebAssembly). 규칙을 두지 않습니다. |
| `scripts/vendor.sh` | 묶음을 만들어 클라이언트 저장소 안에 넣습니다. |
| `scripts/package-*.sh` | 플랫폼별 묶음을 `out/` 아래에 만듭니다(`vendor.sh`가 부릅니다). |
| `scripts/bindings.sh` | Swift · Kotlin 코드만 `out/` 아래에 만듭니다. |
| `packaging/` | 묶음에 함께 넣는 파일(`Package.swift`, 웹의 `index.js`)과 웹 묶음 검사. |
| `docs/clients.md` | **클라이언트에 붙이는 방법**: 명령, 생기는 파일, 프로젝트 연결, 함수와 값의 약속. |

새 규칙은 `crates/core`에 테스트와 함께 넣고, 두 연결에는 값을 옮겨 주는 함수만 더합니다.

## 문구

화면에 적는 글자가 규칙의 일부이면(`모집 마감 D-8`, `4시간 19분 후`) 코어가 글자까지 돌려줍니다. 값만 돌려주고 글자를 클라이언트가 붙이면 같은 값에서 다른 글자가 나옵니다: 실제로 웹은 `4시간 0분 후`, 앱은 `4시간 후`였고, 마감 분에 웹 · iOS는 `0분 후`, Android는 비웠습니다. 굵기와 색을 나눠 입힐 수 있게 줄은 `label` · `value` · `remaining` 조각으로 돌려주고, 색을 가를 `kind`와 남은 분을 함께 줍니다. 앱은 한국어만 쓰므로 번역 자리는 두지 않았습니다.

## 준비

```sh
brew install rustup
rustup default stable
```

빌드 대상(iOS, iOS 시뮬레이터, Android, 웹)은 `rust-toolchain.toml`에 적혀 있어 처음 빌드할 때 함께 받습니다.

## 명령

```sh
cargo test --workspace                                   # 테스트
cargo fmt --all --check                                  # 형식 검사 (고치려면 --check 없이)
cargo clippy --workspace --all-targets -- -D warnings    # 린트
scripts/vendor.sh ios ../dearby-ios                      # 묶어서 클라이언트에 넣기 (android · web도 같다)
scripts/tools.sh                                         # 웹 묶음에 드는 wasm-bindgen 깔기
```

묶음만 만들어 볼 때는 `scripts/package-ios.sh` · `package-android.sh` · `package-web.sh`(`out/` 아래에 생깁니다). 웹 묶음은 `node packaging/web/check.mjs out/web/dearby-core`로 불러 봅니다.

플랫폼 대상으로 컴파일되는지만 볼 때:

```sh
cargo check -p dearby-ffi --lib --target aarch64-apple-ios
cargo check -p dearby-ffi --lib --target aarch64-apple-ios-sim
cargo check -p dearby-ffi --lib --target aarch64-linux-android
```

## 값을 주고받는 약속

- **시각**: 1970-01-01T00:00:00Z부터의 초입니다. 밀리초가 아닙니다.
- **날짜**: 한국 시간(UTC+9)으로 봅니다. Swift · Kotlin은 `CalendarDate(year, month, day)`, 웹은 `YYYY-MM-DD` 글자입니다.
- **요일**: 한 주는 월요일에 시작합니다. 웹은 월요일을 0으로 센 번호로 넘깁니다.
- **구분**: Swift · Kotlin은 열거형, 웹은 대문자 글자(`OPEN`, `UPCOMING`)입니다.
- **오류**: Swift · Kotlin은 오류 타입을 던지고, 웹은 오류 이름(`TOO_MANY_SESSIONS`)을 메시지로 가진 `Error`를 던집니다.

함수마다의 입출력은 [`docs/clients.md`](docs/clients.md)에 있습니다.

## 아직 하지 않은 것

- **클라이언트에 끼워 넣기**: 묶음과 안내(`docs/clients.md`)까지 준비했고, 세 클라이언트의 코드를 코어 호출로 바꾸는 일은 클라이언트 저장소에서 합니다.
- **iOS 묶음의 CI**: xcframework는 macOS와 Xcode가 있어야 해서 CI는 컴파일되는지만 봅니다. Android와 웹 묶음은 CI가 만들어 봅니다.
