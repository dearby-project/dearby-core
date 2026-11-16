//! Dearby 클라이언트(웹 · 어드민 · iOS · Android)가 함께 쓰는 규칙 계산.
//!
//! 규칙의 기준은 계약 문서(`dearby-contracts`)다. 이 크레이트는 화면도 통신도 모르고,
//! 값을 받아 값을 돌려주는 순수한 함수만 둔다. 플랫폼별 연결은 `dearby-ffi`(Swift · Kotlin)와
//! `dearby-wasm`(웹)이 한다.

pub mod date;
pub mod dday;
pub mod exchange;
pub mod handle;
pub mod moment;
pub mod progress;
pub mod recruitment;
pub mod recurrence;
pub mod schedule_line;

pub use date::{Date, Weekday, KST_OFFSET_SECONDS};
pub use moment::{ClockTime, Fill, Moment};
