use std::cell::RefCell;
#[cfg(unix)]
use std::fs;
use std::net::IpAddr;

use hash_gordon_core::Target;

#[cfg(unix)]
use super::Desk;
use crate::Error;
#[cfg(unix)]
use crate::online::fetched;
use crate::online::{LookUp, Page, followed, look_up};

fn somewhere(target: &Target) -> Result<Vec<IpAddr>, Error> {
    let named = !target.host.is_empty();
    let found = vec![IpAddr::from([1, 1, 1, 1]), IpAddr::from([9, 9, 9, 9])];
    named.then_some(found).ok_or(Error::NotHttps)
}

#[test]
fn a_redirect_is_followed_pinned_and_bounded() {
    let asked = RefCell::new(Vec::new());
    let page = followed("https://a.example/", &somewhere, &|url, pin| {
        asked.borrow_mut().push(pin.to_owned());
        Ok(match url {
            "https://a.example/" => Page::Moved("https://b.example:8443/x".to_owned()),
            _ => Page::Body("there".to_owned()),
        })
    });
    assert_eq!(page.expect("followed"), Some("there".to_owned()));
    let pins = ["a.example:443:1.1.1.1,9.9.9.9", "b.example:8443:1.1.1.1,9.9.9.9"];
    assert_eq!(asked.into_inner(), pins, "pinned to what was checked");
}

#[test]
fn redirects_stop_and_never_leave_the_public_internet() {
    let count = RefCell::new(0);
    let looping = followed("https://a.example/", &somewhere, &|url, _| {
        *count.borrow_mut() += 1;
        Ok(Page::Moved(url.to_owned()))
    });
    assert!(matches!(looping, Err(Error::TooManyRedirects)), "loop");
    assert_eq!(count.into_inner(), 6, "the first and five redirects");
    for next in ["http://a.example/", "https://u:p@a.example/"] {
        let moved =
            followed("https://a.example/", &somewhere, &|_, _| Ok(Page::Moved(next.to_owned())));
        assert!(moved.is_err(), "{next}");
    }
}

#[test]
fn an_address_off_the_public_internet_is_never_fetched() {
    let mixed = |_: &Target| Ok(vec![IpAddr::from([1, 1, 1, 1]), IpAddr::from([127, 0, 0, 1])]);
    let none = |_: &Target| Ok(Vec::new());
    let both: [LookUp<'_>; 2] = [&mixed, &none];
    for look_up in both {
        let page = followed("https://a.example/", look_up, &|_, _| Ok(Page::Missing));
        assert!(matches!(page, Err(Error::NotPublic(_))), "refused");
    }
    let local = crate::online::web("https://127.0.0.1:9/");
    assert!(matches!(local, Err(Error::NotPublic(_))), "loopback");
}

#[cfg(unix)]
#[test]
fn what_curl_says_is_read_by_its_status() {
    let desk = Desk::new();
    let script = desk.path("fake");
    for (body, expected) in [
        ("printf 'page\\n200 '", Ok(Page::Body("page".to_owned()))),
        ("printf 'gone\\n404 '", Ok(Page::Missing)),
        ("printf '\\n302 https://x/y'", Ok(Page::Moved("https://x/y".to_owned()))),
        ("printf '\\n302 '", Err("the server answered 302".to_owned())),
        ("printf 'no\\n500 '", Err("the server answered 500".to_owned())),
        ("echo broken >&2; exit 7", Err("broken".to_owned())),
        (":", Err("curl said nothing".to_owned())),
    ] {
        fs::write(&script, body).expect("written");
        let mut curl = std::process::Command::new("sh");
        curl.arg(&script);
        let said = fetched(curl, "https://x", "x:443:1.1.1.1").map_err(|why| why.to_string());
        assert_eq!(said, expected, "{body}");
    }
}

#[test]
fn a_name_is_looked_up_as_addresses() {
    let target = Target { host: "127.0.0.1".to_owned(), port: 443 };
    assert_eq!(look_up(&target).expect("found"), [IpAddr::from([127, 0, 0, 1])], "itself");
}
