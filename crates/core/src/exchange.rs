//! 명함 교환 QR에 넣는 주소: `https://<웹 주소>/x#<코드>`.
//!
//! 코드는 주소의 조각(`#` 뒤)에 있어 브라우저가 서버에 보내지 않는다. 찍은 글은 믿을 수 없는 입력이라
//! 이 앱의 웹 주소이고 코드 모양일 때만 코드를 꺼낸다(다른 QR을 서버에 보내면 못 쓰는 코드로 세어진다).

/// QR을 찍어 들어오는 화면의 경로.
pub const PATH: &str = "/x";

const CODE_MIN_LENGTH: usize = 20;
const CODE_MAX_LENGTH: usize = 128;

/// QR에 넣는 주소. `web_origin`은 `https://dearby.wid.io.kr`처럼 경로가 없는 웹 주소다.
pub fn url(web_origin: &str, code: &str) -> String {
    format!("{}{PATH}#{code}", web_origin.trim().trim_end_matches('/'))
}

/// 코드 모양인지: URL에 그대로 쓰는 글자(영문 · 숫자 · `-` · `_`) 20~128자. 서버가 만드는 코드는 43자다.
pub fn is_code(text: &str) -> bool {
    (CODE_MIN_LENGTH..=CODE_MAX_LENGTH).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// 주소의 조각(`#코드` 또는 `코드`)에서 코드를 읽는다. 코드 모양이 아니면 없다.
pub fn code_from_fragment(fragment: &str) -> Option<&str> {
    let code = fragment.strip_prefix('#').unwrap_or(fragment);
    is_code(code).then_some(code)
}

/// 찍은 글에서 코드를 꺼낸다. `web_origin`과 호스트가 같은 `http(s)://…/x#<코드>`일 때만이다.
/// 사용자 정보(`user@`)나 쿼리(`?…`)가 붙은 주소는 받지 않는다. 포트는 가리지 않는다.
pub fn code_from_url<'a>(scanned: &'a str, web_origin: &str) -> Option<&'a str> {
    let (authority, rest) = split_authority(scanned.trim())?;
    let (origin_authority, _) = split_authority(web_origin.trim())?;
    if !host_of(authority)?.eq_ignore_ascii_case(host_of(origin_authority)?) {
        return None;
    }
    let (path, fragment) = rest.split_once('#')?;
    if path != PATH && path.strip_suffix('/') != Some(PATH) {
        return None;
    }
    is_code(fragment).then_some(fragment)
}

/// `scheme://authority` 뒤를 가른다: (authority, 경로부터 끝까지).
fn split_authority(text: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = text.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    Some(rest.split_at(end))
}

/// authority에서 포트를 뗀 호스트. 사용자 정보가 있거나 비었으면 없다.
fn host_of(authority: &str) -> Option<&str> {
    if authority.contains('@') {
        return None;
    }
    let host = match authority.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|b| b.is_ascii_digit()) => host,
        _ => authority,
    };
    (!host.is_empty()).then_some(host)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: &str = "https://dearby.wid.io.kr";
    const CODE: &str = "q1w2e3r4t5y6u7i8o9p0-_ABCDEFGHIJKLMNOPQRSTU";

    #[test]
    fn builds_the_url() {
        assert_eq!(CODE.len(), 43);
        assert_eq!(
            url(ORIGIN, CODE),
            format!("https://dearby.wid.io.kr/x#{CODE}")
        );
        assert_eq!(
            url("http://10.0.2.2:3000/", CODE),
            format!("http://10.0.2.2:3000/x#{CODE}")
        );
    }

    #[test]
    fn reads_back_what_it_builds() {
        assert_eq!(code_from_url(&url(ORIGIN, CODE), ORIGIN), Some(CODE));
        let spaced = format!("  HTTPS://Dearby.wid.io.kr/x/#{CODE}\n");
        assert_eq!(code_from_url(&spaced, ORIGIN), Some(CODE));
        // 포트는 가리지 않는다(로컬 개발 주소)
        let local = format!("http://localhost:3000/x#{CODE}");
        assert_eq!(code_from_url(&local, "http://localhost:3001"), Some(CODE));
    }

    #[test]
    fn rejects_other_urls() {
        let no = |text: &str| assert_eq!(code_from_url(text, ORIGIN), None, "{text}");
        no(CODE);
        no(&format!("https://evil.example/x#{CODE}"));
        no(&format!("https://dearby.wid.io.kr.evil.example/x#{CODE}"));
        no(&format!("https://dearby.wid.io.kr@evil.example/x#{CODE}"));
        no(&format!("https://evil.example@dearby.wid.io.kr/x#{CODE}"));
        no(&format!("https://dearby.wid.io.kr/y#{CODE}"));
        no(&format!("https://dearby.wid.io.kr/x/y#{CODE}"));
        no(&format!("https://dearby.wid.io.kr/x?next=1#{CODE}"));
        no(&format!("https://dearby.wid.io.kr#{CODE}"));
        no(&format!("dearby://dearby.wid.io.kr/x#{CODE}"));
        no(&format!("https://dearby.wid.io.kr/x#{CODE}#again"));
        no("https://dearby.wid.io.kr/x#short");
        no("https://dearby.wid.io.kr/x");
        no(&format!("https:///x#{CODE}"));
    }

    #[test]
    fn code_shape() {
        assert!(is_code(CODE));
        assert!(is_code(&"a".repeat(20)));
        assert!(!is_code(&"a".repeat(19)));
        assert!(is_code(&"a".repeat(128)));
        assert!(!is_code(&"a".repeat(129)));
        assert!(!is_code(&format!("{}+", "a".repeat(30))));
        assert!(!is_code(&"가".repeat(20)));
        assert_eq!(code_from_fragment(&format!("#{CODE}")), Some(CODE));
        assert_eq!(code_from_fragment(CODE), Some(CODE));
        assert_eq!(code_from_fragment("#"), None);
    }
}
