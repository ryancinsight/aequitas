//! Calendar-aware elapsed time for "units since an epoch".
//!
//! [`horae::time::Instant`](https://github.com/ryancinsight/horae) is the time
//! point. This module converts a count of CF/UDUNITS time units into a
//! [`Time`] duration that an instant can add. It does not name an epoch and
//! it does not turn a year-month-day date into a count: that calendar
//! arithmetic, including the 1582 Gregorian cutover, stays with horae.
//!
//! A day is 86400 seconds on every calendar listed here. `month` and `year`
//! are defined only where cftime defines them as an exact run of days:
//! `360_day` has a 30-day month and a 360-day year, and `noleap` / `365_day`
//! has a 365-day year and no month. Every other calendar rejects both units.
//! This is not the UDUNITS tropical year (365.242198781 days) that CF §4.4
//! uses for `year` on every calendar; that factor is not an integer second
//! count. Day and smaller units are unaffected.

use core::fmt;

use eunomia::RealField;

use super::exact::binary64_integer;
use super::quantities::Time;

/// CF `calendar` attribute.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Calendar {
    /// `standard` or `gregorian`. Month and year units are not defined.
    Standard,
    /// `proleptic_gregorian`. Month and year units are not defined.
    ProlepticGregorian,
    /// `noleap` or `365_day`.
    NoLeap,
    /// `all_leap` or `366_day`.
    AllLeap,
    /// `360_day`: twelve months of 30 days. The only calendar here with a month unit.
    ThreeSixtyDay,
    /// `julian`. Month and year units are not defined.
    Julian,
}

/// A duration unit in a CF `units` attribute (`days since ...`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CalendarDuration {
    /// One second.
    Second,
    /// Sixty seconds.
    Minute,
    /// 3600 seconds.
    Hour,
    /// 86400 seconds, on every calendar in [`Calendar`].
    Day,
    /// A month, only where cftime defines one (`360_day`: 30 days).
    Month,
    /// A year, only for `360_day` (360 days) and `noleap` / `365_day` (365 days).
    Year,
}

/// A count could not be converted into an elapsed time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CalendarError {
    /// The product does not fit in `i128`.
    Overflow,
    /// The second count is not an integer binary64 can store exactly.
    Inexact,
    /// The name is not a CF calendar or duration unit.
    UnknownName,
    /// `month` or `year` is not defined for this calendar.
    Undefined,
}

impl fmt::Display for CalendarError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Overflow => "calendar count overflowed",
            Self::Inexact => "elapsed seconds are not an exact binary64 integer",
            Self::UnknownName => "unknown CF calendar or time unit",
            Self::Undefined => "month or year is not defined for this calendar",
        })
    }
}

impl core::error::Error for CalendarError {}

const DAY: u64 = 86_400;
/// 365 days, the `noleap` / `365_day` year cftime accepts.
const NO_LEAP_YEAR: u64 = 365 * DAY;
/// 360 days, and a month of 30 days. cftime's `360_day` calendar.
const DAY_360_YEAR: u64 = 360 * DAY;
const DAY_360_MONTH: u64 = 30 * DAY;

impl Calendar {
    /// The CF names that denote this calendar.
    ///
    /// # Errors
    ///
    /// Returns [`CalendarError::UnknownName`] when `name` is not a CF calendar.
    #[inline]
    pub fn from_cf_name(name: &str) -> Result<Self, CalendarError> {
        match name {
            "standard" | "gregorian" => Ok(Self::Standard),
            "proleptic_gregorian" => Ok(Self::ProlepticGregorian),
            "noleap" | "365_day" => Ok(Self::NoLeap),
            "all_leap" | "366_day" => Ok(Self::AllLeap),
            "360_day" => Ok(Self::ThreeSixtyDay),
            "julian" => Ok(Self::Julian),
            _ => Err(CalendarError::UnknownName),
        }
    }

    /// Exact seconds in one unit of this calendar.
    ///
    /// Day and smaller units do not depend on the calendar. `None` means
    /// cftime does not define that unit for this calendar.
    #[must_use]
    pub const fn seconds(self, unit: CalendarDuration) -> Option<u64> {
        Some(match unit {
            CalendarDuration::Second => 1,
            CalendarDuration::Minute => 60,
            CalendarDuration::Hour => 3_600,
            CalendarDuration::Day => DAY,
            CalendarDuration::Month => match self {
                Self::ThreeSixtyDay => DAY_360_MONTH,
                Self::Standard
                | Self::ProlepticGregorian
                | Self::NoLeap
                | Self::AllLeap
                | Self::Julian => return None,
            },
            CalendarDuration::Year => match self {
                Self::ThreeSixtyDay => DAY_360_YEAR,
                Self::NoLeap => NO_LEAP_YEAR,
                Self::Standard | Self::ProlepticGregorian | Self::AllLeap | Self::Julian => {
                    return None;
                }
            },
        })
    }
}

impl CalendarDuration {
    /// Singular and plural CF/UDUNITS names (`day` and `days`).
    ///
    /// # Errors
    ///
    /// Returns [`CalendarError::UnknownName`] when `name` is not one of those units.
    #[inline]
    pub fn from_cf_name(name: &str) -> Result<Self, CalendarError> {
        match name {
            "second" | "seconds" | "sec" | "secs" | "s" => Ok(Self::Second),
            "minute" | "minutes" | "min" | "mins" => Ok(Self::Minute),
            "hour" | "hours" | "hr" | "hrs" | "h" => Ok(Self::Hour),
            "day" | "days" | "d" => Ok(Self::Day),
            "month" | "months" => Ok(Self::Month),
            "year" | "years" | "yr" | "yrs" => Ok(Self::Year),
            _ => Err(CalendarError::UnknownName),
        }
    }
}

/// Exact seconds in `count` units. Negative counts are times before the epoch.
///
/// # Errors
///
/// Returns [`CalendarError::Undefined`] when this calendar has no such unit,
/// and [`CalendarError::Overflow`] when the product does not fit in `i128`.
#[inline]
pub fn elapsed_seconds(
    count: i64,
    unit: CalendarDuration,
    calendar: Calendar,
) -> Result<i128, CalendarError> {
    let scale = i128::from(calendar.seconds(unit).ok_or(CalendarError::Undefined)?);
    i128::from(count)
        .checked_mul(scale)
        .ok_or(CalendarError::Overflow)
}

/// [`elapsed_seconds`] as a [`Time`], when the second count is an exact binary64 integer.
///
/// The scalar conversion is `T::from_f64` of that exact integer. A scalar
/// narrower than binary64 may round further; the exact second count remains
/// [`elapsed_seconds`].
///
/// # Errors
///
/// Returns [`CalendarError::Undefined`] when this calendar has no such unit,
/// [`CalendarError::Overflow`] from the integer product, and
/// [`CalendarError::Inexact`] when the seconds are outside `[-2^53, 2^53]`.
#[inline]
pub fn elapsed_time<T: RealField>(
    count: i64,
    unit: CalendarDuration,
    calendar: Calendar,
) -> Result<Time<T>, CalendarError> {
    let seconds = elapsed_seconds(count, unit, calendar)?;
    let exact = binary64_integer(seconds).ok_or(CalendarError::Inexact)?;
    Ok(Time::from_base(T::from_f64(exact)))
}
