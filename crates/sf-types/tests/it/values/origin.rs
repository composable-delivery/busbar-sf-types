//! [`Origin`]: an HTTPS scheme, host and port, by [`ORIGIN_PATTERN`].

use busbar_sf_types::values::{JoinOriginError, Origin, ParseOriginError, ORIGIN_PATTERN};
use proptest::prelude::*;
use serde_json::json;

#[test]
fn https_dns_names_and_ipv4_addresses_with_an_optional_port_are_origins() {
    for (text, written) in [
        (
            "https://example.my.salesforce.com",
            "https://example.my.salesforce.com",
        ),
        (
            "https://test.salesforce.com/",
            "https://test.salesforce.com",
        ),
        (
            "https://example--dev.sandbox.my.salesforce.com",
            "https://example--dev.sandbox.my.salesforce.com",
        ),
        ("https://10.0.0.1", "https://10.0.0.1"),
        ("https://192.168.1.255:8443", "https://192.168.1.255:8443"),
        (
            "https://login.example.com:65535",
            "https://login.example.com:65535",
        ),
        ("https://localhost:1", "https://localhost:1"),
    ] {
        let origin: Origin = text.parse().unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(origin.to_string(), written, "{text}");
        assert_eq!(String::from(origin.clone()), written);
        assert_eq!(origin.as_url().path(), "/");
        assert_eq!(
            serde_json::to_value(&origin).expect("writes"),
            json!(written)
        );
        assert_eq!(
            serde_json::from_value::<Origin>(json!(text)).ok(),
            Some(origin.clone())
        );
        assert_eq!(written.parse::<Origin>().ok(), Some(origin));
    }
}

#[test]
fn each_documented_refusal_has_its_error() {
    use ParseOriginError::{Credentials, Path, Scheme, Url};
    for (text, error) in [
        ("http://example.my.salesforce.com", Scheme),
        ("ftp://example.com", Scheme),
        ("https://user@example.com", Credentials),
        ("https://user:secret@example.com", Credentials),
        ("https://example.com/services", Path),
        ("https://example.com?q=1", Path),
        ("https://example.com/#top", Path),
        ("not a url", Url),
        ("", Url),
        // Refused by the pattern, after the URL parser accepted them.
        ("https://xn--mnchen-3ya.de", Url),
        ("https://m\u{fc}nchen.de", Url),
        ("https://[::1]", Url),
        ("https://[2001:db8::1]:443", Url),
        ("https://EXAMPLE.com", Url),
        ("HTTPS://example.com", Url),
        (" https://example.com", Url),
        ("https://example.com:0", Url),
        ("https://a\u{FEFF}b.com", Url),
    ] {
        assert_eq!(text.parse::<Origin>(), Err(error), "{text:?}");
        assert!(serde_json::from_value::<Origin>(json!(text)).is_err());
    }
}

#[test]
fn a_url_is_an_origin_only_with_https_a_host_and_the_path_slash() {
    let url = url::Url::parse("https://example.com").expect("a URL");
    assert!(Origin::try_from(url).is_ok());
    for (text, error) in [
        ("http://example.com", ParseOriginError::Scheme),
        ("https://u:p@example.com", ParseOriginError::Credentials),
        ("https://example.com/a", ParseOriginError::Path),
    ] {
        let url = url::Url::parse(text).expect("a URL");
        assert_eq!(Origin::try_from(url).err(), Some(error), "{text}");
    }
}

#[test]
fn url_with_and_join_keep_the_origins_host() {
    let origin: Origin = "https://example.my.salesforce.com:8443"
        .parse()
        .expect("an origin");
    let url = origin.url_with("/services/data", Some("q=1"));
    assert_eq!(
        url.as_str(),
        "https://example.my.salesforce.com:8443/services/data?q=1"
    );
    let request = http::Request::get("/services/data/v66.0/limits?x=1")
        .body(())
        .expect("a request");
    let joined = origin.join(request).expect("joins");
    assert_eq!(
        joined.uri(),
        "https://example.my.salesforce.com:8443/services/data/v66.0/limits?x=1"
    );
    for uri in [
        "https://other.example.com/x",
        "http://other.example.com",
        "*",
    ] {
        let request = http::Request::get(uri).body(()).expect("a request");
        assert_eq!(
            origin.join(request).err(),
            Some(JoinOriginError::NotOriginRelative),
            "{uri}"
        );
    }
    // `http` reads `//other.example.com/x` as a path; joined, the host is still the origin's.
    for uri in [
        "//other.example.com/x",
        "/..//other.example.com/x",
        "/@other.example.com",
    ] {
        let request = http::Request::get(uri).body(()).expect("a request");
        if let Ok(joined) = origin.join(request) {
            assert_eq!(
                joined.uri().authority().map(|a| a.as_str()),
                Some("example.my.salesforce.com:8443"),
                "{uri} -> {}",
                joined.uri()
            );
            assert_eq!(joined.uri().scheme_str(), Some("https"));
        }
    }
}

#[cfg(feature = "schemars")]
#[test]
fn its_schema_is_a_string_with_the_pattern() {
    let schema = serde_json::to_value(schemars::schema_for!(Origin)).expect("serializes");
    assert_eq!(schema["type"], "string", "{schema}");
    assert_eq!(schema["pattern"], ORIGIN_PATTERN);
}

proptest! {
    #[test]
    fn from_str_accepts_exactly_what_the_pattern_matches(
        host in "[a-zA-Z0-9.\\-]{0,12}(\\.[a-z0-9\\-]{1,6}){0,3}",
        port in proptest::option::of("[0-9]{1,6}"),
        slash in proptest::bool::ANY,
        scheme in prop_oneof![Just("https://"), Just("http://"), Just("HTTPS://")],
    ) {
        let text = format!(
            "{scheme}{host}{}{}",
            port.map(|p| format!(":{p}")).unwrap_or_default(),
            if slash { "/" } else { "" }
        );
        prop_assert_eq!(
            text.parse::<Origin>().is_ok(),
            crate::record_id::matches_pattern(ORIGIN_PATTERN, &text),
            "{:?}", text
        );
    }
}
