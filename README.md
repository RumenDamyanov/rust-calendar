# rumenx-calendar

[![CI](https://github.com/RumenDamyanov/rust-calendar/actions/workflows/ci.yml/badge.svg)](https://github.com/RumenDamyanov/rust-calendar/actions/workflows/ci.yml)
[![CodeQL](https://github.com/RumenDamyanov/rust-calendar/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/RumenDamyanov/rust-calendar/actions/workflows/github-code-scanning/codeql)
[![Dependabot](https://github.com/RumenDamyanov/rust-calendar/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/RumenDamyanov/rust-calendar/actions/workflows/dependabot/dependabot-updates)
[![codecov](https://codecov.io/gh/RumenDamyanov/rust-calendar/branch/master/graph/badge.svg)](https://codecov.io/gh/RumenDamyanov/rust-calendar)
[![crates.io](https://img.shields.io/crates/v/rumenx-calendar.svg)](https://crates.io/crates/rumenx-calendar)
[![docs.rs](https://docs.rs/rumenx-calendar/badge.svg)](https://docs.rs/rumenx-calendar)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

`rumenx-calendar` builds iCalendar documents in Rust. It checks each event when you add it. It does not send mail, open sockets, or depend on a web framework. Your application writes the HTTP response.

This is a beta. It needs use in real projects before a stable 0.1.0. The crate targets Rust 1.85. Guides live in the [project wiki](https://github.com/RumenDamyanov/rust-calendar/wiki).

## Calendar family

[php-calendar](https://github.com/RumenDamyanov/php-calendar) generates `.ics` files for PHP 8.3+. This crate is the Rust port. Their call shapes differ, and this README says where.

## Rust crates

These crates build documents. Each one has its own API.

- [rust-sitemap](https://github.com/RumenDamyanov/rust-sitemap) — XML, text, HTML, and Google News sitemaps
- [rust-feed](https://github.com/RumenDamyanov/rust-feed) — RSS 2.0, Atom 1.0, and JSON Feed 1.1
- [rust-vcard](https://github.com/RumenDamyanov/rust-vcard) — vCard 3.0 and 4.0
- [rust-seo](https://github.com/RumenDamyanov/rust-seo) — meta tags, JSON-LD, and a deterministic score
- [rust-geolocation](https://github.com/RumenDamyanov/rust-geolocation) — Cloudflare country headers and language choice
- [rust-chatbot](https://github.com/RumenDamyanov/rust-chatbot) — conversation state and a model trait

## Differences from php-calendar

- `0.1.0-beta.1` is a prerelease. `cargo add rumenx-calendar` will not select it. Pin the beta version below.
- There is no framework adapter. The caller owns the response.
- Every event needs a UID that you choose. php-calendar generates a new id on every render.
- When `dtstamp` is unset, the renderer uses the event start. php-calendar uses the current time.
- Start and end are `DateTime<Utc>`. The text form is `YYYYMMDDTHHMMSSZ`.
- A recurrence rule must start with `FREQ=` and one of the seven RFC 5545 frequencies.
- An alarm trigger is a duration, such as `-PT15M`, or a UTC timestamp.

## Install

```toml
[dependencies]
rumenx-calendar = "0.1.0-beta.1"
```

## An event

```rust
use chrono::{Duration, TimeZone, Utc};
use rumenx_calendar::{Calendar, Event, CALENDAR_MIME};

let start = Utc.with_ymd_and_hms(2026, 3, 1, 15, 0, 0).unwrap();
let mut calendar = Calendar::new();
calendar
    .add(Event {
        uid: "launch@example.com".into(),
        summary: "Launch".into(),
        start,
        end: start + Duration::hours(1),
        dtstamp: None,
        location: Some("Hall A".into()),
        description: None,
        url: Some("https://example.com/launch".into()),
        rrule: None,
        organizer: Some("ada@example.com".into()),
        attendees: vec!["room@example.com".into()],
        alarm: None,
    })
    .unwrap();

let body = calendar.to_ics();
let _mime = CALENDAR_MIME;
```

Serve the body as `text/calendar`.

## Development

```bash
make quality
make coverage
```

`make quality` checks formatting, runs Clippy with warnings denied, and runs the tests. Coverage uses `cargo-tarpaulin`. `make audit` uses `cargo-audit`.

Publishing happens from a GitHub Release. The tag is `v0.1.0-beta.1` or `0.1.0-beta.1`, and the version after an optional `v` must match `Cargo.toml`. A bare tag push does not publish the crate. If the release was saved as a pre-release and the workflow did not start, open Actions, choose **Publish to crates.io**, run it from branch `master`, and enter that tag.

## License

MIT. See [LICENSE.md](LICENSE.md).
