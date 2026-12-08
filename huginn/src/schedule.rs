//! `config/schedule.rb` for the five parity agent types.

use iron::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schedule {
    Never,
    Hourly,
    Daily,
    Every5m,
}

impl Schedule {
    pub fn parse(value: &str) -> Result<Schedule> {
        match value {
            "never" => Ok(Schedule::Never),
            "hourly" => Ok(Schedule::Hourly),
            "daily" => Ok(Schedule::Daily),
            "every_5m" => Ok(Schedule::Every5m),
            other => Err(Error::unprocessable(format!(
                "schedule `{other}` is not one of never, hourly, daily, every_5m"
            ))),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Schedule::Never => "Never",
            Schedule::Hourly => "Hourly",
            Schedule::Daily => "Daily",
            Schedule::Every5m => "Every 5 minutes",
        }
    }

    /// `now` is an RFC 3339 timestamp; the answer is the next RFC 3339 time.
    pub fn next_after(self, now: &str) -> Result<Option<String>> {
        let now = chrono::DateTime::parse_from_rfc3339(now)
            .map_err(|_| Error::internal("the scheduler produced an invalid timestamp"))?;
        let next = match self {
            Schedule::Never => None,
            Schedule::Every5m => Some(now + chrono::Duration::minutes(5)),
            Schedule::Hourly => Some(now + chrono::Duration::hours(1)),
            Schedule::Daily => Some(now + chrono::Duration::days(1)),
        };
        Ok(next.map(|time| time.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_type_advances_by_its_interval() {
        let now = "2026-12-08T12:00:00Z";
        assert_eq!(
            Schedule::Every5m.next_after(now).unwrap().unwrap(),
            "2026-12-08T12:05:00Z"
        );
        assert_eq!(
            Schedule::Hourly.next_after(now).unwrap().unwrap(),
            "2026-12-08T13:00:00Z"
        );
        assert_eq!(
            Schedule::Daily.next_after(now).unwrap().unwrap(),
            "2026-12-09T12:00:00Z"
        );
        assert_eq!(Schedule::Never.next_after(now).unwrap(), None);
    }

    #[test]
    fn unknown_schedules_are_rejected() {
        assert!(Schedule::parse("weekly").is_err());
    }
}
