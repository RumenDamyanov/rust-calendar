/// Errors returned while building or rendering a calendar.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// A required text field was empty.
    #[error("{0} is required")]
    Required(&'static str),

    /// The value contains a control character.
    #[error("{0} contains a control character")]
    ControlCharacter(&'static str),

    /// The event end is before the start.
    #[error("event end must not be before the start")]
    EndBeforeStart,

    /// The value is not an absolute `http` or `https` URL.
    #[error("{context} is not an absolute http(s) URL: {value}")]
    InvalidUrl {
        /// Which field failed.
        context: &'static str,
        /// The rejected value.
        value: String,
    },

    /// The recurrence rule is not a supported `RRULE` value.
    #[error("the RRULE value is not a valid recurrence rule")]
    InvalidRrule,

    /// The alarm trigger is not a duration or a UTC timestamp.
    #[error("the alarm trigger must be a duration or a UTC timestamp")]
    InvalidTrigger,
}
