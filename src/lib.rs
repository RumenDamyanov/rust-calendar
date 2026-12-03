#![deny(missing_docs)]

//! Framework-agnostic iCalendar generator.
//!
//! `rumenx-calendar` writes RFC 5545 calendars. It checks each event when you
//! add it. It does not open a socket and it does not depend on a web framework.

mod error;
mod render;

pub use chrono::{DateTime, Utc};
pub use error::Error;
pub use render::{Alarm, CALENDAR_MIME, Calendar, Event};

#[cfg(test)]
mod tests;
