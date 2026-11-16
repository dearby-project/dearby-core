//! 서버가 주는 날짜와 시각. 서울의 달력 날짜와 벽시계 시각이고, 시각은 모를 수 있다(서버는 모르는 시각을 채우지 않는다).

use crate::date::{Date, KST_OFFSET_SECONDS};

/// 24시간제 벽시계 시각(`17:00`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClockTime {
    pub hour: u8,
    pub minute: u8,
}

impl ClockTime {
    /// 시각이 없는 시작은 그날 00:00으로 본다.
    pub const START_OF_DAY: ClockTime = ClockTime { hour: 0, minute: 0 };
    /// 시각이 없는 마감은 그날 23:59로 본다.
    pub const END_OF_DAY: ClockTime = ClockTime {
        hour: 23,
        minute: 59,
    };

    /// 0~23시, 0~59분일 때만 만든다.
    pub fn new(hour: u8, minute: u8) -> Option<ClockTime> {
        (hour < 24 && minute < 60).then_some(ClockTime { hour, minute })
    }

    /// 서버 모양 `HH:mm`만 읽는다.
    pub fn parse(text: &str) -> Option<ClockTime> {
        let (hour, minute) = text.split_once(':')?;
        if hour.len() != 2
            || minute.len() != 2
            || !text.bytes().all(|b| b == b':' || b.is_ascii_digit())
        {
            return None;
        }
        ClockTime::new(hour.parse().ok()?, minute.parse().ok()?)
    }

    /// `17:00`
    pub fn text(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
}

/// 모르는 시각을 무엇으로 볼지: 시작이면 00:00, 마감이면 23:59.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    Start,
    End,
}

/// 날짜와(알면) 시각.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub date: Date,
    pub time: Option<ClockTime>,
}

impl Moment {
    /// 시각. 모르면 채운 시각이다.
    pub fn time_or(self, fill: Fill) -> ClockTime {
        self.time.unwrap_or(match fill {
            Fill::Start => ClockTime::START_OF_DAY,
            Fill::End => ClockTime::END_OF_DAY,
        })
    }

    /// 그 분이 시작하는 시각(1970-01-01T00:00:00Z부터의 초).
    pub fn epoch_seconds(self, fill: Fill) -> i64 {
        let time = self.time_or(fill);
        self.date
            .to_epoch_seconds(time.hour, time.minute, KST_OFFSET_SECONDS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_text() {
        assert_eq!(ClockTime::parse("17:00"), ClockTime::new(17, 0));
        assert_eq!(ClockTime::parse("09:05").unwrap().text(), "09:05");
        assert_eq!(ClockTime::parse("24:00"), None);
        assert_eq!(ClockTime::parse("9:05"), None);
        assert_eq!(ClockTime::parse("09:60"), None);
        assert_eq!(ClockTime::parse("+9:05"), None);
        assert_eq!(ClockTime::parse("17:00:00"), None);
    }

    #[test]
    fn unknown_time_is_filled() {
        let moment = Moment {
            date: Date::new(2026, 11, 19).unwrap(),
            time: None,
        };
        assert_eq!(moment.time_or(Fill::Start).text(), "00:00");
        assert_eq!(moment.time_or(Fill::End).text(), "23:59");
        assert_eq!(
            moment.epoch_seconds(Fill::End) - moment.epoch_seconds(Fill::Start),
            (23 * 60 + 59) * 60
        );
        let known = Moment {
            time: ClockTime::new(17, 0),
            ..moment
        };
        assert_eq!(known.time_or(Fill::End).text(), "17:00");
    }
}
