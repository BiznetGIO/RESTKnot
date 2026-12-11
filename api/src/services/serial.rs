//! SOA serial handling, ported from v0.7. Serials are `YYYYMMDDnn`.

use time::{OffsetDateTime, UtcOffset, macros::format_description};

/// Knot allows `nn` up to 99, and an edit bumps it by 2.
const MAX_COUNTER: u32 = 97;

/// Today as `YYYYMMDD`, in the configured timezone.
pub fn today(offset: UtcOffset) -> String {
    let format = format_description!("[year][month][day]");
    OffsetDateTime::now_utc()
        .to_offset(offset)
        .format(&format)
        .unwrap_or_default()
}

/// The serial field of SOA RDATA.
pub fn of(soa_rdata: &str) -> &str {
    soa_rdata.split(' ').nth(2).unwrap_or_default()
}

/// Split `YYYYMMDDnn` into its date and counter. Malformed serials yield no date.
fn split(serial: &str) -> (&str, u32) {
    match serial.len().checked_sub(2).filter(|_| serial.is_ascii()) {
        Some(at) => (&serial[..at], serial[at..].parse().unwrap_or(0)),
        None => ("", 0),
    }
}

/// Whether the zone already changed too many times today.
pub fn is_exhausted(serial: &str, today: &str) -> bool {
    let (date, counter) = split(serial);
    date == today && counter > MAX_COUNTER
}

/// Bump the serial by `by`. A serial from an earlier day restarts from `01`.
pub fn increment(serial: &str, today: &str, by: u32) -> String {
    let (date, counter) = split(serial);
    let counter = if date == today { counter } else { 1 };
    format!("{today}{:02}", counter + by)
}

/// Replace the serial field of SOA RDATA.
pub fn replace(soa_rdata: &str, serial: &str) -> String {
    soa_rdata
        .split(' ')
        .enumerate()
        .map(|(i, field)| if i == 2 { serial } else { field })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    const SOA: &str = "ns1.example.id. hostmaster.example.id. 2026111805 3600 1800 604800 86400";

    #[test]
    fn of() {
        assert_eq!(super::of(SOA), "2026111805");
    }

    #[test]
    fn increment() {
        assert_eq!(super::increment("2026111805", "20261118", 1), "2026111806");
        assert_eq!(super::increment("2026111805", "20261118", 2), "2026111807");
        // Same as v0.7: a new day starts at 01, then adds the increment.
        assert_eq!(super::increment("2026111705", "20261118", 1), "2026111802");
        assert_eq!(super::increment("", "20261118", 1), "2026111802");
    }

    #[test]
    fn is_exhausted() {
        assert!(!super::is_exhausted("2026111897", "20261118"));
        assert!(super::is_exhausted("2026111898", "20261118"));
        assert!(!super::is_exhausted("2026111798", "20261118"));
    }

    #[test]
    fn replace() {
        assert_eq!(
            super::replace(SOA, "2026111806"),
            "ns1.example.id. hostmaster.example.id. 2026111806 3600 1800 604800 86400"
        );
    }
}
