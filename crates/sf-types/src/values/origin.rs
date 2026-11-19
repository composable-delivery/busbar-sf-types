//! The scheme, host and port a request is sent to.

use std::fmt;
use std::str::FromStr;

/// The JSON Schema pattern of an [`Origin`]'s text, and the grammar its [`FromStr`] checks.
///
/// It is `https://`, a host, an optional `:port` and an optional `/`:
///
/// | Part | Grammar |
/// |---|---|
/// | host | a DNS name or an IPv4 address |
/// | DNS name | labels joined by `.`, each one or more of `a`–`z`, `0`–`9` and `-`, none starting with `xn--`, the last starting with a letter |
/// | IPv4 address | four decimal numbers 0 to 255 joined by `.`, without a leading zero |
/// | port | 1 to 65535, without a leading zero |
///
/// A label starting with `xn--` is refused because the URL parser refuses one that is not valid
/// Punycode; an upper-case letter is refused because the parser writes it in lower case. No
/// character of category `Cc`, `Cf` or `Z` can appear.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::{Origin, TextPattern, ORIGIN_PATTERN};
///
/// static ORIGIN: TextPattern = TextPattern::new(ORIGIN_PATTERN);
///
/// for text in ["https://example--dev.sandbox.my.salesforce.com", "https://a\u{FEFF}b"] {
///     assert_eq!(ORIGIN.is_match(text), text.parse::<Origin>().is_ok());
/// }
/// ```
pub const ORIGIN_PATTERN: &str = r"^https://(?:(?:(?:[a-wyz0-9-][a-z0-9-]*|x(?:[a-mo-z0-9-][a-z0-9-]*|n(?:[a-z0-9][a-z0-9-]*|-(?:[a-z0-9][a-z0-9-]*)?)?)?)\.)*(?:[a-wyz][a-z0-9-]*|x(?:[a-mo-z0-9-][a-z0-9-]*|n(?:[a-z0-9][a-z0-9-]*|-(?:[a-z0-9][a-z0-9-]*)?)?)?)|(?:(?:25[0-5]|2[0-4][0-9]|1[0-9]{2}|[1-9]?[0-9])\.){3}(?:25[0-5]|2[0-4][0-9]|1[0-9]{2}|[1-9]?[0-9]))(?::(?:[1-9][0-9]{0,3}|[1-5][0-9]{4}|6[0-4][0-9]{3}|65[0-4][0-9]{2}|655[0-2][0-9]|6553[0-5]))?/?$";

/// The grammar [`Origin`]'s [`FromStr`] checks.
static ORIGIN: super::TextPattern = super::TextPattern::new(ORIGIN_PATTERN);

#[cfg(doc)]
use super::TextPattern;

/// The HTTPS scheme, host and port of a Salesforce org or login server.
///
/// An org's instance URL, such as `https://example.my.salesforce.com`, and a login URL, such as
/// `https://test.salesforce.com`, are origins. An origin has no path other than `/`, no query, no
/// fragment and no user name or password.
///
/// Its text, as [`FromStr`] and deserialization read it and as `Display` and serialization
/// write it, is `https://`, then a host and an optional `:port`, then an optional `/`, by the
/// grammar of [`ORIGIN_PATTERN`]. The host is a DNS name of lower-case ASCII labels or an IPv4
/// address; an IPv6 address, an internationalized name and an upper-case letter are refused. Its [`FromStr`]
/// accepts exactly the texts that pattern matches, by the rule of
/// [`TextPattern`](super::TextPattern), and its JSON Schema is a string with that pattern.
///
/// [`Origin::join`] puts an origin in front of the origin-relative URI that
/// `busbar-sf-client`'s `Operation::to_request` renders.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::Origin;
///
/// let origin: Origin = "https://example.my.salesforce.com".parse()?;
/// assert_eq!(origin.to_string(), "https://example.my.salesforce.com");
/// # Ok::<(), busbar_sf_types::values::ParseOriginError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "String", into = "String")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schemars", schemars(extend("pattern" = ORIGIN_PATTERN)))]
pub struct Origin {
    url: url::Url,
    /// The host and port of `url`, as [`Origin::join`] writes them into a URI.
    authority: http::uri::Authority,
}

impl Origin {
    /// Returns the origin as a URL whose path is `/`.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::values::Origin;
    ///
    /// let origin: Origin = "https://test.salesforce.com".parse()?;
    /// assert_eq!(origin.as_url().host_str(), Some("test.salesforce.com"));
    /// # Ok::<(), busbar_sf_types::values::ParseOriginError>(())
    /// ```
    #[must_use]
    pub fn as_url(&self) -> &url::Url {
        &self.url
    }

    /// Returns the absolute URL of `path` and `query` at this origin; the host of the result
    /// is always this origin's.
    ///
    /// `busbar-sf-client`'s `url_for(&ApiPath)` is this, given the path's parts.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::values::Origin;
    ///
    /// let origin: Origin = "https://example.my.salesforce.com".parse()?;
    /// assert_eq!(
    ///     origin.url_with("/services/data/v66.0/limits", None).as_str(),
    ///     "https://example.my.salesforce.com/services/data/v66.0/limits"
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn url_with(&self, path: &str, query: Option<&str>) -> url::Url {
        let mut url = self.url.clone();
        url.set_path(path);
        url.set_query(query);
        url
    }

    /// Returns `request` with this origin put in front of its URI.
    ///
    /// The request's URI must be origin-relative: a path, with an optional query, and no scheme
    /// or host. A sender calls this before it attaches a credential, so the secret is attached
    /// to a request whose destination is already fixed.
    ///
    /// # Examples
    ///
    /// ```
    /// use busbar_sf_types::values::Origin;
    ///
    /// let origin: Origin = "https://example.my.salesforce.com".parse()?;
    /// let request = http::Request::get("/services/data/v66.0/limits").body(())?;
    /// let request = origin.join(request)?;
    /// assert_eq!(
    ///     request.uri(),
    ///     "https://example.my.salesforce.com/services/data/v66.0/limits"
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`JoinOriginError::NotOriginRelative`] when the request's URI has a scheme or a
    /// host, or does not start with `/`.
    pub fn join<B>(&self, request: http::Request<B>) -> Result<http::Request<B>, JoinOriginError> {
        let (mut parts, body) = request.into_parts();
        let uri = parts.uri;
        let is_origin_relative =
            uri.scheme().is_none() && uri.authority().is_none() && uri.path().starts_with('/');
        if !is_origin_relative {
            return Err(JoinOriginError::NotOriginRelative);
        }
        let mut uri_parts = uri.into_parts();
        uri_parts.scheme = Some(http::uri::Scheme::HTTPS);
        uri_parts.authority = Some(self.authority.clone());
        parts.uri =
            http::Uri::from_parts(uri_parts).map_err(|_| JoinOriginError::NotOriginRelative)?;
        Ok(http::Request::from_parts(parts, body))
    }
}

impl fmt::Display for Origin {
    /// Writes the origin without a trailing slash, such as `https://test.salesforce.com`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "https://{}", self.authority)
    }
}

impl TryFrom<url::Url> for Origin {
    type Error = ParseOriginError;

    /// Accepts an `https` URL with a host, an optional port, the path `/` and nothing else.
    fn try_from(url: url::Url) -> Result<Self, Self::Error> {
        if url.scheme() != "https" {
            return Err(ParseOriginError::Scheme);
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err(ParseOriginError::Credentials);
        }
        if url.path() != "/" || url.query().is_some() || url.fragment().is_some() {
            return Err(ParseOriginError::Path);
        }
        let host = url.host_str().ok_or(ParseOriginError::Url)?;
        let authority = match url.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_owned(),
        };
        let authority = authority
            .parse::<http::uri::Authority>()
            .map_err(|_| ParseOriginError::Url)?;
        Ok(Self { url, authority })
    }
}

impl FromStr for Origin {
    type Err = ParseOriginError;

    /// Parses the text form the type's doc states, refusing first what the URL holds that an
    /// origin may not (a scheme other than `https`, credentials, a path), then any other text
    /// that [`ORIGIN_PATTERN`] does not match, such as an upper-case scheme, surrounding white
    /// space or an IPv6 address.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let url = url::Url::parse(text).map_err(|_| ParseOriginError::Url)?;
        let origin = Self::try_from(url)?;
        if !ORIGIN.is_match(text) {
            return Err(ParseOriginError::Url);
        }
        Ok(origin)
    }
}

impl TryFrom<String> for Origin {
    type Error = ParseOriginError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Origin> for String {
    fn from(origin: Origin) -> Self {
        origin.to_string()
    }
}

/// An error returned when a URL is not an HTTPS origin.
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::{Origin, ParseOriginError};
///
/// let refused = "http://example.my.salesforce.com".parse::<Origin>();
/// assert_eq!(refused, Err(ParseOriginError::Scheme));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ParseOriginError {
    /// The text is not a URL.
    #[error("not a URL")]
    Url,
    /// The URL's scheme is not `https`.
    #[error("the URL's scheme is not https")]
    Scheme,
    /// The URL has a user name or a password.
    #[error("the URL has a user name or password")]
    Credentials,
    /// The URL has a path other than `/`, a query or a fragment.
    #[error("the URL has a path, query or fragment")]
    Path,
}

/// An error returned by [`Origin::join`].
///
/// # Examples
///
/// ```
/// use busbar_sf_types::values::JoinOriginError;
///
/// assert_eq!(
///     JoinOriginError::NotOriginRelative.to_string(),
///     "the request URI is not origin-relative"
/// );
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum JoinOriginError {
    /// The request's URI has a scheme or a host, or does not start with `/`.
    #[error("the request URI is not origin-relative")]
    NotOriginRelative,
}
