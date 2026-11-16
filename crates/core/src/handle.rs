//! 핸들 형식(`05-profile.md` "핸들"). 예약어와 사용 중인지는 서버가 본다.

pub const MIN_LENGTH: usize = 3;
pub const MAX_LENGTH: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleError {
    /// 3자보다 짧거나 20자보다 길다.
    Length,
    /// 영문 소문자, 숫자, 마침표, 밑줄이 아닌 글자가 있다.
    Character,
    /// 마침표가 처음이나 끝에 있거나 이어져 있다.
    Dot,
}

/// 핸들 칸 아래에 적는 형식 안내 한 줄.
pub const HINT: &str = "3~20자, 영문 소문자·숫자·밑줄·마침표";

/// 이미 저장할 모양인지(공백을 지우거나 소문자로 바꾸지 않고 본다). 입력 칸의 형식 검사에 쓴다.
pub fn is_valid(handle: &str) -> bool {
    normalize(handle).is_ok_and(|normalized| normalized == handle)
}

/// 입력을 저장할 모양으로 바꾼다: 앞뒤 공백을 지우고 소문자로 바꾼다. 대소문자를 가리지 않기 때문이다.
///
/// 앞의 `@`는 떼지 않는다. 핸들 값에는 `@`를 넣지 않으며, 넣으면 형식 오류다.
pub fn normalize(input: &str) -> Result<String, HandleError> {
    let handle = input.trim().to_ascii_lowercase();
    if !(MIN_LENGTH..=MAX_LENGTH).contains(&handle.chars().count()) {
        return Err(HandleError::Length);
    }
    if !handle
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_')
    {
        return Err(HandleError::Character);
    }
    if handle.starts_with('.') || handle.ends_with('.') || handle.contains("..") {
        return Err(HandleError::Dot);
    }
    Ok(handle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_and_lowercases() {
        assert_eq!(normalize("doyun").as_deref(), Ok("doyun"));
        assert_eq!(normalize("jihoo.p").as_deref(), Ok("jihoo.p"));
        assert_eq!(normalize("harin_j").as_deref(), Ok("harin_j"));
        assert_eq!(normalize("  Doyun ").as_deref(), Ok("doyun"));
        assert_eq!(normalize("a_1").as_deref(), Ok("a_1"));
    }

    #[test]
    fn valid_only_as_stored() {
        assert!(is_valid("doyun"));
        assert!(is_valid("a.b_1"));
        assert!(!is_valid("Doyun"));
        assert!(!is_valid(" doyun"));
        assert!(!is_valid("ab"));
        assert!(!is_valid("do..yun"));
        assert!(!is_valid("_.a."));
    }

    #[test]
    fn length() {
        assert_eq!(normalize("ab"), Err(HandleError::Length));
        assert_eq!(normalize(""), Err(HandleError::Length));
        assert_eq!(normalize(&"a".repeat(20)).map(|h| h.len()), Ok(20));
        assert_eq!(normalize(&"a".repeat(21)), Err(HandleError::Length));
    }

    #[test]
    fn characters() {
        assert_eq!(normalize("@doyun"), Err(HandleError::Character));
        assert_eq!(normalize("do-yun"), Err(HandleError::Character));
        assert_eq!(normalize("도윤도윤"), Err(HandleError::Character));
        assert_eq!(normalize("do yun"), Err(HandleError::Character));
    }

    #[test]
    fn dots() {
        assert_eq!(normalize(".doyun"), Err(HandleError::Dot));
        assert_eq!(normalize("doyun."), Err(HandleError::Dot));
        assert_eq!(normalize("do..yun"), Err(HandleError::Dot));
    }
}
