use chrono::{DateTime, Utc};
use url::Url;

use crate::error::Error;

/// Media type for an iCalendar document.
pub const CALENDAR_MIME: &str = "text/calendar";

/// A reminder attached to an event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alarm {
    /// A duration such as `-PT15M`, or a UTC timestamp `YYYYMMDDTHHMMSSZ`.
    pub trigger: String,
    /// Text shown for a display alarm.
    pub description: String,
}

/// One event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Stable identifier. The same event should keep the same UID.
    pub uid: String,
    /// Event title.
    pub summary: String,
    /// Start, in UTC.
    pub start: DateTime<Utc>,
    /// End, in UTC. It must not be before `start`.
    pub end: DateTime<Utc>,
    /// Stamp time. When unset, the renderer uses `start`.
    pub dtstamp: Option<DateTime<Utc>>,
    /// Place.
    pub location: Option<String>,
    /// Longer text.
    pub description: Option<String>,
    /// Absolute `http` or `https` URL.
    pub url: Option<String>,
    /// Recurrence rule, such as `FREQ=WEEKLY`.
    pub rrule: Option<String>,
    /// Organizer mailbox or `mailto:` URI.
    pub organizer: Option<String>,
    /// Attendee mailboxes or `mailto:` URIs.
    pub attendees: Vec<String>,
    /// Optional display reminder.
    pub alarm: Option<Alarm>,
}

/// An iCalendar document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calendar {
    name: Option<String>,
    events: Vec<Event>,
}

impl Default for Calendar {
    fn default() -> Self {
        Self::new()
    }
}

impl Calendar {
    /// Create an empty calendar.
    pub fn new() -> Self {
        Self {
            name: None,
            events: Vec::new(),
        }
    }

    /// Set the calendar name.
    pub fn set_name(&mut self, name: &str) -> Result<&mut Self, Error> {
        self.name = Some(require_text(name, "calendar name")?);
        Ok(self)
    }

    /// Number of events.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Whether the calendar has no events.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Add an event.
    ///
    /// # Examples
    ///
    /// ```
    /// use chrono::TimeZone;
    /// use chrono::Utc;
    /// use rumenx_calendar::{Calendar, Event};
    ///
    /// let start = Utc.with_ymd_and_hms(2026, 3, 1, 15, 0, 0).unwrap();
    /// let mut calendar = Calendar::new();
    /// calendar
    ///     .add(Event {
    ///         uid: "launch@example.com".into(),
    ///         summary: "Launch".into(),
    ///         start,
    ///         end: start,
    ///         dtstamp: None,
    ///         location: None,
    ///         description: None,
    ///         url: None,
    ///         rrule: None,
    ///         organizer: None,
    ///         attendees: Vec::new(),
    ///         alarm: None,
    ///     })
    ///     .unwrap();
    /// assert!(calendar.to_ics().contains("SUMMARY:Launch"));
    /// ```
    pub fn add(&mut self, event: Event) -> Result<&mut Self, Error> {
        validate_event(&event)?;
        self.events.push(event);
        Ok(self)
    }

    /// Render the calendar. Lines use CRLF and fold at 75 octets.
    pub fn to_ics(&self) -> String {
        let mut lines = vec![
            "BEGIN:VCALENDAR".to_owned(),
            "VERSION:2.0".to_owned(),
            "PRODID:-//Rumenx//rust-calendar//EN".to_owned(),
            "CALSCALE:GREGORIAN".to_owned(),
        ];
        if let Some(name) = &self.name {
            lines.push(format!("X-WR-CALNAME:{}", escape(name)));
        }
        for event in &self.events {
            lines.extend(event_lines(event));
        }
        lines.push("END:VCALENDAR".to_owned());
        lines
            .into_iter()
            .map(|line| format!("{}\r\n", fold_line(&line)))
            .collect()
    }
}

fn event_lines(event: &Event) -> Vec<String> {
    let stamp = event.dtstamp.unwrap_or(event.start);
    let mut lines = vec![
        "BEGIN:VEVENT".to_owned(),
        format!("UID:{}", escape(&event.uid)),
        format!("DTSTAMP:{}", format_utc(stamp)),
        format!("DTSTART:{}", format_utc(event.start)),
        format!("DTEND:{}", format_utc(event.end)),
        format!("SUMMARY:{}", escape(&event.summary)),
    ];
    if let Some(location) = &event.location {
        lines.push(format!("LOCATION:{}", escape(location)));
    }
    if let Some(description) = &event.description {
        lines.push(format!("DESCRIPTION:{}", escape(description)));
    }
    if let Some(url) = &event.url {
        lines.push(format!("URL:{url}"));
    }
    if let Some(rrule) = &event.rrule {
        lines.push(format!("RRULE:{rrule}"));
    }
    if let Some(organizer) = &event.organizer {
        lines.push(address_line("ORGANIZER", organizer));
    }
    for attendee in &event.attendees {
        lines.push(address_line("ATTENDEE", attendee));
    }
    if let Some(alarm) = &event.alarm {
        lines.push("BEGIN:VALARM".to_owned());
        lines.push(format!("TRIGGER:{}", alarm.trigger));
        lines.push("ACTION:DISPLAY".to_owned());
        lines.push(format!("DESCRIPTION:{}", escape(&alarm.description)));
        lines.push("END:VALARM".to_owned());
    }
    lines.push("END:VEVENT".to_owned());
    lines
}

fn address_line(name: &str, address: &str) -> String {
    let uri = if address.to_ascii_lowercase().starts_with("mailto:") || !address.contains('@') {
        address.to_owned()
    } else {
        format!("mailto:{address}")
    };
    format!("{name};CN={}:{}", parameter_value(address), uri)
}

fn parameter_value(value: &str) -> String {
    let clean = value.replace('"', "'");
    if clean.contains([';', ':', ',', '\\', ' ']) {
        format!("\"{clean}\"")
    } else {
        clean
    }
}

fn validate_event(event: &Event) -> Result<(), Error> {
    require_text(&event.uid, "uid")?;
    no_control(&event.uid, "uid")?;
    require_text(&event.summary, "summary")?;
    if event.end < event.start {
        return Err(Error::EndBeforeStart);
    }
    if let Some(location) = &event.location {
        require_text(location, "location")?;
    }
    if let Some(description) = &event.description {
        require_text(description, "description")?;
    }
    if let Some(url) = &event.url {
        validate_http(url)?;
    }
    if let Some(rrule) = &event.rrule {
        validate_rrule(rrule)?;
    }
    if let Some(organizer) = &event.organizer {
        require_text(organizer, "organizer")?;
        no_control(organizer, "organizer")?;
    }
    for attendee in &event.attendees {
        require_text(attendee, "attendee")?;
        no_control(attendee, "attendee")?;
    }
    if let Some(alarm) = &event.alarm {
        validate_trigger(&alarm.trigger)?;
        require_text(&alarm.description, "alarm description")?;
    }
    Ok(())
}

fn validate_rrule(value: &str) -> Result<(), Error> {
    let Some(rest) = value.strip_prefix("FREQ=") else {
        return Err(Error::InvalidRrule);
    };
    let (freq, extra) = match rest.split_once(';') {
        Some((freq, extra)) if !extra.is_empty() => (freq, extra),
        Some(_) => return Err(Error::InvalidRrule),
        None => (rest, ""),
    };
    if !matches!(
        freq,
        "SECONDLY" | "MINUTELY" | "HOURLY" | "DAILY" | "WEEKLY" | "MONTHLY" | "YEARLY"
    ) {
        return Err(Error::InvalidRrule);
    }
    if extra.is_empty() {
        return Ok(());
    }
    for part in extra.split(';') {
        let Some((key, raw)) = part.split_once('=') else {
            return Err(Error::InvalidRrule);
        };
        if key.is_empty()
            || !key
                .chars()
                .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '-')
            || raw.is_empty()
            || !raw
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ',' | '+' | '-'))
        {
            return Err(Error::InvalidRrule);
        }
    }
    Ok(())
}

fn validate_trigger(value: &str) -> Result<(), Error> {
    if is_utc_stamp(value) || is_duration(value) {
        Ok(())
    } else {
        Err(Error::InvalidTrigger)
    }
}

fn is_utc_stamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 16
        && bytes[8] == b'T'
        && bytes[15] == b'Z'
        && bytes[..8].iter().all(u8::is_ascii_digit)
        && bytes[9..15].iter().all(u8::is_ascii_digit)
}

fn is_duration(value: &str) -> bool {
    let body = value.strip_prefix('-').unwrap_or(value);
    let Some(body) = body.strip_prefix('P') else {
        return false;
    };
    if body.is_empty() {
        return false;
    }
    let (date, time) = match body.split_once('T') {
        Some((date, time)) => (date, Some(time)),
        None => (body, None),
    };
    let date_ok = if date.is_empty() {
        time.is_some()
    } else {
        ends_with_unit(date, &['W', 'D'])
    };
    let time_ok = match time {
        None => true,
        Some(time) => time_units(time),
    };
    date_ok && time_ok
}

fn ends_with_unit(value: &str, units: &[char]) -> bool {
    let last = value.chars().next_back().expect("date part");
    units.contains(&last)
        && value[..value.len() - last.len_utf8()]
            .chars()
            .all(|ch| ch.is_ascii_digit())
        && value.len() > last.len_utf8()
}

fn time_units(value: &str) -> bool {
    let mut rest = value;
    let mut seen = false;
    for unit in ['H', 'M', 'S'] {
        if let Some(index) = rest.find(unit) {
            let number = &rest[..index];
            if number.is_empty() || !number.chars().all(|ch| ch.is_ascii_digit()) {
                return false;
            }
            rest = &rest[index + 1..];
            seen = true;
        }
    }
    seen && rest.is_empty()
}

fn validate_http(value: &str) -> Result<(), Error> {
    let url = Url::parse(value).map_err(|_| Error::InvalidUrl {
        context: "URL",
        value: value.to_owned(),
    })?;
    if url.scheme() == "http" || url.scheme() == "https" {
        Ok(())
    } else {
        Err(Error::InvalidUrl {
            context: "URL",
            value: value.to_owned(),
        })
    }
}

fn require_text(value: &str, context: &'static str) -> Result<String, Error> {
    if value.trim().is_empty() {
        Err(Error::Required(context))
    } else {
        Ok(value.to_owned())
    }
}

fn no_control(value: &str, context: &'static str) -> Result<(), Error> {
    if value.chars().any(|ch| ch.is_control()) {
        Err(Error::ControlCharacter(context))
    } else {
        Ok(())
    }
}

fn escape(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' | '\r' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out
}

fn format_utc(value: DateTime<Utc>) -> String {
    value.format("%Y%m%dT%H%M%SZ").to_string()
}

fn fold_line(line: &str) -> String {
    let bytes = line.as_bytes();
    if bytes.len() <= 75 {
        return line.to_owned();
    }
    let mut parts = Vec::new();
    let mut offset = 0;
    let mut limit = 75;
    while offset < bytes.len() {
        let mut take = limit.min(bytes.len() - offset);
        if offset + take < bytes.len() {
            while take > 0 && bytes[offset + take] & 0xC0 == 0x80 {
                take -= 1;
            }
        }
        parts.push(&line[offset..offset + take]);
        offset += take;
        limit = 74;
    }
    parts.join("\r\n ")
}
