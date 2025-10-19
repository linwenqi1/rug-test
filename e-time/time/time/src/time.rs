//! The [`Time`] struct and its associated `impl`s.

use core::fmt;
use core::ops::{Add, Sub};
use core::time::Duration as StdDuration;
#[cfg(feature = "formatting")]
use std::io;

use crate::convert::*;
#[cfg(feature = "formatting")]
use crate::formatting::Formattable;
#[cfg(feature = "parsing")]
use crate::parsing::Parsable;
use crate::util::DateAdjustment;
use crate::{error, Duration};

/// By explicitly inserting this enum where padding is expected, the compiler is able to better
/// perform niche value optimization.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Padding {
    #[allow(clippy::missing_docs_in_private_items)]
    Optimize,
}

/// The clock time within a given date. Nanosecond precision.
///
/// All minutes are assumed to have exactly 60 seconds; no attempt is made to handle leap seconds
/// (either positive or negative).
///
/// When comparing two `Time`s, they are assumed to be in the same calendar date.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Time {
    #[allow(clippy::missing_docs_in_private_items)]
    hour: u8,
    #[allow(clippy::missing_docs_in_private_items)]
    minute: u8,
    #[allow(clippy::missing_docs_in_private_items)]
    second: u8,
    #[allow(clippy::missing_docs_in_private_items)]
    nanosecond: u32,
    #[allow(clippy::missing_docs_in_private_items)]
    padding: Padding,
}

impl Time {
    /// Create a `Time` that is exactly midnight.
    ///
    /// ```rust
    /// # use time::Time;
    /// # use time_macros::time;
    /// assert_eq!(Time::MIDNIGHT, time!(0:00));
    /// ```
    pub const MIDNIGHT: Self = Self::__from_hms_nanos_unchecked(0, 0, 0, 0);

    /// The smallest value that can be represented by `Time`.
    ///
    /// `00:00:00.0`
    pub(crate) const MIN: Self = Self::__from_hms_nanos_unchecked(0, 0, 0, 0);

    /// The largest value that can be represented by `Time`.
    ///
    /// `23:59:59.999_999_999`
    pub(crate) const MAX: Self = Self::__from_hms_nanos_unchecked(23, 59, 59, 999_999_999);

    // region: constructors
    /// Create a `Time` from its components.
    #[doc(hidden)]
    pub const fn __from_hms_nanos_unchecked(
        hour: u8,
        minute: u8,
        second: u8,
        nanosecond: u32,
    ) -> Self {
        debug_assert!(hour < Hour.per(Day));
        debug_assert!(minute < Minute.per(Hour));
        debug_assert!(second < Second.per(Minute));
        debug_assert!(nanosecond < Nanosecond.per(Second));

        Self {
            hour,
            minute,
            second,
            nanosecond,
            padding: Padding::Optimize,
        }
    }

    /// Attempt to create a `Time` from the hour, minute, and second.
    ///
    /// ```rust
    /// # use time::Time;
    /// assert!(Time::from_hms(1, 2, 3).is_ok());
    /// ```
    ///
    /// ```rust
    /// # use time::Time;
    /// assert!(Time::from_hms(24, 0, 0).is_err()); // 24 isn't a valid hour.
    /// assert!(Time::from_hms(0, 60, 0).is_err()); // 60 isn't a valid minute.
    /// assert!(Time::from_hms(0, 0, 60).is_err()); // 60 isn't a valid second.
    /// ```
    pub const fn from_hms(hour: u8, minute: u8, second: u8) -> Result<Self, error::ComponentRange> {
        ensure_value_in_range!(hour in 0 => Hour.per(Day) - 1);
        ensure_value_in_range!(minute in 0 => Minute.per(Hour) - 1);
        ensure_value_in_range!(second in 0 => Second.per(Minute) - 1);
        Ok(Self::__from_hms_nanos_unchecked(hour, minute, second, 0))
    }

    /// Attempt to create a `Time` from the hour, minute, second, and millisecond.
    ///
    /// ```rust
    /// # use time::Time;
    /// assert!(Time::from_hms_milli(1, 2, 3, 4).is_ok());
    /// ```
    ///
    /// ```rust
    /// # use time::Time;
    /// assert!(Time::from_hms_milli(24, 0, 0, 0).is_err()); // 24 isn't a valid hour.
    /// assert!(Time::from_hms_milli(0, 60, 0, 0).is_err()); // 60 isn't a valid minute.
    /// assert!(Time::from_hms_milli(0, 0, 60, 0).is_err()); // 60 isn't a valid second.
    /// assert!(Time::from_hms_milli(0, 0, 0, 1_000).is_err()); // 1_000 isn't a valid millisecond.
    /// ```
    pub const fn from_hms_milli(
        hour: u8,
        minute: u8,
        second: u8,
        millisecond: u16,
    ) -> Result<Self, error::ComponentRange> {
        ensure_value_in_range!(hour in 0 => Hour.per(Day) - 1);
        ensure_value_in_range!(minute in 0 => Minute.per(Hour) - 1);
        ensure_value_in_range!(second in 0 => Second.per(Minute) - 1);
        ensure_value_in_range!(millisecond in 0 => Millisecond.per(Second) - 1);
        Ok(Self::__from_hms_nanos_unchecked(
            hour,
            minute,
            second,
            millisecond as u32 * Nanosecond.per(Millisecond),
        ))
    }

    /// Attempt to create a `Time` from the hour, minute, second, and microsecond.
    ///
    /// ```rust
    /// # use time::Time;
    /// assert!(Time::from_hms_micro(1, 2, 3, 4).is_ok());
    /// ```
    ///
    /// ```rust
    /// # use time::Time;
    /// assert!(Time::from_hms_micro(24, 0, 0, 0).is_err()); // 24 isn't a valid hour.
    /// assert!(Time::from_hms_micro(0, 60, 0, 0).is_err()); // 60 isn't a valid minute.
    /// assert!(Time::from_hms_micro(0, 0, 60, 0).is_err()); // 60 isn't a valid second.
    /// assert!(Time::from_hms_micro(0, 0, 0, 1_000_000).is_err()); // 1_000_000 isn't a valid microsecond.
    /// ```
    pub const fn from_hms_micro(
        hour: u8,
        minute: u8,
        second: u8,
        microsecond: u32,
    ) -> Result<Self, error::ComponentRange> {
        ensure_value_in_range!(hour in 0 => Hour.per(Day) - 1);
        ensure_value_in_range!(minute in 0 => Minute.per(Hour) - 1);
        ensure_value_in_range!(second in 0 => Second.per(Minute) - 1);
        ensure_value_in_range!(microsecond in 0 => Microsecond.per(Second) - 1);
        Ok(Self::__from_hms_nanos_unchecked(
            hour,
            minute,
            second,
            microsecond * Nanosecond.per(Microsecond) as u32,
        ))
    }

    /// Attempt to create a `Time` from the hour, minute, second, and nanosecond.
    ///
    /// ```rust
    /// # use time::Time;
    /// assert!(Time::from_hms_nano(1, 2, 3, 4).is_ok());
    /// ```
    ///
    /// ```rust
    /// # use time::Time;
    /// assert!(Time::from_hms_nano(24, 0, 0, 0).is_err()); // 24 isn't a valid hour.
    /// assert!(Time::from_hms_nano(0, 60, 0, 0).is_err()); // 60 isn't a valid minute.
    /// assert!(Time::from_hms_nano(0, 0, 60, 0).is_err()); // 60 isn't a valid second.
    /// assert!(Time::from_hms_nano(0, 0, 0, 1_000_000_000).is_err()); // 1_000_000_000 isn't a valid nanosecond.
    /// ```
    pub const fn from_hms_nano(
        hour: u8,
        minute: u8,
        second: u8,
        nanosecond: u32,
    ) -> Result<Self, error::ComponentRange> {
        ensure_value_in_range!(hour in 0 => Hour.per(Day) - 1);
        ensure_value_in_range!(minute in 0 => Minute.per(Hour) - 1);
        ensure_value_in_range!(second in 0 => Second.per(Minute) - 1);
        ensure_value_in_range!(nanosecond in 0 => Nanosecond.per(Second) - 1);
        Ok(Self::__from_hms_nanos_unchecked(
            hour, minute, second, nanosecond,
        ))
    }
    // endregion constructors

    // region: getters
    /// Get the clock hour, minute, and second.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00:00).as_hms(), (0, 0, 0));
    /// assert_eq!(time!(23:59:59).as_hms(), (23, 59, 59));
    /// ```
    pub const fn as_hms(self) -> (u8, u8, u8) {
        (self.hour, self.minute, self.second)
    }

    /// Get the clock hour, minute, second, and millisecond.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00:00).as_hms_milli(), (0, 0, 0, 0));
    /// assert_eq!(time!(23:59:59.999).as_hms_milli(), (23, 59, 59, 999));
    /// ```
    pub const fn as_hms_milli(self) -> (u8, u8, u8, u16) {
        (
            self.hour,
            self.minute,
            self.second,
            (self.nanosecond / Nanosecond.per(Millisecond)) as u16,
        )
    }

    /// Get the clock hour, minute, second, and microsecond.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00:00).as_hms_micro(), (0, 0, 0, 0));
    /// assert_eq!(
    ///     time!(23:59:59.999_999).as_hms_micro(),
    ///     (23, 59, 59, 999_999)
    /// );
    /// ```
    pub const fn as_hms_micro(self) -> (u8, u8, u8, u32) {
        (
            self.hour,
            self.minute,
            self.second,
            self.nanosecond / Nanosecond.per(Microsecond) as u32,
        )
    }

    /// Get the clock hour, minute, second, and nanosecond.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00:00).as_hms_nano(), (0, 0, 0, 0));
    /// assert_eq!(
    ///     time!(23:59:59.999_999_999).as_hms_nano(),
    ///     (23, 59, 59, 999_999_999)
    /// );
    /// ```
    pub const fn as_hms_nano(self) -> (u8, u8, u8, u32) {
        (self.hour, self.minute, self.second, self.nanosecond)
    }

    /// Get the clock hour.
    ///
    /// The returned value will always be in the range `0..24`.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00:00).hour(), 0);
    /// assert_eq!(time!(23:59:59).hour(), 23);
    /// ```
    pub const fn hour(self) -> u8 {
        self.hour
    }

    /// Get the minute within the hour.
    ///
    /// The returned value will always be in the range `0..60`.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00:00).minute(), 0);
    /// assert_eq!(time!(23:59:59).minute(), 59);
    /// ```
    pub const fn minute(self) -> u8 {
        self.minute
    }

    /// Get the second within the minute.
    ///
    /// The returned value will always be in the range `0..60`.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00:00).second(), 0);
    /// assert_eq!(time!(23:59:59).second(), 59);
    /// ```
    pub const fn second(self) -> u8 {
        self.second
    }

    /// Get the milliseconds within the second.
    ///
    /// The returned value will always be in the range `0..1_000`.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00).millisecond(), 0);
    /// assert_eq!(time!(23:59:59.999).millisecond(), 999);
    /// ```
    pub const fn millisecond(self) -> u16 {
        (self.nanosecond / Nanosecond.per(Millisecond)) as _
    }

    /// Get the microseconds within the second.
    ///
    /// The returned value will always be in the range `0..1_000_000`.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00).microsecond(), 0);
    /// assert_eq!(time!(23:59:59.999_999).microsecond(), 999_999);
    /// ```
    pub const fn microsecond(self) -> u32 {
        self.nanosecond / Nanosecond.per(Microsecond) as u32
    }

    /// Get the nanoseconds within the second.
    ///
    /// The returned value will always be in the range `0..1_000_000_000`.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00).nanosecond(), 0);
    /// assert_eq!(time!(23:59:59.999_999_999).nanosecond(), 999_999_999);
    /// ```
    pub const fn nanosecond(self) -> u32 {
        self.nanosecond
    }
    // endregion getters

    // region: arithmetic helpers
    /// Add the sub-day time of the [`Duration`] to the `Time`. Wraps on overflow, returning whether
    /// the date is different.
    pub(crate) const fn adjusting_add(self, duration: Duration) -> (DateAdjustment, Self) {
        let mut nanoseconds = self.nanosecond as i32 + duration.subsec_nanoseconds();
        let mut seconds =
            self.second as i8 + (duration.whole_seconds() % Second.per(Minute) as i64) as i8;
        let mut minutes =
            self.minute as i8 + (duration.whole_minutes() % Minute.per(Hour) as i64) as i8;
        let mut hours = self.hour as i8 + (duration.whole_hours() % Hour.per(Day) as i64) as i8;
        let mut date_adjustment = DateAdjustment::None;

        cascade!(nanoseconds in 0..Nanosecond.per(Second) as _ => seconds);
        cascade!(seconds in 0..Second.per(Minute) as _ => minutes);
        cascade!(minutes in 0..Minute.per(Hour) as _ => hours);
        if hours >= Hour.per(Day) as _ {
            hours -= Hour.per(Day) as i8;
            date_adjustment = DateAdjustment::Next;
        } else if hours < 0 {
            hours += Hour.per(Day) as i8;
            date_adjustment = DateAdjustment::Previous;
        }

        (
            date_adjustment,
            Self::__from_hms_nanos_unchecked(
                hours as _,
                minutes as _,
                seconds as _,
                nanoseconds as _,
            ),
        )
    }

    /// Subtract the sub-day time of the [`Duration`] to the `Time`. Wraps on overflow, returning
    /// whether the date is different.
    pub(crate) const fn adjusting_sub(self, duration: Duration) -> (DateAdjustment, Self) {
        let mut nanoseconds = self.nanosecond as i32 - duration.subsec_nanoseconds();
        let mut seconds =
            self.second as i8 - (duration.whole_seconds() % Second.per(Minute) as i64) as i8;
        let mut minutes =
            self.minute as i8 - (duration.whole_minutes() % Minute.per(Hour) as i64) as i8;
        let mut hours = self.hour as i8 - (duration.whole_hours() % Hour.per(Day) as i64) as i8;
        let mut date_adjustment = DateAdjustment::None;

        cascade!(nanoseconds in 0..Nanosecond.per(Second) as _ => seconds);
        cascade!(seconds in 0..Second.per(Minute) as _ => minutes);
        cascade!(minutes in 0..Minute.per(Hour) as _ => hours);
        if hours >= Hour.per(Day) as _ {
            hours -= Hour.per(Day) as i8;
            date_adjustment = DateAdjustment::Next;
        } else if hours < 0 {
            hours += Hour.per(Day) as i8;
            date_adjustment = DateAdjustment::Previous;
        }

        (
            date_adjustment,
            Self::__from_hms_nanos_unchecked(
                hours as _,
                minutes as _,
                seconds as _,
                nanoseconds as _,
            ),
        )
    }

    /// Add the sub-day time of the [`std::time::Duration`] to the `Time`. Wraps on overflow,
    /// returning whether the date is the previous date as the first element of the tuple.
    pub(crate) const fn adjusting_add_std(self, duration: StdDuration) -> (bool, Self) {
        let mut nanosecond = self.nanosecond + duration.subsec_nanos();
        let mut second = self.second + (duration.as_secs() % Second.per(Minute) as u64) as u8;
        let mut minute = self.minute
            + ((duration.as_secs() / Second.per(Minute) as u64) % Minute.per(Hour) as u64) as u8;
        let mut hour = self.hour
            + ((duration.as_secs() / Second.per(Hour) as u64) % Hour.per(Day) as u64) as u8;
        let mut is_next_day = false;

        cascade!(nanosecond in 0..Nanosecond.per(Second) => second);
        cascade!(second in 0..Second.per(Minute) => minute);
        cascade!(minute in 0..Minute.per(Hour) => hour);
        if hour >= Hour.per(Day) {
            hour -= Hour.per(Day);
            is_next_day = true;
        }

        (
            is_next_day,
            Self::__from_hms_nanos_unchecked(hour, minute, second, nanosecond),
        )
    }

    /// Subtract the sub-day time of the [`std::time::Duration`] to the `Time`. Wraps on overflow,
    /// returning whether the date is the previous date as the first element of the tuple.
    pub(crate) const fn adjusting_sub_std(self, duration: StdDuration) -> (bool, Self) {
        let mut nanosecond = self.nanosecond as i32 - duration.subsec_nanos() as i32;
        let mut second = self.second as i8 - (duration.as_secs() % Second.per(Minute) as u64) as i8;
        let mut minute = self.minute as i8
            - ((duration.as_secs() / Second.per(Minute) as u64) % Minute.per(Hour) as u64) as i8;
        let mut hour = self.hour as i8
            - ((duration.as_secs() / Second.per(Hour) as u64) % Hour.per(Day) as u64) as i8;
        let mut is_previous_day = false;

        cascade!(nanosecond in 0..Nanosecond.per(Second) as _ => second);
        cascade!(second in 0..Second.per(Minute) as _ => minute);
        cascade!(minute in 0..Minute.per(Hour) as _ => hour);
        if hour < 0 {
            hour += Hour.per(Day) as i8;
            is_previous_day = true;
        }

        (
            is_previous_day,
            Self::__from_hms_nanos_unchecked(hour as _, minute as _, second as _, nanosecond as _),
        )
    }
    // endregion arithmetic helpers

    // region: replacement
    /// Replace the clock hour.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(
    ///     time!(01:02:03.004_005_006).replace_hour(7),
    ///     Ok(time!(07:02:03.004_005_006))
    /// );
    /// assert!(time!(01:02:03.004_005_006).replace_hour(24).is_err()); // 24 isn't a valid hour
    /// ```
    #[must_use = "This method does not mutate the original `Time`."]
    pub const fn replace_hour(self, hour: u8) -> Result<Self, error::ComponentRange> {
        ensure_value_in_range!(hour in 0 => Hour.per(Day) - 1);
        Ok(Self::__from_hms_nanos_unchecked(
            hour,
            self.minute,
            self.second,
            self.nanosecond,
        ))
    }

    /// Replace the minutes within the hour.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(
    ///     time!(01:02:03.004_005_006).replace_minute(7),
    ///     Ok(time!(01:07:03.004_005_006))
    /// );
    /// assert!(time!(01:02:03.004_005_006).replace_minute(60).is_err()); // 60 isn't a valid minute
    /// ```
    #[must_use = "This method does not mutate the original `Time`."]
    pub const fn replace_minute(self, minute: u8) -> Result<Self, error::ComponentRange> {
        ensure_value_in_range!(minute in 0 => Minute.per(Hour) - 1);
        Ok(Self::__from_hms_nanos_unchecked(
            self.hour,
            minute,
            self.second,
            self.nanosecond,
        ))
    }

    /// Replace the seconds within the minute.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(
    ///     time!(01:02:03.004_005_006).replace_second(7),
    ///     Ok(time!(01:02:07.004_005_006))
    /// );
    /// assert!(time!(01:02:03.004_005_006).replace_second(60).is_err()); // 60 isn't a valid second
    /// ```
    #[must_use = "This method does not mutate the original `Time`."]
    pub const fn replace_second(self, second: u8) -> Result<Self, error::ComponentRange> {
        ensure_value_in_range!(second in 0 => Second.per(Minute) - 1);
        Ok(Self::__from_hms_nanos_unchecked(
            self.hour,
            self.minute,
            second,
            self.nanosecond,
        ))
    }

    /// Replace the milliseconds within the second.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(
    ///     time!(01:02:03.004_005_006).replace_millisecond(7),
    ///     Ok(time!(01:02:03.007))
    /// );
    /// assert!(time!(01:02:03.004_005_006).replace_millisecond(1_000).is_err()); // 1_000 isn't a valid millisecond
    /// ```
    #[must_use = "This method does not mutate the original `Time`."]
    pub const fn replace_millisecond(
        self,
        millisecond: u16,
    ) -> Result<Self, error::ComponentRange> {
        ensure_value_in_range!(millisecond in 0 => Millisecond.per(Second) - 1);
        Ok(Self::__from_hms_nanos_unchecked(
            self.hour,
            self.minute,
            self.second,
            millisecond as u32 * Nanosecond.per(Millisecond),
        ))
    }

    /// Replace the microseconds within the second.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(
    ///     time!(01:02:03.004_005_006).replace_microsecond(7_008),
    ///     Ok(time!(01:02:03.007_008))
    /// );
    /// assert!(time!(01:02:03.004_005_006).replace_microsecond(1_000_000).is_err()); // 1_000_000 isn't a valid microsecond
    /// ```
    #[must_use = "This method does not mutate the original `Time`."]
    pub const fn replace_microsecond(
        self,
        microsecond: u32,
    ) -> Result<Self, error::ComponentRange> {
        ensure_value_in_range!(microsecond in 0 => Microsecond.per(Second) - 1);
        Ok(Self::__from_hms_nanos_unchecked(
            self.hour,
            self.minute,
            self.second,
            microsecond * Nanosecond.per(Microsecond) as u32,
        ))
    }

    /// Replace the nanoseconds within the second.
    ///
    /// ```rust
    /// # use time_macros::time;
    /// assert_eq!(
    ///     time!(01:02:03.004_005_006).replace_nanosecond(7_008_009),
    ///     Ok(time!(01:02:03.007_008_009))
    /// );
    /// assert!(time!(01:02:03.004_005_006).replace_nanosecond(1_000_000_000).is_err()); // 1_000_000_000 isn't a valid nanosecond
    /// ```
    #[must_use = "This method does not mutate the original `Time`."]
    pub const fn replace_nanosecond(self, nanosecond: u32) -> Result<Self, error::ComponentRange> {
        ensure_value_in_range!(nanosecond in 0 => Nanosecond.per(Second) - 1);
        Ok(Self::__from_hms_nanos_unchecked(
            self.hour,
            self.minute,
            self.second,
            nanosecond,
        ))
    }
    // endregion replacement
}

// region: formatting & parsing
#[cfg(feature = "formatting")]
impl Time {
    /// Format the `Time` using the provided [format description](crate::format_description).
    pub fn format_into(
        self,
        output: &mut impl io::Write,
        format: &(impl Formattable + ?Sized),
    ) -> Result<usize, crate::error::Format> {
        format.format_into(output, None, Some(self), None)
    }

    /// Format the `Time` using the provided [format description](crate::format_description).
    ///
    /// ```rust
    /// # use time::format_description;
    /// # use time_macros::time;
    /// let format = format_description::parse("[hour]:[minute]:[second]")?;
    /// assert_eq!(time!(12:00).format(&format)?, "12:00:00");
    /// # Ok::<_, time::Error>(())
    /// ```
    pub fn format(
        self,
        format: &(impl Formattable + ?Sized),
    ) -> Result<String, crate::error::Format> {
        format.format(None, Some(self), None)
    }
}

#[cfg(feature = "parsing")]
impl Time {
    /// Parse a `Time` from the input using the provided [format
    /// description](crate::format_description).
    ///
    /// ```rust
    /// # use time::Time;
    /// # use time_macros::{time, format_description};
    /// let format = format_description!("[hour]:[minute]:[second]");
    /// assert_eq!(Time::parse("12:00:00", &format)?, time!(12:00));
    /// # Ok::<_, time::Error>(())
    /// ```
    pub fn parse(
        input: &str,
        description: &(impl Parsable + ?Sized),
    ) -> Result<Self, error::Parse> {
        description.parse_time(input.as_bytes())
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (value, width) = match self.nanosecond() {
            nanos if nanos % 10 != 0 => (nanos, 9),
            nanos if (nanos / 10) % 10 != 0 => (nanos / 10, 8),
            nanos if (nanos / 100) % 10 != 0 => (nanos / 100, 7),
            nanos if (nanos / 1_000) % 10 != 0 => (nanos / 1_000, 6),
            nanos if (nanos / 10_000) % 10 != 0 => (nanos / 10_000, 5),
            nanos if (nanos / 100_000) % 10 != 0 => (nanos / 100_000, 4),
            nanos if (nanos / 1_000_000) % 10 != 0 => (nanos / 1_000_000, 3),
            nanos if (nanos / 10_000_000) % 10 != 0 => (nanos / 10_000_000, 2),
            nanos => (nanos / 100_000_000, 1),
        };
        write!(
            f,
            "{}:{:02}:{:02}.{value:0width$}",
            self.hour, self.minute, self.second,
        )
    }
}

impl fmt::Debug for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
// endregion formatting & parsing

// region: trait impls
impl Add<Duration> for Time {
    type Output = Self;

    /// Add the sub-day time of the [`Duration`] to the `Time`. Wraps on overflow.
    ///
    /// ```rust
    /// # use time::ext::NumericalDuration;
    /// # use time_macros::time;
    /// assert_eq!(time!(12:00) + 2.hours(), time!(14:00));
    /// assert_eq!(time!(0:00:01) + (-2).seconds(), time!(23:59:59));
    /// ```
    fn add(self, duration: Duration) -> Self::Output {
        self.adjusting_add(duration).1
    }
}

impl Add<StdDuration> for Time {
    type Output = Self;

    /// Add the sub-day time of the [`std::time::Duration`] to the `Time`. Wraps on overflow.
    ///
    /// ```rust
    /// # use time::ext::NumericalStdDuration;
    /// # use time_macros::time;
    /// assert_eq!(time!(12:00) + 2.std_hours(), time!(14:00));
    /// assert_eq!(time!(23:59:59) + 2.std_seconds(), time!(0:00:01));
    /// ```
    fn add(self, duration: StdDuration) -> Self::Output {
        self.adjusting_add_std(duration).1
    }
}

impl_add_assign!(Time: Duration, StdDuration);

impl Sub<Duration> for Time {
    type Output = Self;

    /// Subtract the sub-day time of the [`Duration`] from the `Time`. Wraps on overflow.
    ///
    /// ```rust
    /// # use time::ext::NumericalDuration;
    /// # use time_macros::time;
    /// assert_eq!(time!(14:00) - 2.hours(), time!(12:00));
    /// assert_eq!(time!(23:59:59) - (-2).seconds(), time!(0:00:01));
    /// ```
    fn sub(self, duration: Duration) -> Self::Output {
        self.adjusting_sub(duration).1
    }
}

impl Sub<StdDuration> for Time {
    type Output = Self;

    /// Subtract the sub-day time of the [`std::time::Duration`] from the `Time`. Wraps on overflow.
    ///
    /// ```rust
    /// # use time::ext::NumericalStdDuration;
    /// # use time_macros::time;
    /// assert_eq!(time!(14:00) - 2.std_hours(), time!(12:00));
    /// assert_eq!(time!(0:00:01) - 2.std_seconds(), time!(23:59:59));
    /// ```
    fn sub(self, duration: StdDuration) -> Self::Output {
        self.adjusting_sub_std(duration).1
    }
}

impl_sub_assign!(Time: Duration, StdDuration);

impl Sub for Time {
    type Output = Duration;

    /// Subtract two `Time`s, returning the [`Duration`] between. This assumes both `Time`s are in
    /// the same calendar day.
    ///
    /// ```rust
    /// # use time::ext::NumericalDuration;
    /// # use time_macros::time;
    /// assert_eq!(time!(0:00) - time!(0:00), 0.seconds());
    /// assert_eq!(time!(1:00) - time!(0:00), 1.hours());
    /// assert_eq!(time!(0:00) - time!(1:00), (-1).hours());
    /// assert_eq!(time!(0:00) - time!(23:00), (-23).hours());
    /// ```
    fn sub(self, rhs: Self) -> Self::Output {
        let hour_diff = (self.hour as i8) - (rhs.hour as i8);
        let minute_diff = (self.minute as i8) - (rhs.minute as i8);
        let second_diff = (self.second as i8) - (rhs.second as i8);
        let nanosecond_diff = (self.nanosecond as i32) - (rhs.nanosecond as i32);

        let seconds = hour_diff as i64 * Second.per(Hour) as i64
            + minute_diff as i64 * Second.per(Minute) as i64
            + second_diff as i64;

        let (seconds, nanoseconds) = if seconds > 0 && nanosecond_diff < 0 {
            (seconds - 1, nanosecond_diff + Nanosecond.per(Second) as i32)
        } else if seconds < 0 && nanosecond_diff > 0 {
            (seconds + 1, nanosecond_diff - Nanosecond.per(Second) as i32)
        } else {
            (seconds, nanosecond_diff)
        };

        Duration::new_unchecked(seconds, nanoseconds)
    }
}
// endregion trait impls
#[cfg(test)]
mod tests_rug_439 {
    use super::*;
    use crate::Time;
    
    #[test]
    fn test_rug() {
        let mut p0: u8 = 13; // Sample hour value
        let mut p1: u8 = 45; // Sample minute value
        let mut p2: u8 = 30; // Sample second value
        let mut p3: u32 = 500_000_000; // Sample nanosecond value

        Time::__from_hms_nanos_unchecked(p0, p1, p2, p3);
    }
}#[cfg(test)]
mod tests_rug_440 {
    use super::*;
    use crate::{Time, error::ComponentRange};

    #[test]
    fn test_valid_time() {
        let p0: u8 = 1;   // Sample hour
        let p1: u8 = 2;   // Sample minute
        let p2: u8 = 3;   // Sample second

        assert!(Time::from_hms(p0, p1, p2).is_ok());
    }

    #[test]
    fn test_invalid_hour() {
        let p0: u8 = 24;  // Invalid hour
        let p1: u8 = 0;
        let p2: u8 = 0;

        assert!(Time::from_hms(p0, p1, p2).is_err());
    }

    #[test]
    fn test_invalid_minute() {
        let p0: u8 = 0;
        let p1: u8 = 60;  // Invalid minute
        let p2: u8 = 0;

        assert!(Time::from_hms(p0, p1, p2).is_err());
    }

    #[test]
    fn test_invalid_second() {
        let p0: u8 = 0;
        let p1: u8 = 0;
        let p2: u8 = 60;  // Invalid second

        assert!(Time::from_hms(p0, p1, p2).is_err());
    }
}#[cfg(test)]
mod tests_rug_441 {
    use super::*;
    use crate::Time;

    #[test]
    fn test_rug() {
        let mut p0: u8 = 1;
        let mut p1: u8 = 2;
        let mut p2: u8 = 3;
        let mut p3: u16 = 4;

        assert!(Time::from_hms_milli(p0, p1, p2, p3).is_ok());
    }

    #[test]
    fn test_invalid_hour() {
        let p0: u8 = 24;
        let p1: u8 = 0;
        let p2: u8 = 0;
        let p3: u16 = 0;

        assert!(Time::from_hms_milli(p0, p1, p2, p3).is_err());
    }

    #[test]
    fn test_invalid_minute() {
        let p0: u8 = 0;
        let p1: u8 = 60;
        let p2: u8 = 0;
        let p3: u16 = 0;

        assert!(Time::from_hms_milli(p0, p1, p2, p3).is_err());
    }

    #[test]
    fn test_invalid_second() {
        let p0: u8 = 0;
        let p1: u8 = 0;
        let p2: u8 = 60;
        let p3: u16 = 0;

        assert!(Time::from_hms_milli(p0, p1, p2, p3).is_err());
    }

    #[test]
    fn test_invalid_millisecond() {
        let p0: u8 = 0;
        let p1: u8 = 0;
        let p2: u8 = 0;
        let p3: u16 = 1_000;

        assert!(Time::from_hms_milli(p0, p1, p2, p3).is_err());
    }
}#[cfg(test)]
mod tests_rug_442 {
    use super::*;
    use crate::Time;

    #[test]
    fn test_rug() {
        let mut p0: u8 = 1;
        let mut p1: u8 = 2;
        let mut p2: u8 = 3;
        let mut p3: u32 = 4;

        assert!(Time::from_hms_micro(p0, p1, p2, p3).is_ok());

        // Additional test cases based on the provided examples
        let invalid_hour: u8 = 24;
        let invalid_minute: u8 = 60;
        let invalid_second: u8 = 60;
        let invalid_microsecond: u32 = 1_000_000;

        assert!(Time::from_hms_micro(invalid_hour, p1, p2, p3).is_err());
        assert!(Time::from_hms_micro(p0, invalid_minute, p2, p3).is_err());
        assert!(Time::from_hms_micro(p0, p1, invalid_second, p3).is_err());
        assert!(Time::from_hms_micro(p0, p1, p2, invalid_microsecond).is_err());
    }
}#[cfg(test)]
mod tests_rug_443 {
    use super::*;
    use crate::Time;

    #[test]
    fn test_rug() {
        let mut p0: u8 = 1;
        let mut p1: u8 = 2;
        let mut p2: u8 = 3;
        let mut p3: u32 = 4;

        assert!(Time::from_hms_nano(p0, p1, p2, p3).is_ok());

        p0 = 24;
        assert!(Time::from_hms_nano(p0, p1, p2, p3).is_err());

        p0 = 0;
        p1 = 60;
        assert!(Time::from_hms_nano(p0, p1, p2, p3).is_err());

        p1 = 0;
        p2 = 60;
        assert!(Time::from_hms_nano(p0, p1, p2, p3).is_err());

        p2 = 0;
        p3 = 1_000_000_000;
        assert!(Time::from_hms_nano(p0, p1, p2, p3).is_err());
    }
}#[cfg(test)]
mod tests_rug_445 {
    use super::*;
    use crate::{Date, PrimitiveDateTime, Time};

    #[test]
    fn test_rug() {
        let t1: Time = Time::__from_hms_nanos_unchecked(0, 0, 0, 0);
        let t2: Time = Time::__from_hms_nanos_unchecked(23, 59, 59, 999_000_000);

        assert_eq!(t1.as_hms_milli(), (0, 0, 0, 0));
        assert_eq!(t2.as_hms_milli(), (23, 59, 59, 999));
    }
}#[cfg(test)]
mod tests_rug_448 {
    use super::*;
    use crate::{Date, PrimitiveDateTime, Time, UtcOffset};

    #[test]
    fn test_rug() {
        let p0: Time = Time::__from_hms_nanos_unchecked(23, 59, 59, 0);

        assert_eq!(p0.hour(), 23);
    }
}#[cfg(test)]
mod tests_rug_453 {
    use super::*;
    use crate::{Date, PrimitiveDateTime, Time, UtcOffset};

    #[test]
    fn test_nanosecond() {
        let p0: Time = Time::__from_hms_nanos_unchecked(23, 59, 59, 999_999_999);

        assert_eq!(p0.nanosecond(), 999_999_999);
    }

    #[test]
    fn test_nanosecond_zero() {
        let p1: Time = Time::__from_hms_nanos_unchecked(0, 0, 0, 0);

        assert_eq!(p1.nanosecond(), 0);
    }
}#[cfg(test)]
mod tests_rug_454 {
    use super::*;
    use crate::{Time, Duration};

    #[test]
    fn test_rug() {
        let p0: Time = Time::__from_hms_nanos_unchecked(12, 34, 56, 789_012_345);
        let p1: Duration = Duration::nanoseconds(1_234_567_890);

        crate::time::Time::adjusting_add(p0, p1);
    }
}#[cfg(test)]
mod tests_rug_456 {
    use super::*;
    use crate::{Time, ext::NumericalStdDuration};
    use std::time::Duration;

    #[test]
    fn test_rug() {
        let mut p0: Time = Time::__from_hms_nanos_unchecked(23, 59, 59, 999_999_997);
        let mut p1: Duration = Duration::new(5, 3);

        <Time>::adjusting_add_std(p0, p1);
    }
}#[cfg(test)]
mod tests_rug_457 {
    use super::*;
    use crate::Time;
    use std::time::Duration;

    #[test]
    fn test_rug() {
        let mut p0: Time = Time::__from_hms_nanos_unchecked(12, 30, 45, 678_901_234);
        let mut p1: Duration = Duration::new(5000, 123_456_789);

        p0.adjusting_sub_std(p1);
    }
}#[cfg(test)]
mod tests_rug_458 {
    use super::*;
    use crate::time::{Time, error::ComponentRange};

    #[test]
    fn test_replace_hour() {
        let t0: Time = Time::__from_hms_nanos_unchecked(1, 2, 3, 4_005_006);
        let h1: u8 = 7;

        assert_eq!(t0.replace_hour(h1), Ok(Time::__from_hms_nanos_unchecked(7, 2, 3, 4_005_006)));

        let h2: u8 = 24;
        assert!(t0.replace_hour(h2).is_err());
    }
}#[cfg(test)]
mod tests_rug_459 {
    use super::*;
    use crate::{Time, error::ComponentRange};

    #[test]
    fn test_replace_minute() {
        let p0: Time = Time::__from_hms_nanos_unchecked(1, 2, 3, 4_005_006);
        let p1: u8 = 7;

        assert_eq!(p0.replace_minute(p1), Ok(Time::__from_hms_nanos_unchecked(1, 7, 3, 4_005_006)));
    }

    #[test]
    fn test_replace_minute_invalid() {
        let p0: Time = Time::__from_hms_nanos_unchecked(1, 2, 3, 4_005_006);
        let p1: u8 = 60;

        assert!(p0.replace_minute(p1).is_err());
    }
}#[cfg(test)]
mod tests_rug_460 {
    use super::*;
    use crate::time::{Time, error::ComponentRange};

    #[test]
    fn test_replace_second() {
        let mut p0: Time = Time::from_hms(1, 2, 3).unwrap();
        let mut p1: u8 = 7;

        assert_eq!(
            p0.replace_second(p1),
            Ok(Time::from_hms(1, 2, 7).unwrap())
        );

        let invalid_p1: u8 = 60;
        assert!(p0.replace_second(invalid_p1).is_err());
    }
}#[cfg(test)]
mod tests_rug_467 {
    use super::*;
    use crate::{Time, ext::NumericalStdDuration};
    use std::ops::Sub;
    use std::time::Duration;

    #[test]
    fn test_rug() {
        let mut p0: Time = Time::__from_hms_nanos_unchecked(14, 0, 0, 0);
        let mut p1: Duration = 2.std_hours();

        p0.sub(p1);
    }

    #[test]
    fn test_wraparound() {
        let mut p0: Time = Time::__from_hms_nanos_unchecked(0, 0, 1, 0);
        let mut p1: Duration = 2.std_seconds();

        p0.sub(p1);
    }
}