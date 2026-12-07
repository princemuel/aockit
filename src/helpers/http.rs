//! The HTTP helper.
//!
//! All network access goes through the [`Http`] trait: two methods, `get` and
//! `post`, taking an [`HttpRequest`] and returning an [`HttpResponse`].
//!
//! **HTTP statuses are values, not errors**: a `404` or `500` comes back as
//! `Ok(HttpResponse { status: 404, .. })`, because the callers (`fetch`,
//! `submit`, the throttle backoff) need to *react* to them. Only a failure to
//! get any response at all is an `Err`, and it is always a network error (exit
//! 9).
//!
//! # Examples
//!
//! ```
//! use aoc::helpers::http::{Http, HttpRequest, HttpResponse, Method, ScriptedHttp};
//!
//! let http = ScriptedHttp::new().with_response(HttpResponse::new(404, "not found"));
//!
//! let response =
//!     http.get(&HttpRequest::new("https://adventofcode.com/2024/day/5/input")).unwrap();
//! assert_eq!(response.status, 404);
//! assert!(!response.is_success());
//!
//! let seen = http.requests();
//! assert_eq!(seen.len(), 1);
//! assert_eq!(seen[0].method, Method::Get);
//! ```

use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

use crate::error::Error;

/// The HTTP verbs `aoc` uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    /// `GET`: inputs, puzzle pages, calendars, leaderboards.
    Get,
    /// `POST`: answer submission.
    Post,
}

/// A request to send.
///
/// # Examples
///
/// ```
/// use aoc::helpers::http::HttpRequest;
///
/// let request = HttpRequest::new("https://adventofcode.com/2024/day/5/answer")
///     .with_header("Content-Type", "application/x-www-form-urlencoded")
///     .with_body("level=1&answer=4609");
/// assert_eq!(request.body, b"level=1&answer=4609");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpRequest {
    /// The absolute URL.
    pub url: String,
    /// Extra headers as `(name, value)` pairs, in the order they are sent.
    pub headers: Vec<(String, String)>,
    /// The request body (empty for `GET`).
    pub body: Vec<u8>,
}

impl HttpRequest {
    /// Creates a request for `url` with no extra headers and an empty body.
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into(), headers: Vec::new(), body: Vec::new() }
    }

    /// Appends a header.
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Sets the body.
    #[must_use]
    pub fn with_body(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.body = body.into();
        self
    }
}

/// A response received from the server.
///
/// The body is kept as raw bytes: puzzle inputs must be stored exactly as
/// received (spec §13.4), so text decoding is a separate, explicit step
/// ([`HttpResponse::text`]).
///
/// # Examples
///
/// ```
/// use aoc::helpers::http::HttpResponse;
///
/// let response = HttpResponse::new(200, "hello").with_header("Retry-After", "30");
/// assert!(response.is_success());
/// assert_eq!(response.header("retry-after"), Some("30"));
/// assert_eq!(response.text(), "hello");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse {
    /// The numeric status code.
    pub status: u16,
    /// Response headers as `(name, value)` pairs.
    pub headers: Vec<(String, String)>,
    /// The raw body bytes.
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Creates a response with a status and body and no headers.
    pub fn new(status: u16, body: impl Into<Vec<u8>>) -> Self {
        Self { status, headers: Vec::new(), body: body.into() }
    }

    /// Appends a header.
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Whether the status is in the `2xx` range.
    pub fn is_success(&self) -> bool { (200..300).contains(&self.status) }

    /// The value of the first header called `name`, compared
    /// case-insensitively as HTTP requires.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(candidate, _)| candidate.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// The body decoded as UTF-8, replacing invalid sequences.
    ///
    /// Use this for HTML pages; never for inputs, which must stay byte-exact.
    pub fn text(&self) -> String { String::from_utf8_lossy(&self.body).into_owned() }
}

/// A blocking HTTP client.
pub trait Http: Send + Sync {
    /// Performs a `GET`.
    ///
    /// # Errors
    ///
    /// A network error (exit 9) when no response could be obtained. Non-2xx
    /// statuses are *not* errors.
    fn get(&self, request: &HttpRequest) -> Result<HttpResponse, Error>;

    /// Performs a `POST` with `request.body`.
    ///
    /// # Errors
    ///
    /// A network error (exit 9) when no response could be obtained. Non-2xx
    /// statuses are *not* errors.
    fn post(&self, request: &HttpRequest) -> Result<HttpResponse, Error>;
}

/// A request as seen by [`ScriptedHttp`], with the verb that was used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedRequest {
    /// Whether it was a `GET` or a `POST`.
    pub method: Method,
    /// The request itself.
    pub request: HttpRequest,
}

/// A fake [`Http`] that replays a queue of canned results.
///
/// Each call pops the next queued result; the request is recorded either
/// way. An empty queue is an internal error (exit 1) so a test that makes
/// more requests than it scripted fails loudly instead of hanging.
///
/// # Examples
///
/// ```
/// use aoc::error::Error;
/// use aoc::helpers::http::{Http, HttpRequest, HttpResponse, ScriptedHttp};
///
/// let http = ScriptedHttp::new()
///     .with_error(Error::network("connection refused"))
///     .with_response(HttpResponse::new(200, "ok"));
///
/// let request = HttpRequest::new("https://example.test/");
/// assert_eq!(http.get(&request).unwrap_err().exit_code(), 9);
/// assert_eq!(http.get(&request).unwrap().text(), "ok");
/// assert_eq!(http.get(&request).unwrap_err().exit_code(), 1); // queue empty
/// ```
#[derive(Debug, Default)]
pub struct ScriptedHttp {
    /// Results still to be returned, front first.
    queue: Mutex<VecDeque<Result<HttpResponse, Error>>>,
    /// Every request seen so far, in call order.
    log: Mutex<Vec<RecordedRequest>>,
}

impl ScriptedHttp {
    /// Creates a fake with nothing queued.
    pub fn new() -> Self { Self::default() }

    /// Queues a response.
    #[must_use]
    pub fn with_response(self, response: HttpResponse) -> Self {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner).push_back(Ok(response));
        self
    }

    /// Queues a failure.
    #[must_use]
    pub fn with_error(self, error: Error) -> Self {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner).push_back(Err(error));
        self
    }

    /// The requests seen so far, in call order.
    pub fn requests(&self) -> Vec<RecordedRequest> {
        self.log.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Records `request` and returns the next queued result.
    fn handle(&self, method: Method, request: &HttpRequest) -> Result<HttpResponse, Error> {
        self.log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(RecordedRequest { method, request: request.clone() });
        self.queue.lock().unwrap_or_else(PoisonError::into_inner).pop_front().unwrap_or_else(|| {
            Err(Error::internal(format!(
                "scripted http has no response queued for {method:?} {}",
                request.url
            )))
        })
    }
}

impl Http for ScriptedHttp {
    fn get(&self, request: &HttpRequest) -> Result<HttpResponse, Error> {
        self.handle(Method::Get, request)
    }

    fn post(&self, request: &HttpRequest) -> Result<HttpResponse, Error> {
        self.handle(Method::Post, request)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn request_builder_collects_headers_in_order_and_body() {
        let request = HttpRequest::new("https://example.test/x")
            .with_header("A", "1")
            .with_header("B", "2")
            .with_body(vec![1, 2, 3]);
        assert_eq!(request.url, "https://example.test/x");
        assert_eq!(request.headers, vec![
            ("A".to_owned(), "1".to_owned()),
            ("B".to_owned(), "2".to_owned())
        ]);
        assert_eq!(request.body, vec![1, 2, 3]);
    }

    #[test]
    fn new_request_has_no_headers_and_no_body() {
        let request = HttpRequest::new("u");
        assert_eq!(request.headers, Vec::new());
        assert_eq!(request.body, Vec::<u8>::new());
    }

    #[test]
    fn success_is_exactly_the_2xx_range() {
        for (status, expected) in [
            (199, false),
            (200, true),
            (204, true),
            (299, true),
            (300, false),
            (302, false),
            (404, false),
            (429, false),
            (500, false),
        ] {
            assert_eq!(HttpResponse::new(status, "").is_success(), expected, "{status}");
        }
    }

    #[test]
    fn header_lookup_is_case_insensitive_and_first_match_wins() {
        let response = HttpResponse::new(200, "")
            .with_header("Retry-After", "30")
            .with_header("retry-after", "99");
        assert_eq!(response.header("RETRY-AFTER"), Some("30"));
        assert_eq!(response.header("Date"), None);
    }

    #[test]
    fn text_decodes_utf8_and_replaces_invalid_bytes() {
        assert_eq!(HttpResponse::new(200, "héllo").text(), "héllo");
        assert_eq!(HttpResponse::new(200, vec![b'a', 0xff, b'b']).text(), "a\u{FFFD}b");
    }

    #[test]
    fn body_bytes_are_kept_exactly() {
        let raw = vec![b' ', b'\n', 0x00, 0xff, b'\n'];
        assert_eq!(HttpResponse::new(200, raw.clone()).body, raw);
    }

    #[test]
    fn scripted_http_replays_results_in_order_and_logs_requests() {
        let http = ScriptedHttp::new()
            .with_response(HttpResponse::new(404, "a"))
            .with_response(HttpResponse::new(200, "b"));
        let first = HttpRequest::new("https://example.test/1");
        let second = HttpRequest::new("https://example.test/2").with_body("x=1");

        assert_eq!(http.get(&first).unwrap().status, 404);
        assert_eq!(http.post(&second).unwrap().status, 200);

        let seen = http.requests();
        assert_eq!(seen, vec![
            RecordedRequest { method: Method::Get, request: first },
            RecordedRequest { method: Method::Post, request: second },
        ]);
    }

    #[test]
    fn scripted_http_can_replay_errors() {
        let http = ScriptedHttp::new().with_error(Error::network("boom"));
        let err = http.get(&HttpRequest::new("u")).unwrap_err();
        assert_eq!(err.exit_code(), 9);
        assert_eq!(err.message(), "boom");
    }

    #[test]
    fn scripted_http_fails_loudly_when_the_queue_is_empty_and_still_logs() {
        let http = ScriptedHttp::new();
        let err = http.post(&HttpRequest::new("https://example.test/p")).unwrap_err();
        assert_eq!(err.exit_code(), 1);
        assert!(err.message().contains("Post"));
        assert!(err.message().contains("https://example.test/p"));
        assert_eq!(http.requests().len(), 1);
    }

    #[test]
    fn scripted_http_is_usable_as_a_shared_trait_object() {
        let http: Arc<dyn Http> =
            Arc::new(ScriptedHttp::new().with_response(HttpResponse::new(200, "")));
        let other = Arc::clone(&http);
        let status = std::thread::spawn(move || other.get(&HttpRequest::new("u")).unwrap().status)
            .join()
            .unwrap();
        assert_eq!(status, 200);
    }
}
