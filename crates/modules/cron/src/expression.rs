use chrono::{DateTime, Datelike, Days, NaiveDate, TimeZone};
use flyenv_shared::{Error, Result};

const MONTHS: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];
const DAYS: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortableSchedule {
    Minute {
        interval: u32,
    },
    Hourly {
        minute: u32,
        interval: u32,
    },
    Daily {
        hour: u32,
        minute: u32,
    },
    Weekly {
        hour: u32,
        minute: u32,
        weekdays: Vec<u32>,
    },
    Monthly {
        hour: u32,
        minute: u32,
        day: u32,
        month: Option<u32>,
    },
}

#[derive(Clone, Copy)]
struct Range {
    minimum: u32,
    maximum: u32,
    aliases: &'static [&'static str],
}

impl Range {
    fn number(self, text: &str) -> Result<u32> {
        let value = self
            .aliases
            .iter()
            .position(|name| *name == text)
            .map(|index| self.minimum + index as u32)
            .or_else(|| decimal(text));
        value
            .filter(|number| (self.minimum..=self.maximum).contains(number))
            .ok_or_else(|| invalid(format!("Invalid or out-of-range cron value '{text}'")))
    }

    fn values(self, text: &str) -> Result<Vec<u32>> {
        let (base, step) = match text.split_once('/') {
            Some((base, step)) => (
                base,
                decimal(step)
                    .filter(|step| *step != 0)
                    .ok_or_else(|| invalid("Cron steps must be positive integers"))?,
            ),
            None => (text, 1),
        };
        let (start, end) = if base == "*" {
            (self.minimum, self.maximum)
        } else if let Some((start, end)) = base.split_once('-') {
            (self.number(start)?, self.number(end)?)
        } else {
            let value = self.number(base)?;
            (value, value)
        };
        if start > end {
            return Err(invalid("Cron range start must not exceed end"));
        }
        Ok((start..=end).step_by(step as usize).collect())
    }
}

const MINUTE: Range = Range {
    minimum: 0,
    maximum: 59,
    aliases: &[],
};
const HOUR: Range = Range {
    minimum: 0,
    maximum: 23,
    aliases: &[],
};
const DAY: Range = Range {
    minimum: 1,
    maximum: 31,
    aliases: &[],
};
const MONTH: Range = Range {
    minimum: 1,
    maximum: 12,
    aliases: &MONTHS,
};
const WEEKDAY: Range = Range {
    minimum: 0,
    maximum: 7,
    aliases: &DAYS,
};

fn decimal(text: &str) -> Option<u32> {
    if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}

fn invalid(message: impl std::fmt::Display) -> Error {
    Error::new("schedule", message)
}

fn parts(text: &str) -> Result<[&str; 5]> {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| invalid("Cron expression must contain five fields"))
}

fn interval(value: &str, supported: &[u32]) -> Result<Option<u32>> {
    if value == "*" {
        return Ok(Some(1));
    }
    value
        .strip_prefix("*/")
        .map(|step| {
            decimal(step)
                .filter(|step| supported.contains(step))
                .ok_or_else(|| {
                    invalid("Interval cannot be represented consistently on all platforms")
                })
        })
        .transpose()
}

fn portable_set(range: Range, value: &str) -> Result<Vec<u32>> {
    if value.contains('/') || value.contains('*') {
        return Err(invalid(
            "Calendar fields accept numeric values, ranges, and lists",
        ));
    }
    let mut numbers = Vec::new();
    for segment in value.split(',') {
        numbers.extend(range.values(segment)?);
    }
    if range.maximum == 7 {
        numbers.iter_mut().for_each(|number| *number %= 7);
    }
    numbers.sort_unstable();
    numbers.dedup();
    Ok(numbers)
}

pub fn portable_schedule(text: &str) -> Result<PortableSchedule> {
    let [minute, hour, day, month, weekday] = parts(text)?;
    if text
        .bytes()
        .any(|byte| byte.is_ascii_alphabetic() || matches!(byte, b'?' | b'#'))
    {
        return Err(invalid(
            "Only numeric standard syntax is portable across macOS, Linux, and Windows",
        ));
    }
    if let Some(interval) = interval(minute, &[1, 2, 3, 4, 5, 6, 10, 12, 15, 20, 30])?
        && [hour, day, month, weekday] == ["*"; 4]
    {
        return Ok(PortableSchedule::Minute { interval });
    }
    let minute = MINUTE.number(minute)?;
    if let Some(interval) = interval(hour, &[1, 2, 3, 4, 6, 8, 12])?
        && [day, month, weekday] == ["*"; 3]
    {
        return Ok(PortableSchedule::Hourly { minute, interval });
    }
    let hour = HOUR.number(hour)?;
    if day == "*" && month == "*" {
        if weekday == "*" {
            return Ok(PortableSchedule::Daily { hour, minute });
        }
        return Ok(PortableSchedule::Weekly {
            hour,
            minute,
            weekdays: portable_set(WEEKDAY, weekday)?,
        });
    }
    if weekday == "*" {
        let day = DAY.number(day)?;
        let month = if month == "*" {
            None
        } else {
            let available = portable_set(MONTH, month)?;
            match available.as_slice() {
                [month] => Some(*month),
                all if all.len() == 12 => None,
                _ => {
                    return Err(invalid(
                        "A monthly schedule must apply to one month or all months",
                    ));
                }
            }
        };
        return Ok(PortableSchedule::Monthly {
            hour,
            minute,
            day,
            month,
        });
    }
    Err(invalid(
        "Cron expression cannot be represented consistently on all platforms",
    ))
}

#[derive(Clone, Copy)]
enum CalendarRule {
    LastDay,
    LastWeekday,
    NearestWeekday(u32),
    LastOccurrence(u32),
    Occurrence { weekday: u32, occurrence: u32 },
}

#[derive(Default)]
struct Field {
    values: u64,
    wildcard: bool,
    calendar: Vec<CalendarRule>,
}

impl Field {
    fn parse(text: &str, range: Range) -> Result<Self> {
        let mut field = Self::default();
        let day = range.maximum == 31;
        let weekday = range.maximum == 7;
        if text == "*" || (text == "?" && (day || weekday)) {
            field.wildcard = true;
            field.values = range.values("*")?.into_iter().map(|value| 1 << value).sum();
            return Ok(field);
        }
        let text = text.to_ascii_uppercase();
        for segment in text.split(',') {
            let special = if day {
                match segment {
                    "L" => Some(CalendarRule::LastDay),
                    "LW" => Some(CalendarRule::LastWeekday),
                    _ => segment
                        .strip_suffix('W')
                        .map(|number| DAY.number(number).map(CalendarRule::NearestWeekday))
                        .transpose()?,
                }
            } else if weekday {
                if let Some((day, occurrence)) = segment.split_once('#') {
                    let occurrence = decimal(occurrence)
                        .filter(|value| occurrence.len() == 1 && (1..=5).contains(value))
                        .ok_or_else(|| {
                            invalid("Weekday occurrence must be between one and five")
                        })?;
                    Some(CalendarRule::Occurrence {
                        weekday: WEEKDAY.number(day)? % 7,
                        occurrence,
                    })
                } else {
                    segment
                        .strip_suffix('L')
                        .map(|number| {
                            WEEKDAY
                                .number(number)
                                .map(|value| CalendarRule::LastOccurrence(value % 7))
                        })
                        .transpose()?
                }
            } else {
                None
            };
            if let Some(rule) = special {
                field.calendar.push(rule);
            } else {
                for value in range.values(segment)? {
                    field.values |= 1 << if weekday { value % 7 } else { value };
                }
            }
        }
        Ok(field)
    }

    fn contains(&self, value: u32) -> bool {
        self.wildcard || self.values & (1 << value) != 0
    }
}

fn day_of_month(date: NaiveDate) -> u32 {
    (28..=31)
        .rev()
        .find(|day| date.with_day(*day).is_some())
        .unwrap_or(28)
}

fn nearest_weekday(date: NaiveDate, day: u32) -> Option<u32> {
    let weekday = date.with_day(day)?.weekday().num_days_from_sunday();
    match weekday {
        6 => Some(if day == 1 { 3 } else { day - 1 }),
        0 => Some(if day == day_of_month(date) {
            day - 2
        } else {
            day + 1
        }),
        _ => Some(day),
    }
}

impl CalendarRule {
    fn matches(self, date: NaiveDate) -> bool {
        let day = date.day();
        let weekday = date.weekday().num_days_from_sunday();
        match self {
            Self::LastDay => day == day_of_month(date),
            Self::LastWeekday => Some(day) == nearest_weekday(date, day_of_month(date)),
            Self::NearestWeekday(target) => Some(day) == nearest_weekday(date, target),
            Self::LastOccurrence(target) => weekday == target && day + 7 > day_of_month(date),
            Self::Occurrence {
                weekday: target,
                occurrence,
            } => weekday == target && (day - 1) / 7 + 1 == occurrence,
        }
    }
}

pub struct Expression {
    minute: Field,
    hour: Field,
    day: Field,
    month: Field,
    weekday: Field,
}

impl Expression {
    pub fn parse(text: &str) -> Result<Self> {
        let [minute, hour, day, month, weekday] = parts(text)?;
        Ok(Self {
            minute: Field::parse(minute, MINUTE)?,
            hour: Field::parse(hour, HOUR)?,
            day: Field::parse(day, DAY)?,
            month: Field::parse(month, MONTH)?,
            weekday: Field::parse(weekday, WEEKDAY)?,
        })
    }

    fn matches_date(&self, date: NaiveDate) -> bool {
        let matches = |field: &Field, value| {
            field.contains(value) || field.calendar.iter().any(|rule| rule.matches(date))
        };
        let day = matches(&self.day, date.day());
        let weekday = matches(&self.weekday, date.weekday().num_days_from_sunday());
        self.month.contains(date.month())
            && if self.day.wildcard || self.weekday.wildcard {
                day && weekday
            } else {
                day || weekday
            }
    }

    pub fn next<Tz: TimeZone>(&self, after: &DateTime<Tz>) -> Option<DateTime<Tz>> {
        let hours: Vec<_> = (0..24).filter(|hour| self.hour.contains(*hour)).collect();
        let minutes: Vec<_> = (0..60)
            .filter(|minute| self.minute.contains(*minute))
            .collect();
        let zone = after.timezone();
        let start = after.date_naive();
        for day in 0..366 * 5 {
            let date = start.checked_add_days(Days::new(day))?;
            if !self.matches_date(date) {
                continue;
            }
            for &hour in &hours {
                for &minute in &minutes {
                    let civil = date.and_hms_opt(hour, minute, 0)?;
                    if let Some(candidate) = zone.from_local_datetime(&civil).earliest()
                        && candidate > *after
                    {
                        return Some(candidate);
                    }
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn date(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, hour, minute, 0)
            .single()
            .unwrap()
    }

    #[test]
    fn matches_original_portable_schedule_shapes() {
        assert_eq!(
            portable_schedule("*/15 * * * *").unwrap(),
            PortableSchedule::Minute { interval: 15 }
        );
        assert_eq!(
            portable_schedule("2 */6 * * *").unwrap(),
            PortableSchedule::Hourly {
                interval: 6,
                minute: 2
            }
        );
        assert_eq!(
            portable_schedule("10 9 * * 1-3,7").unwrap(),
            PortableSchedule::Weekly {
                hour: 9,
                minute: 10,
                weekdays: vec![0, 1, 2, 3]
            }
        );
        assert_eq!(
            portable_schedule("45 7 12 2 *").unwrap(),
            PortableSchedule::Monthly {
                hour: 7,
                minute: 45,
                day: 12,
                month: Some(2)
            }
        );
        for value in ["*/7 * * * *", "3 12 * * MON", "0 12 1 1,6 *", "0 0 30 * 6"] {
            assert!(portable_schedule(value).is_err(), "{value}");
        }
    }

    #[test]
    fn evaluates_ranges_and_calendar_rules_and_skips_impossible_dates() {
        let reference = date(2026, 12, 1, 9, 16);
        for (value, expected) in [
            ("*/15 * * * *", date(2026, 12, 1, 9, 30)),
            ("0 9 L * ?", date(2026, 12, 31, 9, 0)),
            ("0 9 1W * *", date(2027, 1, 1, 9, 0)),
            ("0 9 ? * FRI#2", date(2026, 12, 11, 9, 0)),
            ("0 9 21 * FRI", date(2026, 12, 4, 9, 0)),
            ("10 2 29 FEB *", date(2028, 2, 29, 2, 10)),
        ] {
            assert_eq!(
                Expression::parse(value).unwrap().next(&reference),
                Some(expected),
                "{value}"
            );
        }
        for invalid in ["*/0 * * * *", "0 99 * * *", "0 0 1? * *", "0 * * JAN,"] {
            assert!(Expression::parse(invalid).is_err(), "{invalid}");
        }
        assert!(
            Expression::parse("0 9 31 FEB *")
                .unwrap()
                .next(&reference)
                .is_none()
        );
    }
}
