//! Finds the meeting in whatever was pasted: a link, a meeting number or a whole invitation.
use crate::Result;
use spareseat_shared::Platform;
use url::Url;

#[derive(Clone, PartialEq, Debug)]
pub struct Invite {
    pub platform: Platform,
    /// Where a browser joins this meeting.
    pub url: String,
    pub passcode: String,
}

pub fn read(text: &str) -> Result<Invite> {
    let passcode = passcode(text);
    for word in text.split(|c: char| c.is_whitespace() || "<>\"'()[]".contains(c)) {
        let word = word.trim_end_matches(['.', ',', ';']);
        let full = if word.contains("://") { word.to_owned() } else { format!("https://{word}") };
        if let Some(url) = Url::parse(&full).ok().filter(|u| u.scheme() == "https" || u.scheme() == "http")
            && let Some((platform, url)) = known(url)
        {
            return Ok(Invite { platform, url, passcode });
        }
    }
    let plain = text.trim();
    if meet_code(plain) {
        return Ok(Invite { platform: Platform::Meet, url: meet(plain), passcode });
    }
    // A Zoom meeting number is often written in groups: 123 4567 8901.
    let line = plain.lines().next().unwrap_or("");
    let digits: String = line.chars().filter(char::is_ascii_digit).collect();
    if (9..=11).contains(&digits.len()) && line.chars().all(|c| c.is_ascii_digit() || c == ' ' || c == '-') {
        return Ok(Invite { platform: Platform::Zoom, url: zoom("app.zoom.us", &digits, None), passcode });
    }
    Err("link".into())
}

fn on(host: &str, domain: &str) -> bool {
    host == domain || host.strip_suffix(domain).is_some_and(|h| h.ends_with('.'))
}
fn known(u: Url) -> Option<(Platform, String)> {
    let host = u.host_str()?.to_lowercase();
    let mut parts = u.path_segments()?;
    if host == "meet.google.com" {
        let first = parts.next()?;
        return match first {
            "lookup" => Some((Platform::Meet, format!("https://meet.google.com/lookup/{}?hl=en", parts.next()?))),
            code if meet_code(code) => Some((Platform::Meet, meet(code))),
            _ => None,
        };
    }
    if ["teams.microsoft.com", "teams.live.com", "teams.microsoft.us", "teams.cloud.microsoft"].iter().any(|d| on(&host, d)) {
        if !(u.path().contains("meet") || u.query().is_some_and(|q| q.contains("meetup-join"))) {
            return None;
        }
        let mut u = u;
        let _ = u.set_scheme("https");
        // Without this the page tries to open the Teams app first.
        u.query_pairs_mut().append_pair("msLaunch", "false").append_pair("suppressPrompt", "true");
        return Some((Platform::Teams, u.into()));
    }
    let gov = on(&host, "zoomgov.com");
    if gov || on(&host, "zoom.us") {
        let id = parts.find(|p| (9..=11).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))?.to_owned();
        let pwd = u.query_pairs().find(|(k, _)| k == "pwd").map(|(_, v)| v.into_owned());
        return Some((Platform::Zoom, zoom(if gov { "www.zoomgov.com" } else { "app.zoom.us" }, &id, pwd.as_deref())));
    }
    None
}
fn meet_code(s: &str) -> bool {
    let p: Vec<_> = s.split('-').collect();
    p.len() == 3 && p.iter().map(|x| x.len()).eq([3, 4, 3]) && s.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-')
}
fn meet(code: &str) -> String {
    format!("https://meet.google.com/{}?hl=en", code.to_lowercase())
}
fn zoom(host: &str, id: &str, pwd: Option<&str>) -> String {
    let mut u = Url::parse(&format!("https://{host}/wc/{id}/join")).expect("a fixed address");
    if let Some(p) = pwd {
        u.query_pairs_mut().append_pair("pwd", p);
    }
    u.into()
}
/// The code after "Passcode:" in an invitation, in any of the six languages.
fn passcode(text: &str) -> String {
    const WORDS: [&str; 10] =
        ["passcode", "password", "رمز المرور", "código de acesso", "senha", "código de acceso", "contraseña", "code secret", "mot de passe", "kenncode"];
    for line in text.lines() {
        let Some((key, value)) = line.split_once([':', '：']) else { continue };
        let key = key.to_lowercase();
        if WORDS.iter().any(|w| key.contains(w)) && !key.contains("http") {
            return value.split_whitespace().next().unwrap_or("").to_owned();
        }
    }
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn url(s: &str) -> String {
        read(s).unwrap().url
    }
    #[test]
    fn meet() {
        assert_eq!(url("meet.google.com/abc-defg-hij"), "https://meet.google.com/abc-defg-hij?hl=en");
        assert_eq!(url("Join: https://meet.google.com/abc-defg-hij?authuser=1."), "https://meet.google.com/abc-defg-hij?hl=en");
        assert_eq!(url(" ABC-defg-hij "), "https://meet.google.com/abc-defg-hij?hl=en");
        assert!(read("https://meet.google.com/landing").is_err());
    }
    #[test]
    fn teams() {
        for link in [
            "https://teams.microsoft.com/l/meetup-join/19%3ameeting_x%40thread.v2/0?context=%7b%22Tid%22%3a%221%22%7d",
            "https://teams.microsoft.com/meet/2345678901234?p=AbCd",
            "https://teams.live.com/meet/9312345678901?p=x",
        ] {
            let i = read(&format!("Join the meeting now <{link}>")).unwrap();
            assert_eq!(i.platform, Platform::Teams);
            assert!(i.url.starts_with(link) && i.url.contains("msLaunch=false"), "{}", i.url);
        }
        assert!(read("https://teams.microsoft.com/downloads").is_err());
    }
    #[test]
    fn zoom() {
        assert_eq!(url("https://us02web.zoom.us/j/81234567890?pwd=a%2Bb#success"), "https://app.zoom.us/wc/81234567890/join?pwd=a%2Bb");
        assert_eq!(url("https://app.zoom.us/wc/81234567890/start"), "https://app.zoom.us/wc/81234567890/join");
        assert_eq!(url("812 3456 7890"), "https://app.zoom.us/wc/81234567890/join");
        let i = read("Join Zoom Meeting\nhttps://zoom.us/j/123456789\n\nMeeting ID: 123 456 789\nPasscode: 9Xy2 \n").unwrap();
        assert_eq!((i.url.as_str(), i.passcode.as_str()), ("https://app.zoom.us/wc/123456789/join", "9Xy2"));
    }
    #[test]
    fn others() {
        for bad in ["", "hello", "https://example.com/j/81234567890", "https://zoom.us.example.com/j/81234567890", "https://notzoom.us/j/81234567890", "javascript:alert(1)"] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }
}
