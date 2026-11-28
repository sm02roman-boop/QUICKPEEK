//! HTTP `Range` handling for the protocol that serves previewed files.
//!
//! Custom-protocol responses are buffered whole in memory, so no response may
//! be larger than the caller's limits.

use std::num::NonZeroU64;

/// An inclusive, non-empty byte range inside a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange {
    pub start: u64,
    pub end: u64,
}

impl ByteRange {
    /// Number of bytes in the range; always at least one.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(self) -> u64 {
        self.end - self.start + 1
    }
}

/// What the protocol handler must answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response {
    /// 200 with the whole file.
    Full,
    /// 206 with this part of the file.
    Partial(ByteRange),
    /// 413: the whole file was requested but exceeds the limit.
    TooLarge,
    /// 416: the range lies outside the file.
    Unsatisfiable,
}

/// Size limits for one response.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Largest partial response. Longer ranges are shortened.
    pub max_chunk: NonZeroU64,
    /// Largest file that may be sent whole.
    pub max_full: u64,
}

/// Chooses the response for a request on a file of `file_len` bytes.
///
/// A malformed header, another unit or a multi-range request is ignored, as
/// HTTP permits, and treated like a request without a range.
pub fn respond(header: Option<&str>, file_len: u64, limits: Limits) -> Response {
    let Some(spec) = header.and_then(parse) else {
        return if file_len <= limits.max_full {
            Response::Full
        } else {
            Response::TooLarge
        };
    };

    let Some(last) = file_len.checked_sub(1) else {
        return Response::Unsatisfiable;
    };

    let (start, end) = match spec {
        Spec::From(start) => (start, last),
        Spec::Between(start, end) => (start, end.min(last)),
        Spec::Suffix(0) => return Response::Unsatisfiable,
        Spec::Suffix(length) => (file_len.saturating_sub(length), last),
    };

    if start > last {
        return Response::Unsatisfiable;
    }

    let capped_end = start.saturating_add(limits.max_chunk.get() - 1).min(end);
    Response::Partial(ByteRange {
        start,
        end: capped_end,
    })
}

#[derive(Debug, Clone, Copy)]
enum Spec {
    From(u64),
    Between(u64, u64),
    Suffix(u64),
}

fn parse(header: &str) -> Option<Spec> {
    let (unit, set) = header.trim().split_once('=')?;
    if !unit.trim().eq_ignore_ascii_case("bytes") {
        return None;
    }
    let (first, last) = set.trim().split_once('-')?;
    let (first, last) = (first.trim(), last.trim());

    if first.is_empty() {
        return Some(Spec::Suffix(number(last)?));
    }
    let start = number(first)?;
    if last.is_empty() {
        return Some(Spec::From(start));
    }
    let end = number(last)?;
    (end >= start).then_some(Spec::Between(start, end))
}

/// Digits only. Values beyond `u64` saturate, which keeps them out of range.
fn number(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(text.parse().unwrap_or(u64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits {
        max_chunk: NonZeroU64::new(100).unwrap(),
        max_full: 500,
    };

    fn partial(start: u64, end: u64) -> Response {
        Response::Partial(ByteRange { start, end })
    }

    #[test]
    fn no_header_sends_small_files_whole_and_refuses_large_ones() {
        assert_eq!(respond(None, 0, LIMITS), Response::Full);
        assert_eq!(respond(None, 500, LIMITS), Response::Full);
        assert_eq!(respond(None, 501, LIMITS), Response::TooLarge);
    }

    #[test]
    fn explicit_range_is_honoured_and_clamped_to_the_file() {
        assert_eq!(respond(Some("bytes=10-19"), 1000, LIMITS), partial(10, 19));
        assert_eq!(
            respond(Some("bytes=990-2000"), 1000, LIMITS),
            partial(990, 999)
        );
        assert_eq!(
            respond(Some(" Bytes = 0 - 0 "), 1000, LIMITS),
            partial(0, 0)
        );
    }

    #[test]
    fn long_ranges_are_capped() {
        assert_eq!(respond(Some("bytes=0-"), 1000, LIMITS), partial(0, 99));
        assert_eq!(
            respond(Some("bytes=100-999"), 1000, LIMITS),
            partial(100, 199)
        );
        assert_eq!(respond(Some("bytes=-300"), 1000, LIMITS), partial(700, 799));
    }

    #[test]
    fn suffix_ranges_count_from_the_end() {
        assert_eq!(respond(Some("bytes=-10"), 1000, LIMITS), partial(990, 999));
        assert_eq!(respond(Some("bytes=-5000"), 50, LIMITS), partial(0, 49));
    }

    #[test]
    fn ranges_outside_the_file_are_unsatisfiable() {
        for header in ["bytes=1000-", "bytes=5000-6000", "bytes=-0"] {
            assert_eq!(
                respond(Some(header), 1000, LIMITS),
                Response::Unsatisfiable,
                "{header}"
            );
        }
        assert_eq!(
            respond(Some("bytes=0-"), 0, LIMITS),
            Response::Unsatisfiable
        );
        assert_eq!(
            respond(Some("bytes=99999999999999999999999-"), 1000, LIMITS),
            Response::Unsatisfiable
        );
    }

    #[test]
    fn unusable_headers_are_ignored_but_never_bypass_the_limit() {
        let headers = [
            "",
            "bytes",
            "bytes=",
            "bytes=-",
            "bytes=a-b",
            "bytes=9-3",
            "bytes=+1-5",
            "bytes=0-1,5-9",
            "items=0-5",
        ];
        for header in headers {
            assert_eq!(
                respond(Some(header), 400, LIMITS),
                Response::Full,
                "{header:?}"
            );
            assert_eq!(
                respond(Some(header), 4000, LIMITS),
                Response::TooLarge,
                "{header:?}"
            );
        }
    }

    #[test]
    fn extreme_sizes_do_not_overflow() {
        let huge = Limits {
            max_chunk: NonZeroU64::MAX,
            max_full: u64::MAX,
        };
        assert_eq!(
            respond(Some("bytes=5-"), u64::MAX, huge),
            partial(5, u64::MAX - 1)
        );
    }

    #[test]
    fn every_partial_response_stays_inside_the_file_and_the_limit() {
        let values = [0u64, 1, 99, 100, 101, 499, 999, 1000, 1001, u64::MAX];
        for len in values {
            for a in values {
                for b in values {
                    for header in [
                        format!("bytes={a}-{b}"),
                        format!("bytes={a}-"),
                        format!("bytes=-{a}"),
                    ] {
                        if let Response::Partial(range) = respond(Some(&header), len, LIMITS) {
                            assert!(range.start <= range.end, "{header} {len}");
                            assert!(range.end < len, "{header} {len}");
                            assert!(range.len() <= LIMITS.max_chunk.get(), "{header} {len}");
                        }
                    }
                }
            }
        }
    }
}
