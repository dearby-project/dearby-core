//! 모집 기간(`02-states-policies.md` "모집 기간"). 저장하는 상태가 아니라 날짜와 정원으로 계산한다.

/// 모집 구분.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecruitmentStatus {
    /// 모집 예정: 모집 시작 전. 신청할 수 없다.
    Upcoming,
    /// 모집 중: 모집 시작과 마감 사이이고 정원이 남았다.
    Open,
    /// 모집 마감: 마감이 지났거나 정원이 찼다.
    Closed,
}

/// 모집 구분을 계산하는 데 드는 값. 시각은 1970-01-01T00:00:00Z부터의 초다.
#[derive(Clone, Copy, Debug)]
pub struct Recruitment {
    /// 모집 시작. 비우면 공개하는 즉시 모집을 시작한다.
    pub opens_at: Option<i64>,
    /// 모집 마감. 비우면 활동이 시작할 때 마감한다.
    pub closes_at: Option<i64>,
    /// 활동의 시작. 이벤트는 시작 일시, 프로그램은 시작일의 첫 순간.
    pub starts_at: i64,
    /// 정원. 비우면 제한이 없다.
    pub capacity: Option<u32>,
    /// 확정된 신청 수.
    pub confirmed: u32,
}

impl Recruitment {
    /// 모집이 끝나는 시각.
    pub fn closing_time(&self) -> i64 {
        self.closes_at.unwrap_or(self.starts_at)
    }

    /// 정원이 찼는지.
    pub fn is_full(&self) -> bool {
        self.capacity
            .is_some_and(|capacity| self.confirmed >= capacity)
    }

    /// `now`의 모집 구분.
    ///
    /// 정원이 차서 마감된 활동은 자리가 나면 다시 모집 중이 되는데, 마감 시각이 지나지 않았을 때만이다.
    /// 그래서 마감 시각을 정원보다 먼저 본다.
    pub fn status(&self, now: i64) -> RecruitmentStatus {
        if self.opens_at.is_some_and(|opens_at| now < opens_at) {
            RecruitmentStatus::Upcoming
        } else if now >= self.closing_time() || self.is_full() {
            RecruitmentStatus::Closed
        } else {
            RecruitmentStatus::Open
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: i64 = 1_000_000;

    fn base() -> Recruitment {
        Recruitment {
            opens_at: Some(START - 1_000),
            closes_at: Some(START - 100),
            starts_at: START,
            capacity: None,
            confirmed: 0,
        }
    }

    #[test]
    fn follows_the_period() {
        let recruitment = base();
        assert_eq!(
            recruitment.status(START - 1_001),
            RecruitmentStatus::Upcoming
        );
        assert_eq!(recruitment.status(START - 1_000), RecruitmentStatus::Open);
        assert_eq!(recruitment.status(START - 101), RecruitmentStatus::Open);
        assert_eq!(recruitment.status(START - 100), RecruitmentStatus::Closed);
    }

    #[test]
    fn empty_dates_open_at_once_and_close_when_the_activity_starts() {
        let recruitment = Recruitment {
            opens_at: None,
            closes_at: None,
            ..base()
        };
        assert_eq!(recruitment.status(0), RecruitmentStatus::Open);
        assert_eq!(recruitment.status(START - 1), RecruitmentStatus::Open);
        assert_eq!(recruitment.status(START), RecruitmentStatus::Closed);
    }

    #[test]
    fn may_keep_recruiting_after_the_activity_starts() {
        let recruitment = Recruitment {
            closes_at: Some(START + 500),
            ..base()
        };
        assert_eq!(recruitment.status(START + 499), RecruitmentStatus::Open);
        assert_eq!(recruitment.status(START + 500), RecruitmentStatus::Closed);
    }

    #[test]
    fn full_capacity_closes_and_a_freed_seat_reopens() {
        let full = Recruitment {
            capacity: Some(30),
            confirmed: 30,
            ..base()
        };
        assert_eq!(full.status(START - 500), RecruitmentStatus::Closed);
        let freed = Recruitment {
            confirmed: 29,
            ..full
        };
        assert_eq!(freed.status(START - 500), RecruitmentStatus::Open);
        // 마감 시각이 지났으면 자리가 나도 다시 열리지 않는다
        assert_eq!(freed.status(START - 100), RecruitmentStatus::Closed);
    }

    #[test]
    fn upcoming_wins_over_full() {
        let recruitment = Recruitment {
            capacity: Some(0),
            ..base()
        };
        assert_eq!(
            recruitment.status(START - 2_000),
            RecruitmentStatus::Upcoming
        );
    }
}
