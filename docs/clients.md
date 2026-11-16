# 클라이언트에 붙이기

웹 · iOS · Android가 이 코어를 불러 쓰는 방법입니다. 클라이언트 저장소에는 Rust가 필요 없습니다: 코어 저장소에서 묶음을 만들어 클라이언트 저장소 안에 넣고, 클라이언트가 그 폴더를 커밋합니다.

## 한눈에

| | 명령(코어 저장소에서) | 생기는 곳 | 크기 | 부르는 이름 |
| --- | --- | --- | --- | --- |
| iOS | `scripts/vendor.sh ios ../dearby-ios` | `Vendor/DearbyCore/` | 7.6MB(정적 라이브러리: 기기 2.6MB, 시뮬레이터 arm64 + x86_64 5.1MB) | `import DearbyCore` |
| Android | `scripts/vendor.sh android ../dearby-android` | `vendor/dearby-core/` | 1.7MB(`.so` 0.3~0.5MB × 3, 호스트용 0.4MB) | `import io.wid.dearby.core.*` |
| 웹 | `scripts/vendor.sh web ../dearby-web` | `vendor/dearby-core/` | 127KB(gzip 46KB) | `import … from '@dearby/core'` |

- 넣는 폴더는 통째로 지우고 다시 만듭니다. 그 안의 파일은 손으로 고치지 않습니다.
- 어느 코어 커밋에서 만들었는지는 폴더 안의 `CORE_VERSION`에 남습니다(`commit=<해시>`). 코어에 커밋하지 않은 변경이 있으면 `-dirty`가 붙으니, 클라이언트에 커밋할 묶음은 코어의 `main`에서 만드세요.
- 코어를 고친 뒤에는 같은 명령을 다시 돌리고, 클라이언트에서 `Vendor/DearbyCore`(또는 `vendor/dearby-core`)의 변경을 커밋합니다.

### 묶는 쪽에 필요한 것(코어 저장소를 돌리는 기기)

| | 필요한 것 |
| --- | --- |
| 공통 | rustup(`brew install rustup`). 빌드 대상은 `rust-toolchain.toml`에 있어 처음에 함께 받습니다 |
| iOS | macOS와 Xcode |
| Android | Android NDK `27.1.12297006`(`$ANDROID_HOME/ndk/` 아래). 다른 버전은 `ANDROID_NDK_HOME`으로 넘깁니다 |
| 웹 | `wasm-bindgen-cli 0.2.130`. `scripts/tools.sh`가 깝니다 |

버전은 `scripts/lib/common.sh`에 고정해 두었습니다.

## 값의 약속

| 값 | 약속 |
| --- | --- |
| 지금(`now`) · 시각 | 1970-01-01T00:00:00Z부터의 **초**입니다. 밀리초가 아닙니다. 웹 `Date.now() / 1000`, Swift `Int64(Date.now.timeIntervalSince1970)`, Kotlin `Instant.now().epochSecond` |
| 날짜 | 서울(UTC+9) 달력의 날짜입니다. Swift · Kotlin은 `CalendarDate(year, month, day)`, 웹은 `YYYY-MM-DD` 글자 |
| 서버의 날짜와 시각 | `Moment`: 날짜와, 알면 시각. Swift · Kotlin은 `Moment(date:, time: ClockTime(hour, minute)?)`, 웹은 서버 응답 그대로 `{ date: 'YYYY-MM-DD', time: 'HH:mm' \| null }`. 모르는 시각은 채우지 않고 넘깁니다: 코어가 마감은 23:59, 시작은 00:00으로 봅니다 |
| 모집 구분 | 서버가 준 값을 그대로 넘깁니다. Swift `.open` · Kotlin `RecruitmentStatus.OPEN` · 웹 `'OPEN'`(`UPCOMING` · `OPEN` · `CLOSED`) |
| 요일 | 한 주는 월요일에 시작합니다. 웹은 월요일을 0으로 센 번호 |
| 줄이 없을 때 | 일정 줄 · 날짜 글자 함수는 줄을 두지 않을 때와 **읽을 수 없는 값**(2월 30일, 25:00)을 넘겼을 때 `nil` · `null` · `undefined`를 돌려줍니다. 던지지 않습니다 |
| 오류 | `normalizeHandle` · `repeatDates`만 던집니다. Swift는 `HandleError` · `RepeatError`, Kotlin은 `HandleException` · `RepeatException`, 웹은 오류 이름(`DOT`, `TOO_MANY_SESSIONS`)을 `message`로 가진 `Error` |

## 함수

이름은 Swift · Kotlin · 웹이 같습니다(Swift는 인자 이름을 붙여 부릅니다).

| 함수 | 넣는 값 | 돌려주는 값 |
| --- | --- | --- |
| `discoverLine` | `status`, `from: Moment?`(모집 시작), `to: Moment?`(모집 마감), `periodEnd: 날짜?`(활동 기간의 끝), `now` | `ScheduleLine?`. 발견 · 검색 결과의 일정 줄 |
| `feedLine` | 위와 같음 | `ScheduleLine?`. 홈 · 전체 목록 · 프로그램 화면의 일정 줄 |
| `dayHeading` | `day: 날짜`, `now` | `DayHeading?`: `day`(`11월 19일`) · `weekday`(`목요일`) · `text`(`11월 19일 목요일`) |
| `dateText` | `day: 날짜`, `now` | `12월 1일 (화)`. 올해가 아니면 `2027년 1월 5일 (화)` |
| `countdownText` | `now`, `target`(초) | `D-6` · `4시간 19분 후` · `4시간 후` · `35분 후` · `0분 후`. 지났으면 없음 |
| `exchangeUrl` | `webOrigin`, `code` | `https://<웹 주소>/x#<코드>` |
| `exchangeCodeFromUrl` | `scanned`(찍은 글), `webOrigin` | 코드. 이 웹 주소의 `/x#<코드>`가 아니면 없음 |
| `exchangeCodeFromFragment`(웹만) | `location.hash` | 코드. 코드 모양이 아니면 없음 |
| `isHandleFormat` | `handle` | 저장할 모양(3~20자, 영문 소문자 · 숫자 · 밑줄 · 마침표)인지 |
| `handleHint` | | `3~20자, 영문 소문자·숫자·밑줄·마침표` |
| `normalizeHandle` | `input` | 앞뒤 공백을 지우고 소문자로 바꾼 핸들. 형식이 틀리면 던집니다 |
| `recruitmentStatus` · `progressOf` · `daysUntil` · `ddayLabel` · `repeatDates` | | 전부터 있던 함수. README의 표를 보세요 |

### 일정 줄(`ScheduleLine`)

| 칸 | 내용 |
| --- | --- |
| `kind` | `CLOSING`(모집 중, 마감을 앎) · `OPEN`(모집 중, 마감을 모름) · `OPENING`(모집 예정, 시작을 앎) · `UPCOMING`(모집 예정, 시작을 모름) · `ENDED`(활동 종료) · `CLOSED`(모집 마감). 색 · 아이콘을 가를 때만 씁니다 |
| `label` | 굵게 쓰는 이름 |
| `value` | 이름 뒤의 값. 없을 수 있습니다 |
| `remaining` | 남은 날 · 시간(강조 색). 발견 목록에만 있습니다 |
| `spoken` | 화면 읽기에 넘기는 한 줄 |
| `minutesLeft` | 남은 분. 24시간 이하로 남았을 때만 있습니다 |

**글자는 코어가 정합니다.** 화면은 `label` · `value` · `remaining`을 받은 그대로 차례로 놓고, 글자를 잘라 내거나 다시 만들지 않습니다. `kind`나 `minutesLeft`로 글자를 따로 짓지 마세요(세 클라이언트의 글자가 어긋난 까닭이 그것입니다).

| 경우 | `discoverLine` | `feedLine` |
| --- | --- | --- |
| 모집 중, 마감 11월 24일 | `모집 마감` · `D-8` | `모집` · `23:59 마감` |
| 모집 중, 마감 오늘 17:00 | `모집 마감` · `4시간 19분 후` | `모집` · `17:00 마감` |
| 모집 중, 마감을 모름 | `모집 중` | 줄 없음 |
| 모집 예정, 시작 12월 1일 | `모집 시작` · `12월 1일 (화)` · `D-15` | `모집` · `00:00 시작` |
| 모집 예정, 시작을 모름 | `모집 예정` | 줄 없음 |
| 모집이 끝남, 활동 기간의 끝이 어제까지 | `활동 종료` | `활동 종료` |
| 모집이 끝남, 모집 마감을 앎 | `모집 마감` | `모집 마감` |
| 모집이 끝남, 둘 다 모름 | 줄 없음 | 줄 없음 |

남은 시간은 분으로 셉니다(초는 버립니다).

- 24시간을 넘으면 서울 달력의 날 수 `D-8`. 딱 24시간은 `24시간 후`입니다.
- 24시간 이하면 `4시간 19분 후`, 분이 0이면 `4시간 후`.
- 1시간 미만이면 `35분 후`. 마감 분(17:00 마감의 17:00:00~17:00:59)은 `0분 후`.
- 그 분이 지났으면(응답이 늦은 경우) `remaining`이 없습니다.
- 읽는 글은 `모집 마감, 마감까지 8일` · `모집 시작 12월 1일 (화), 시작까지 4시간 19분` · `모집 마감, 곧 마감`(0분).

줄은 `now`에 따라 바뀌므로 화면에 떠 있는 동안 1분마다 다시 계산하세요(지금 웹의 `useNow`, 앱의 분 단위 갱신 그대로).

## iOS

### 넣기

```sh
# 코어 저장소에서
scripts/vendor.sh ios ../dearby-ios
```

```
Vendor/DearbyCore/
  Package.swift                          SwiftPM 꾸러미(Swift 6 언어 모드)
  DearbyCoreFFI.xcframework/             기기(ios-arm64) · 시뮬레이터(ios-arm64_x86_64-simulator) 정적 라이브러리와 헤더
  Sources/DearbyCore/DearbyCore.swift    생성된 Swift 코드
  CORE_VERSION
```

### 프로젝트에 연결

1. Xcode에서 File → Add Package Dependencies… → Add Local… 로 `Vendor/DearbyCore`를 고르고, 제품 `DearbyCore`를 `Dearby` 타깃에 더합니다. `project.pbxproj`에는 `XCLocalSwiftPackageReference`(`relativePath = Vendor/DearbyCore`)와 `XCSwiftPackageProductDependency`(`productName = DearbyCore`)가 생기고, 타깃의 `packageProductDependencies`와 Frameworks 빌드 단계에 들어갑니다. 이미 있는 `GoogleSignIn-iOS`와 같은 자리입니다.
2. 생성된 코드를 앱 타깃의 폴더(`Dearby/`)에 넣지 마세요. 앱 타깃은 기본 격리가 `MainActor`라(`SWIFT_DEFAULT_ACTOR_ISOLATION`) 생성 코드가 통째로 `MainActor`에 묶입니다. 꾸러미로 두면 따로 컴파일되어 어느 격리에서든 부를 수 있습니다.
3. `Vendor/`는 `Dearby/` 밖이라 `swift-format lint`가 보지 않습니다.
4. 시뮬레이터 조각에는 arm64와 x86_64가 함께 들어 있어 `generic/platform=iOS Simulator` 빌드(두 구조를 함께 링크)가 그대로 됩니다. `67c9d08`에서 만든 묶음은 arm64뿐이라 앱에 `EXCLUDED_ARCHS[sdk=iphonesimulator*] = x86_64`를 넣어야 했습니다. 묶음을 다시 넣은 뒤에는 그 설정을 지워도 됩니다(두어도 빌드됩니다).

### 부르기

```swift
import DearbyCore

extension CalendarDay {
  var core: CalendarDate { CalendarDate(year: Int32(year), month: Int32(month), day: Int32(day)) }
}

extension ActivityMoment {
  var core: Moment {
    Moment(
      date: day.core,
      time: time.map { DearbyCore.ClockTime(hour: Int32($0.hour), minute: Int32($0.minute)) })
  }
}

let now = Int64(Date.now.timeIntervalSince1970)
let line = discoverLine(
  status: .open, from: activity.recruitment.from?.core, to: activity.recruitment.to?.core,
  periodEnd: activity.period.to?.day.core, now: now)
// line?.label "모집 마감", line?.remaining "D-8", line?.spoken "모집 마감, 마감까지 8일"
let heading = dayHeading(day: day.core, now: now)?.text  // "11월 19일 목요일"
```

- 앱에 같은 이름의 타입이 있으면 앱의 것이 먼저 잡힙니다(`ClockTime`, `RecruitmentStatus`). 코어의 것은 `DearbyCore.ClockTime`처럼 모듈 이름을 붙여 씁니다. 앱의 `RecruitmentStatus`는 `switch`로 `DearbyCore.RecruitmentStatus`(`.upcoming` · `.open` · `.closed`)로 바꿔 넘기고, 모르는 값이면 줄을 만들지 않습니다.
- `MemberImportVisibility`가 켜져 있어 코어를 쓰는 파일마다 `import DearbyCore`가 필요합니다.
- 타입은 모두 `Sendable` 값 타입이고 함수는 어느 격리에서든 부를 수 있습니다.
- 열거형의 경우 이름은 소문자로 시작하고(`LineKind.closing`), 오류의 경우만 대문자로 시작합니다(`HandleError.Length` · `.Character` · `.Dot`).

## Android

### 넣기

```sh
# 코어 저장소에서
scripts/vendor.sh android ../dearby-android
```

```
vendor/dearby-core/
  kotlin/io/wid/dearby/core/dearby_ffi.kt   생성된 Kotlin 코드(패키지 io.wid.dearby.core)
  jniLibs/arm64-v8a/libdearby_ffi.so
  jniLibs/armeabi-v7a/libdearby_ffi.so
  jniLibs/x86_64/libdearby_ffi.so           에뮬레이터용
  host/darwin-aarch64/libdearby_ffi.dylib   JVM 단위 테스트용(Apple 실리콘 Mac)
  CORE_VERSION
```

`.so`는 API 26(앱의 `minSdk`)에 맞춰 링크했고 16KB 쪽 크기 기기에서도 열립니다.

### 프로젝트에 연결

`app/build.gradle.kts`:

```kotlin
android {
    defaultConfig {
        // 필수: 코어의 .so가 있는 ABI만 APK에 싣는다(아래 "ABI")
        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
    }
    sourceSets {
        getByName("main") {
            kotlin.srcDir(rootProject.file("vendor/dearby-core/kotlin"))
            jniLibs.srcDir(rootProject.file("vendor/dearby-core/jniLibs"))
        }
    }
}

dependencies {
    // 생성된 코드가 JNA로 .so를 부른다. Android에서는 @aar이어야 libjnidispatch.so가 함께 들어간다
    // (버전 카탈로그를 쓰면 implementation(libs.jna) { artifact { type = "aar" } })
    implementation("net.java.dev.jna:jna:5.17.0@aar")
    // JVM 단위 테스트는 Mac용 네이티브가 든 jar가 필요하다
    testImplementation("net.java.dev.jna:jna:5.17.0")
}

// JVM 단위 테스트가 호스트용 라이브러리를 찾게 한다
tasks.withType<Test>().configureEach {
    systemProperty("jna.library.path", rootProject.file("vendor/dearby-core/host/darwin-aarch64").path)
}
```

버전은 `gradle/libs.versions.toml`에 `jna = "5.17.0"`으로 옮겨 적으세요.

`kotlin.srcDir` · `jniLibs.srcDir`는 AGP 9.5.1(dearby-android)에서 그대로 통하는 것을 확인했습니다.

**ABI(필수)**: `ndk.abiFilters`를 빼면 안 됩니다. JNA의 aar과 CameraX가 x86 · mips용 폴더도 APK에 넣는데, 코어의 `.so`는 arm64-v8a · armeabi-v7a · x86_64뿐입니다. 그 폴더가 APK에 있으면 그 ABI의 기기는 코어가 없는 쪽을 골라 코어를 처음 부를 때 `UnsatisfiedLinkError`로 죽습니다. 코어가 ABI를 더하거나 빼면 이 목록도 함께 바꿉니다.

`.editorconfig`(생성된 코드는 ktlint가 보지 않게, `ktlint 1.8.0`으로 확인했습니다):

```
[vendor/**]
ktlint = disabled
```

R8로 줄이는 빌드(`isMinifyEnabled = true`)를 켤 때는 `proguard-rules.pro`에 더합니다. 지금은 꺼져 있어 필요 없습니다.

```
-keep class com.sun.jna.** { *; }
-keep class * implements com.sun.jna.** { *; }
-keep class io.wid.dearby.core.** { *; }
-dontwarn java.awt.**
```

### 부르기

```kotlin
import io.wid.dearby.core.CalendarDate
import io.wid.dearby.core.ClockTime
import io.wid.dearby.core.Moment
import io.wid.dearby.core.discoverLine
import io.wid.dearby.core.RecruitmentStatus as CoreStatus

fun LocalDate.toCore() = CalendarDate(year, monthValue, dayOfMonth)
fun ActivityMoment.toCore() = Moment(date.toCore(), time?.let { ClockTime(it.hour, it.minute) })

val line = discoverLine(
    CoreStatus.OPEN, activity.recruitment.from?.toCore(), activity.recruitment.to?.toCore(),
    activity.period.to?.date?.toCore(), now.epochSecond,
)
// line?.label "모집 마감", line?.remaining "D-8", line?.spoken "모집 마감, 마감까지 8일"
```

- 열거형은 대문자입니다: `RecruitmentStatus.OPEN`, `LineKind.CLOSING`. 앱의 `RecruitmentStatus`와 이름이 같으니 `import … as CoreStatus`로 받습니다.
- 오류는 `HandleException.Length` · `.Character` · `.Dot`, `RepeatException.…`입니다.
- 첫 호출 때 `.so`를 엽니다(JNA).
- JVM 단위 테스트는 Apple 실리콘 Mac에서만 돕니다(CI 러너와 같습니다). 다른 기기에서 돌려야 하면 코어 저장소에서 `scripts/package-android.sh`를 그 기기에서 돌려 호스트용 라이브러리를 만듭니다.

## 웹

### 넣기

```sh
# 코어 저장소에서 (처음 한 번 scripts/tools.sh)
scripts/vendor.sh web ../dearby-web
```

```
vendor/dearby-core/
  index.js            불러오는 파일. 연결 코드(wasm-bindgen)와 WebAssembly 준비가 한 모듈에 있다
  index.d.ts          타입(Moment, ScheduleLine, 함수)
  dearby_wasm_bg.js   .wasm을 base64 글자로 적은 것(70KB → 글자 94KB)
  package.json        이름 @dearby/core
  CORE_VERSION
```

### 프로젝트에 연결

`tsconfig.json`의 `compilerOptions.paths`에 한 줄을 더합니다(파일이 아니라 폴더를 가리킵니다). Next(Turbopack)와 `tsc`가 함께 읽습니다. 설치 단계도 `next.config.ts` 설정도 필요 없습니다.

```json
"paths": {
  "@/*": ["./src/*"],
  "@dearby/core": ["./vendor/dearby-core"]
}
```

생성된 파일이라 검사에서 뺍니다: `.prettierignore`에 `vendor/`를 더하고, oxlint도 `vendor/`를 보지 않게 합니다.

### 부르기

서버 컴포넌트와 클라이언트 컴포넌트가 같은 줄로 불러 바로 호출합니다. 준비(`init`)를 기다리는 코드가 없습니다.

```tsx
import { discoverLine, dayHeading, type ScheduleLine } from '@dearby/core';

const now = Date.now() / 1000; // 초
const line = discoverLine(
  activity.recruitmentStatus,
  activity.recruitment.from, // 서버 응답의 { date, time } 그대로
  activity.recruitment.to,
  activity.period.to?.date,
  now,
);
// line?.label '모집 마감', line?.remaining 'D-8'
```

- 지금 웹이 쓰는 `nowMin`(서울 벽시계 분)에서는 `now = nowMin * 60 - 9 * 3600`입니다.
- 어떻게 되는가: `index.js`가 `.wasm`을 글자로 받아 모듈을 불러올 때 `await WebAssembly.instantiate`를 한 번 합니다(top-level await). 번들러가 이 모듈을 기다린 뒤에 불러온 쪽을 실행하므로, 불러온 쪽은 동기 함수로 씁니다. 파일을 따로 내려받지 않아 서버(Node)와 브라우저가 같은 코드로 돕니다.
- 다시 내보내도 됩니다: `export { discoverLine } from '@dearby/core'`처럼 통로 파일을 거쳐도, 감싸서 불러도 같습니다.
- 모듈 최상위에서 불러도 됩니다(`const HINT = handleHint()`). 다만 그 값은 불러올 때 한 번 정해지니 `now`를 받는 함수는 그릴 때 부르세요.
- 확인한 것: 작은 Next.js 16.4.5(Turbopack) 앱의 `next build` + `next start`와 `next dev`에서 서버 컴포넌트, 클라이언트 컴포넌트의 서버 렌더, 브라우저(Chrome)에서 마운트 뒤 호출. 다시 내보내는 꼴과 모듈 최상위 호출을 함께 봤고, dearby-web의 `/users/{핸들}`(아래 사고가 난 경로)도 다시 내보내는 꼴로 통과했습니다.
- **Edge 런타임(`proxy.ts`/미들웨어, `runtime = 'edge'`)에서는 부르지 마세요.** 글자에서 WebAssembly를 만드는 것이 막혀 있습니다. 지금 웹은 Node 런타임만 써서 해당 없습니다.
- 크기는 불러오는 화면의 자바스크립트에 gzip 46KB가 더해집니다(`.wasm` 39.5KB + 연결 코드 6KB). 코어를 부르는 화면에만 들어갑니다.
- 돌려받는 `ScheduleLine`은 평범한 객체라 서버 컴포넌트에서 클라이언트 컴포넌트로 그대로 넘길 수 있습니다.

## 왜 이렇게 묶었나

- **넣어 두고 커밋하기**: 세 저장소가 비공개라 릴리스 자산이나 패키지 저장소에서 받으려면 클라이언트의 CI와 개발 기기마다 인증이 필요합니다. 넣어 두면 클라이언트는 받은 그대로 빌드하고, 코어를 올린 변경이 클라이언트의 PR 하나로 보입니다. 값은 저장소가 커지는 것입니다: 코어를 올릴 때마다 iOS 7.6MB, Android 1.7MB, 웹 0.1MB가 기록에 쌓입니다. 부담이 되면 그때 iOS부터 git LFS나 릴리스 자산으로 옮깁니다.
- **iOS는 SwiftPM 꾸러미**: 앱 타깃의 기본 격리(`MainActor`)와 엄격한 동시성 설정에서 떼어 놓기 위해서입니다.
- **Android는 소스와 `.so`**: AAR을 만들려면 코어 저장소에 Gradle과 Android 플러그인이 있어야 합니다. 파일을 넣고 `sourceSets`로 가리키는 쪽이 가볍습니다.
- **웹은 글자로 넣은 `.wasm`**: `.wasm` 파일을 따로 두면 서버는 파일을 읽고 브라우저는 내려받는 두 갈래 코드와 번들러 설정이 필요하고, 부르는 쪽이 준비를 기다려야 합니다.

## 겪은 문제

### 웹: `67c9d08` 묶음은 다시 내보내면 서버 컴포넌트에서 죽는다

`CORE_VERSION`이 `commit=67c9d08…`인 묶음에서만 해당합니다. 그 묶음은 준비하는 모듈(`index.js`: top-level await + `export * from './dearby_wasm.js'`)과 함수를 가진 모듈(`dearby_wasm.js`)이 따로였습니다. 앱이 함수를 `export { … } from '@dearby/core'`로 다시 내보내면 Next 16.4(Turbopack)의 운영 빌드가 서버 컴포넌트 묶음에서 `dearby_wasm.js`의 함수를 부르는 모듈 안으로 복사해 넣고, 그 복사본의 `wasm` 변수는 준비된 적이 없어 `Cannot read properties of undefined (reading '__wbindgen_malloc')`로 500이 됩니다. 작은 앱에서는 같은 꼴로도 나지 않았고, dearby-web의 운영 빌드(`/users/{핸들}`)에서 재현했습니다.

- 그 묶음을 쓰는 동안: 이름 공간으로 받아 감싸 부릅니다(`import * as core from '@dearby/core'; export const f: typeof core.f = (...a) => core.f(...a)`). 다시 내보내기(`export { … } from`, `export * from`)와 모듈 최상위 호출은 쓰지 않습니다.
- 고친 것: 함수와 준비를 한 모듈(`index.js`)에 두어, 번들러가 함수를 어디로 옮기든 준비가 함께 갑니다. 묶음을 다시 넣으면 감싸는 코드는 그대로 두어도 되고 다시 내보내기로 바꿔도 됩니다.
- 코어 쪽에서 `packaging/web/init.js`를 고칠 때 준비 코드를 다른 파일로 빼거나 `export *`로 잇지 마세요. `packaging/web/check.mjs`가 이 모양을 검사합니다.
