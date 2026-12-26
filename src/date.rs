use std::fmt;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS_PER_ERA: i64 = 146_097;
const EPOCH: i64 = 719_468;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Date {
    pub year: i64,
    pub month: u32,
    pub day: u32,
}

impl Date {
    pub fn of(days: u32) -> Date {
        let days = i64::from(days) + EPOCH;
        let (era, day) = (days / DAYS_PER_ERA, days % DAYS_PER_ERA);
        let year = (day - day / 1_460 + day / 36_524 - day / 146_096) / 365;
        let day = day - (365 * year + year / 4 - year / 100);
        let month = (5 * day + 2) / 153;
        let from_january = if month < 10 { month + 3 } else { month - 9 };
        let is_next_year = i64::from(from_january <= 2);
        Date {
            year: year + era * 400 + is_next_year,
            month: from_january as u32,
            day: (day - (153 * month + 2) / 5 + 1) as u32,
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {} {}", self.day, MONTHS[self.month as usize - 1], self.year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_become_dates() {
        let texts = [0, 59, 11_016, 19_782, 20_813].map(|days| Date::of(days).to_string());
        assert_eq!(
            texts,
            ["1 January 1970", "1 March 1970", "29 February 2000", "29 February 2024", "26 December 2026"]
        );
    }
}
