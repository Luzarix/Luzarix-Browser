//! Cookie text: our JSON, the exports of cookie extensions and automation tools, Netscape `cookies.txt`.

use lb_api::methods::cookies::cookie::{Cookie, CookieFormat, CookiePriority, SameSite};
use lb_formats::cookie_text::{parse, write};

fn cookie(name: &str, domain: &str) -> Cookie {
    Cookie {
        name: name.into(),
        value: "v".into(),
        domain: domain.into(),
        path: "/".into(),
        expires: None,
        http_only: false,
        secure: false,
        same_site: SameSite::Unspecified,
        priority: CookiePriority::Medium,
        partition_key: None,
        created: None,
        last_access: None,
    }
}

#[test]
fn our_json_comes_back_as_it_was_written() {
    let mut sign_in = cookie("sid", ".shop.example");
    sign_in.expires = Some(1_900_000_000.0);
    sign_in.http_only = true;
    sign_in.secure = true;
    sign_in.same_site = SameSite::Lax;
    sign_in.partition_key = Some("https://news.example".into());
    let cookies = vec![sign_in, cookie("theme", "shop.example")];
    let text = write(&cookies, CookieFormat::Json);
    let parsed = parse(&text, CookieFormat::Json).expect("our JSON reads");
    assert_eq!(parsed.cookies, cookies);
    assert!(parsed.skipped.is_empty());
}

#[test]
fn extension_exports_are_read_with_their_field_names() {
    let text = r#"[
      {"domain": "shop.example", "hostOnly": false, "name": "sid", "value": "1", "path": "/",
       "expirationDate": 1900000000.5, "httpOnly": true, "secure": true, "sameSite": "no_restriction",
       "session": false, "storeId": "0"},
      {"domain": ".shop.example", "hostOnly": true, "name": "lang", "value": "en", "session": true,
       "expirationDate": 1900000000, "sameSite": "Strict", "partitionKey": {"topLevelSite": "https://a.example"}},
      {"domain": "shop.example", "name": "pptr", "value": "x", "expires": -1, "sameSite": "None", "priority": "High"},
      {"name": "nodomain", "value": "x"},
      {"domain": "shop.example", "name": "odd", "sameSite": "sometimes"},
      "not an object"
    ]"#;
    let parsed = parse(text, CookieFormat::Json).expect("the list reads");
    let [sid, lang, pptr] = &parsed.cookies[..] else {
        panic!("three cookies: {parsed:?}")
    };
    assert_eq!(
        (sid.domain.as_str(), sid.expires, sid.http_only),
        (".shop.example", Some(1_900_000_000.5), true)
    );
    assert_eq!(sid.same_site, SameSite::NoRestriction);
    assert_eq!((lang.domain.as_str(), lang.expires), ("shop.example", None));
    assert_eq!(lang.partition_key.as_deref(), Some("https://a.example"));
    assert_eq!(
        (pptr.expires, pptr.same_site, pptr.priority),
        (None, SameSite::NoRestriction, CookiePriority::High)
    );
    let entries: Vec<usize> = parsed.skipped.iter().map(|s| s.entry).collect();
    assert_eq!(entries, [4, 5, 6]);
}

#[test]
fn json_text_that_does_not_parse_is_an_error_and_an_object_with_cookies_is_a_list() {
    assert!(parse("{not json", CookieFormat::Json).is_err());
    let parsed = parse(
        r#"{"cookies": [{"domain": "a.example", "name": "n", "value": "v"}]}"#,
        CookieFormat::Json,
    )
    .expect("reads");
    assert_eq!(parsed.cookies, [cookie("n", "a.example")]);
}

#[test]
fn netscape_lines_keep_http_only_and_skip_comments() {
    let text = "# Netscape HTTP Cookie File\r\n\
                \r\n\
                .shop.example\tTRUE\t/\tTRUE\t1900000000\tsid\tabc\r\n\
                #HttpOnly_shop.example\tFALSE\t/cart\tFALSE\t0\ttoken\tt=1\r\n\
                shop.example\tTRUE\t/\tFALSE\t0\tempty\r\n\
                shop.example\tMAYBE\t/\tFALSE\t0\tbad\tx\r\n\
                too\tfew\r\n";
    let parsed = parse(text, CookieFormat::Netscape).expect("netscape always reads");
    let [sid, token, empty] = &parsed.cookies[..] else {
        panic!("three cookies: {parsed:?}")
    };
    assert_eq!(
        (sid.domain.as_str(), sid.secure, sid.expires),
        (".shop.example", true, Some(1_900_000_000.0))
    );
    assert_eq!(
        (token.domain.as_str(), token.path.as_str(), token.http_only),
        ("shop.example", "/cart", true)
    );
    assert_eq!((token.value.as_str(), token.expires), ("t=1", None));
    assert_eq!(
        (empty.domain.as_str(), empty.value.as_str()),
        (".shop.example", "")
    );
    let entries: Vec<usize> = parsed.skipped.iter().map(|s| s.entry).collect();
    assert_eq!(entries, [6, 7]);
}

#[test]
fn netscape_text_comes_back_as_it_was_written() {
    let mut token = cookie("token", "shop.example");
    token.http_only = true;
    token.expires = Some(1_900_000_000.0);
    let cookies = vec![cookie("sid", ".shop.example"), token];
    let text = write(&cookies, CookieFormat::Netscape);
    assert!(text.contains("#HttpOnly_shop.example\tFALSE\t/\tFALSE\t1900000000\ttoken\tv\n"));
    assert_eq!(
        parse(&text, CookieFormat::Netscape).expect("reads").cookies,
        cookies
    );
}
