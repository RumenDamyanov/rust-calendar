use chrono::{TimeZone, Utc};

use crate::{Alarm, CALENDAR_MIME, Calendar, Error, Event};

fn start() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 3, 1, 15, 0, 0).unwrap()
}

fn event() -> Event {
    Event {
        uid: "launch@example.com".to_owned(),
        summary: "Launch, part 1".to_owned(),
        start: start(),
        end: start() + chrono::Duration::hours(1),
        dtstamp: None,
        location: Some("Hall A".to_owned()),
        description: Some("Line\nwith; punctuation \\ok".to_owned()),
        url: Some("https://example.com/launch".to_owned()),
        rrule: Some("FREQ=WEEKLY;BYDAY=MO".to_owned()),
        organizer: Some("Ada Lovelace <ada@example.com>".to_owned()),
        attendees: vec![
            "ada@example.com".to_owned(),
            "mailto:room@example.com".to_owned(),
        ],
        alarm: Some(Alarm {
            trigger: "-PT15M".to_owned(),
            description: "Reminder".to_owned(),
        }),
    }
}

#[test]
fn renders_a_calendar() {
    let mut calendar = Calendar::default();
    assert!(calendar.is_empty());
    calendar.set_name("Workshop").unwrap();
    calendar.add(event()).unwrap();
    assert_eq!(calendar.len(), 1);
    let ics = calendar.to_ics();
    assert!(ics.starts_with("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n"));
    assert!(ics.contains("PRODID:-//Rumenx//rust-calendar//EN"));
    assert!(ics.contains("X-WR-CALNAME:Workshop"));
    assert!(ics.contains("UID:launch@example.com"));
    assert!(ics.contains("DTSTAMP:20260301T150000Z"));
    assert!(ics.contains("DTSTART:20260301T150000Z"));
    assert!(ics.contains("DTEND:20260301T160000Z"));
    assert!(ics.contains("SUMMARY:Launch\\, part 1"));
    assert!(ics.contains("DESCRIPTION:Line\\nwith\\; punctuation \\\\ok"));
    assert!(ics.contains("URL:https://example.com/launch"));
    assert!(ics.contains("RRULE:FREQ=WEEKLY;BYDAY=MO"));
    assert!(ics.contains("ORGANIZER;CN=\"Ada Lovelace"));
    assert!(ics.contains("mailto:Ada Lovelace"));
    assert!(ics.contains("ATTENDEE;CN=ada@example.com:mailto:ada@example.com"));
    assert!(ics.contains("ATTENDEE;CN=\"mailto:room@example.com\":mailto:room@example.com"));
    assert!(ics.contains("BEGIN:VALARM"));
    assert!(ics.contains("TRIGGER:-PT15M"));
    assert!(ics.ends_with("END:VCALENDAR\r\n"));
    assert_eq!(CALENDAR_MIME, "text/calendar");
}

#[test]
fn uses_an_explicit_stamp_and_a_plain_name() {
    let mut event = event();
    event.dtstamp = Some(Utc.with_ymd_and_hms(2026, 2, 1, 0, 0, 0).unwrap());
    event.organizer = Some("room".to_owned());
    event.attendees.clear();
    event.location = None;
    event.description = None;
    event.url = None;
    event.rrule = Some("FREQ=DAILY".to_owned());
    event.alarm = Some(Alarm {
        trigger: "20260301T140000Z".to_owned(),
        description: "Go".to_owned(),
    });
    let mut calendar = Calendar::new();
    calendar.add(event).unwrap();
    let ics = calendar.to_ics();
    assert!(ics.contains("DTSTAMP:20260201T000000Z"));
    assert!(ics.contains("ORGANIZER;CN=room:room"));
    assert!(!ics.contains("LOCATION:"));
    assert!(ics.contains("TRIGGER:20260301T140000Z"));
}

#[test]
fn folds_a_long_summary() {
    let mut event = event();
    event.summary = format!("{}é", "a".repeat(66));
    event.alarm = None;
    event.rrule = None;
    event.organizer = None;
    event.attendees.clear();
    let mut calendar = Calendar::new();
    calendar.add(event).unwrap();
    assert!(calendar.to_ics().contains("\r\n "));
}

#[test]
fn rejects_bad_events() {
    let mut calendar = Calendar::new();
    assert_eq!(
        calendar.set_name(" "),
        Err(Error::Required("calendar name"))
    );
    let mut bad = event();
    bad.uid = " ".to_owned();
    assert_eq!(calendar.add(bad.clone()), Err(Error::Required("uid")));
    bad.uid = "a\nb".to_owned();
    assert_eq!(
        calendar.add(bad.clone()),
        Err(Error::ControlCharacter("uid"))
    );
    bad.uid = "ok".to_owned();
    bad.summary = " ".to_owned();
    assert_eq!(calendar.add(bad.clone()), Err(Error::Required("summary")));
    bad.summary = "Launch".to_owned();
    bad.end = bad.start - chrono::Duration::minutes(1);
    assert_eq!(calendar.add(bad.clone()), Err(Error::EndBeforeStart));
    bad.end = bad.start;
    bad.location = Some(" ".to_owned());
    assert_eq!(calendar.add(bad.clone()), Err(Error::Required("location")));
    bad.location = None;
    bad.description = Some(" ".to_owned());
    assert_eq!(
        calendar.add(bad.clone()),
        Err(Error::Required("description"))
    );
    bad.description = None;
    bad.url = Some("ftp://example.com".to_owned());
    assert!(matches!(
        calendar.add(bad.clone()),
        Err(Error::InvalidUrl { .. })
    ));
    bad.url = Some("not a url".to_owned());
    assert!(matches!(
        calendar.add(bad.clone()),
        Err(Error::InvalidUrl { .. })
    ));
    bad.url = Some("http://example.com".to_owned());
    for rule in [
        "WEEKLY",
        "FREQ=NOPE",
        "FREQ=DAILY;",
        "FREQ=DAILY;=",
        "FREQ=DAILY;BYDAY",
        "FREQ=DAILY;byday=MO",
        "FREQ=DAILY;BYDAY=",
        "FREQ=DAILY;BYDAY=MO!",
    ] {
        bad.rrule = Some(rule.to_owned());
        assert_eq!(
            calendar.add(bad.clone()),
            Err(Error::InvalidRrule),
            "{rule}"
        );
    }
    bad.rrule = Some("FREQ=MONTHLY;INTERVAL=2".to_owned());
    bad.organizer = Some(" ".to_owned());
    assert_eq!(calendar.add(bad.clone()), Err(Error::Required("organizer")));
    bad.organizer = Some("a\nb".to_owned());
    assert_eq!(
        calendar.add(bad.clone()),
        Err(Error::ControlCharacter("organizer"))
    );
    bad.organizer = None;
    bad.attendees = vec![" ".to_owned()];
    assert_eq!(calendar.add(bad.clone()), Err(Error::Required("attendee")));
    bad.attendees = vec!["a\nb".to_owned()];
    assert_eq!(
        calendar.add(bad.clone()),
        Err(Error::ControlCharacter("attendee"))
    );
    bad.attendees.clear();
    bad.alarm = Some(Alarm {
        trigger: "PT".to_owned(),
        description: "Reminder".to_owned(),
    });
    assert_eq!(calendar.add(bad.clone()), Err(Error::InvalidTrigger));
    bad.alarm = Some(Alarm {
        trigger: "P".to_owned(),
        description: "Reminder".to_owned(),
    });
    assert_eq!(calendar.add(bad.clone()), Err(Error::InvalidTrigger));
    bad.alarm = Some(Alarm {
        trigger: "PTH".to_owned(),
        description: "Reminder".to_owned(),
    });
    assert_eq!(calendar.add(bad.clone()), Err(Error::InvalidTrigger));
    bad.alarm = Some(Alarm {
        trigger: "PT1X".to_owned(),
        description: "Reminder".to_owned(),
    });
    assert_eq!(calendar.add(bad.clone()), Err(Error::InvalidTrigger));
    bad.alarm = Some(Alarm {
        trigger: "15M".to_owned(),
        description: "Reminder".to_owned(),
    });
    assert_eq!(calendar.add(bad.clone()), Err(Error::InvalidTrigger));
    bad.alarm = Some(Alarm {
        trigger: "-P1W".to_owned(),
        description: " ".to_owned(),
    });
    assert_eq!(
        calendar.add(bad.clone()),
        Err(Error::Required("alarm description"))
    );
    bad.alarm = Some(Alarm {
        trigger: "P1DT2H30M15S".to_owned(),
        description: "Soon".to_owned(),
    });
    assert!(calendar.add(bad.clone()).is_ok());
    bad.alarm = Some(Alarm {
        trigger: "PT".to_owned(),
        description: "Soon".to_owned(),
    });
    assert!(calendar.add(bad).is_err());
    assert!(Error::EndBeforeStart.to_string().contains("end"));
    assert!(Error::InvalidRrule.to_string().contains("RRULE"));
    assert!(Error::InvalidTrigger.to_string().contains("trigger"));
}

#[test]
fn accepts_every_frequency_and_a_yearly_rule() {
    let mut calendar = Calendar::new();
    for freq in ["SECONDLY", "MINUTELY", "HOURLY", "YEARLY"] {
        let mut item = event();
        item.uid = freq.to_owned();
        item.rrule = Some(format!("FREQ={freq}"));
        item.alarm = Some(Alarm {
            trigger: "P2D".to_owned(),
            description: "Day".to_owned(),
        });
        calendar.add(item).unwrap();
    }
    assert_eq!(calendar.len(), 4);
}
