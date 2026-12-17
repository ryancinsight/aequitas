//! Calendar-aware elapsed time for "units since an epoch".
//!
//! [`horae::time::Instant`](https://github.com/ryancinsight/horae) is the time
//! point. This module converts a count of CF/UDUNITS time units into a
//! [`Time`] duration that an instant can add. It does not name an epoch and
//! it does not turn a year-month-day date into a count: that calendar
//! arithmetic, including the 1582 Gregorian cutover, stays with horae.
//!
//! A day is 86400 seconds on every calendar listed here. A month is one
//! twelfth of that calendar's mean year, which is the CF convention for the
//! `month` and `year` units (not a particular calendar month). `standard` and
//! `proleptic_gregorian` share the mean Gregorian year of 365.2425 days; they
//! differ only in the date algorithm horae owns.

use core::fmt;

use eunomia::RealField;

use super::exact::exact_f64_integer;
use super::quantities::Time;

/// CF `calendar` attribute.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Calendar {
    /// `standard` or `gregorian`: mean year 365.2425 days.
    Standard,
    /// `proleptic_gregorian`: the same mean year. The date cutover differs.
    ProlepticGregorian,
    /// `noleap` or `365_day`.
    NoLeap,
    /// `all_leap` or `366_day`.
    AllLeap,
    /// `360_day`: twelve months of 30 days.
    ThreeSixtyDay,
    /// `julian`: mean year 365.25 days.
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
    /// One twelfth of the calendar's mean year.
    Month,
    /// The calendar's mean year.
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
}

impl fmt::Display for CalendarError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Overflow => "calendar count overflowed",
            Self::Inexact => "elapsed seconds are not an exact binary64 integer",
            Self::UnknownName => "unknown CF calendar or time unit",
        })
    }
}

impl core::error::Error for CalendarError {}

const DAY: u64 = 86_400;
/// 365.2425 days: `86400 * 146097 / 400`.
const GREGORIAN_YEAR: u64 = 31_556_952;
const GREGORIAN_MONTH: u64 = 2_629_746;
/// 365.25 days.
const JULIAN_YEAR: u64 = 31_557_600;
const JULIAN_MONTH: u64 = 2_629_800;
/// 365 days.
const NO_LEAP_YEAR: u64 = 31_536_000;
const NO_LEAP_MONTH: u64 = 2_628_000;
/// 366 days.
const ALL_LEAP_YEAR: u64 = 31_622_400;
const ALL_LEAP_MONTH: u64 = 2_635_200;
/// 360 days, and a month of 30 days.
const DAY_360_YEAR: u64 = 31_104_000;
const DAY_360_MONTH: u64 = 2_592_000;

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
    /// Day and smaller units do not depend on the calendar.
    #[must_use]
    pub const fn seconds(self, unit: CalendarDuration) -> u64 {
        match unit {
            CalendarDuration::Second => 1,
            CalendarDuration::Minute => 60,
            CalendarDuration::Hour => 3_600,
            CalendarDuration::Day => DAY,
            CalendarDuration::Month => match self {
                Self::Standard | Self::ProlepticGregorian => GREGORIAN_MONTH,
                Self::NoLeap => NO_LEAP_MONTH,
                Self::AllLeap => ALL_LEAP_MONTH,
                Self::ThreeSixtyDay => DAY_360_MONTH,
                Self::Julian => JULIAN_MONTH,
            },
            CalendarDuration::Year => match self {
                Self::Standard | Self::ProlepticGregorian => GREGORIAN_YEAR,
                Self::NoLeap => NO_LEAP_YEAR,
                Self::AllLeap => ALL_LEAP_YEAR,
                Self::ThreeSixtyDay => DAY_360_YEAR,
                Self::Julian => JULIAN_YEAR,
            },
        }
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
/// Returns [`CalendarError::Overflow`] when the product does not fit in `i128`.
#[inline]
pub fn elapsed_seconds(
    count: i64,
    unit: CalendarDuration,
    calendar: Calendar,
) -> Result<i128, CalendarError> {
    let scale = i128::from(calendar.seconds(unit));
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
/// Returns [`CalendarError::Overflow`] from the integer product and
/// [`CalendarError::Inexact`] when the seconds are outside `[-2^53, 2^53]`.
#[inline]
pub fn elapsed_time<T: RealField>(
    count: i64,
    unit: CalendarDuration,
    calendar: Calendar,
) -> Result<Time<T>, CalendarError> {
    let seconds = elapsed_seconds(count, unit, calendar)?;
    let exact = exact_f64_integer(seconds).ok_or(CalendarError::Inexact)?;
    Ok(Time::from_base(T::from_f64(exact)))
}
