use euler::{prep_output, printwriteln};

use std::io::Write;

const DAY_OF_WEEK_COUNT: i64 = 7;

#[derive(Clone, Copy, Debug, PartialEq)]
enum DayOfWeek {
    Sunday = 0,
    Monday = 1,
    Tuesday = 2,
    Wednesday = 3,
    Thursday = 4,
    Friday = 5,
    Saturday = 6,
}

impl DayOfWeek {
    fn days_until_sunday(&self) -> i64 {
        (DAY_OF_WEEK_COUNT - (*self as i64)) % DAY_OF_WEEK_COUNT
    }

    fn add_days(&self, days: i64) -> Self {
        (((*self as i64) + days) % DAY_OF_WEEK_COUNT).into()
    }
}

impl From<i64> for DayOfWeek {
    fn from(i: i64) -> Self {
        match i {
            0 => Self::Sunday,
            1 => Self::Monday,
            2 => Self::Tuesday,
            3 => Self::Wednesday,
            4 => Self::Thursday,
            5 => Self::Friday,
            6 => Self::Saturday,
            _ => panic!("invalid day of week: {i}"),
        }
    }
}

#[cfg(test)]
mod day_of_week_tests {
    use super::*;

    #[test]
    fn test_days_until_sunday() {
        assert_eq!(DayOfWeek::Sunday.days_until_sunday(), 0);
        assert_eq!(DayOfWeek::Monday.days_until_sunday(), 6);
        assert_eq!(DayOfWeek::Saturday.days_until_sunday(), 1);
    }

    #[test]
    fn test_add_days() {
        assert_eq!(DayOfWeek::Sunday.add_days(3), DayOfWeek::Wednesday);
        assert_eq!(DayOfWeek::Sunday.add_days(7), DayOfWeek::Sunday);
        assert_eq!(DayOfWeek::Tuesday.add_days(15), DayOfWeek::Wednesday);
    }

    #[test]
    fn test_from_i64() {
        assert_eq!(DayOfWeek::from(0), DayOfWeek::Sunday);
        assert_eq!(DayOfWeek::from(3), DayOfWeek::Wednesday);
        assert_eq!(DayOfWeek::from(5), DayOfWeek::Friday);
    }
}

const MONTH_COUNT: i64 = 12;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Month {
    January = 0,
    February = 1,
    March = 2,
    April = 3,
    May = 4,
    June = 5,
    July = 6,
    August = 7,
    September = 8,
    October = 9,
    November = 10,
    December = 11,
}

impl Month {
    fn total_days(&self, year: i64) -> i64 {
        match self {
            Self::January => 31,
            Self::February => {
                if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                    29
                } else {
                    28
                }
            }
            Self::March => 31,
            Self::April => 30,
            Self::May => 31,
            Self::June => 30,
            Self::July => 31,
            Self::August => 31,
            Self::September => 30,
            Self::October => 31,
            Self::November => 30,
            Self::December => 31,
        }
    }

    fn next(&self) -> Self {
        (((*self as i64) + 1) % MONTH_COUNT).into()
    }
}

impl From<i64> for Month {
    fn from(i: i64) -> Self {
        match i {
            0 => Self::January,
            1 => Self::February,
            2 => Self::March,
            3 => Self::April,
            4 => Self::May,
            5 => Self::June,
            6 => Self::July,
            7 => Self::August,
            8 => Self::September,
            9 => Self::October,
            10 => Self::November,
            11 => Self::December,
            _ => panic!("invalid day of week: {i}"),
        }
    }
}

#[cfg(test)]
mod month_tests {
    use super::*;

    #[test]
    fn test_total_days() {
        assert_eq!(Month::January.total_days(2021), 31);
        assert_eq!(Month::March.total_days(2021), 31);
        assert_eq!(Month::April.total_days(2021), 30);
        assert_eq!(Month::December.total_days(2021), 31);
        assert_eq!(Month::February.total_days(2021), 28);
        assert_eq!(Month::February.total_days(2020), 29);
        assert_eq!(Month::February.total_days(2000), 29);
        assert_eq!(Month::February.total_days(1000), 28);
    }

    #[test]
    fn test_next() {
        assert_eq!(Month::January.next(), Month::February);
        assert_eq!(Month::March.next(), Month::April);
        assert_eq!(Month::December.next(), Month::January);
    }

    #[test]
    fn test_from_i64() {
        assert_eq!(Month::from(0), Month::January);
        assert_eq!(Month::from(5), Month::June);
        assert_eq!(Month::from(11), Month::December);
    }
}

#[derive(Debug, PartialEq)]
struct Date {
    year: i64,
    month: Month,
    day: i64,
    day_of_week: DayOfWeek,
}

impl Date {
    fn add_days(&self, days: i64) -> Date {
        if days > DAY_OF_WEEK_COUNT {
            panic!("only supports up to {DAY_OF_WEEK_COUNT} days at a time")
        }

        let mut next = Date {
            year: self.year,
            month: self.month,
            day: self.day + days,
            day_of_week: self.day_of_week.add_days(days),
        };

        let total_days_this_month = self.month.total_days(self.year);
        if next.day > total_days_this_month {
            next.day -= total_days_this_month;
            next.month = next.month.next();
            if next.month == Month::January {
                next.year += 1;
            }
        }

        next
    }
}

#[cfg(test)]
mod date_tests {
    use super::*;

    #[test]
    fn test_add_days() {
        assert_eq!(
            Date {
                year: 1900,
                month: Month::January,
                day: 1,
                day_of_week: DayOfWeek::Monday,
            }
            .add_days(1),
            Date {
                year: 1900,
                month: Month::January,
                day: 2,
                day_of_week: DayOfWeek::Tuesday,
            }
        );
        assert_eq!(
            Date {
                year: 1900,
                month: Month::January,
                day: 1,
                day_of_week: DayOfWeek::Monday,
            }
            .add_days(6),
            Date {
                year: 1900,
                month: Month::January,
                day: 7,
                day_of_week: DayOfWeek::Sunday,
            }
        );
        assert_eq!(
            Date {
                year: 1900,
                month: Month::January,
                day: 1,
                day_of_week: DayOfWeek::Monday,
            }
            .add_days(6)
            .add_days(7)
            .add_days(7)
            .add_days(7)
            .add_days(7),
            Date {
                year: 1900,
                month: Month::February,
                day: 4,
                day_of_week: DayOfWeek::Sunday,
            }
        );
        assert_eq!(
            Date {
                year: 1900,
                month: Month::December,
                day: 29,
                day_of_week: DayOfWeek::Saturday,
            }
            .add_days(5),
            Date {
                year: 1901,
                month: Month::January,
                day: 3,
                day_of_week: DayOfWeek::Thursday,
            }
        );
        assert_eq!(
            Date {
                year: 1900,
                month: Month::February,
                day: 26,
                day_of_week: DayOfWeek::Monday,
            }
            .add_days(5),
            Date {
                year: 1900,
                month: Month::March,
                day: 3,
                day_of_week: DayOfWeek::Saturday,
            }
        );
    }
}

pub fn run() {
    let mut writer = prep_output(19).unwrap();

    let mut d = Date {
        year: 1900,
        month: Month::January,
        day: 1,
        day_of_week: DayOfWeek::Monday,
    };

    d = d.add_days(d.day_of_week.days_until_sunday());

    while d.year < 1901 {
        d = d.add_days(DAY_OF_WEEK_COUNT);
    }

    let mut count = 0;
    while d.year < 2001 {
        if d.day == 1 {
            count += 1;
        }
        d = d.add_days(DAY_OF_WEEK_COUNT);
    }

    printwriteln!(writer, "{}", count).unwrap();
}
