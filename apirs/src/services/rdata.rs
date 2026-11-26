//! RDATA and owner validation, ported from v0.7 `validator.py`.

use std::net::{Ipv4Addr, Ipv6Addr};

use crate::errors::app::Error::{InvalidOwner, InvalidRdata, UnsupportedType};

/// Validate `rdata` for an (uppercased) record type.
pub fn validate(rtype: &str, rdata: &str) -> Result<(), crate::Error> {
    let is_valid = match rtype {
        "A" => rdata.parse::<Ipv4Addr>().is_ok(),
        "AAAA" => rdata.parse::<Ipv6Addr>().is_ok(),
        "CNAME" | "NS" => is_hostname(rdata),
        "MX" => is_mx(rdata),
        "SOA" => is_soa(rdata),
        "SRV" => is_srv(rdata),
        "TXT" => is_txt(rdata),
        _ => return Err(UnsupportedType(rtype.to_string()).into()),
    };
    if rdata.is_empty() || !is_valid {
        return Err(InvalidRdata(rtype.to_string()).into());
    }
    Ok(())
}

/// Owner rules:
/// - it and its labels can't end with `.` or start/end with `-`
/// - at most 255 characters, 63 per label
/// - no parentheses
pub fn validate_owner(owner: &str) -> Result<(), crate::Error> {
    let bad_edges = |s: &str| s.ends_with('.') || s.ends_with('-') || s.starts_with('-');
    let is_valid = !owner.is_empty()
        && owner.len() <= 255
        && !bad_edges(owner)
        && owner
            .split('.')
            .all(|label| !bad_edges(label) && label.len() <= 63)
        && !owner.contains(['(', ')']);
    if !is_valid {
        return Err(InvalidOwner(owner.to_string()).into());
    }
    Ok(())
}

/// A domain name such as `mail.example.com` or `mail.example.com.`.
/// Labels are letters, digits, `_`, and `-`, and can't start or end with `-`.
fn is_hostname(name: &str) -> bool {
    let name = name.strip_suffix('.').unwrap_or(name);
    !name.is_empty()
        && name.split('.').all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
}

/// `<preference> <exchange>`, e.g. `10 mail.example.com.`.
fn is_mx(rdata: &str) -> bool {
    matches!(
        rdata.split(' ').collect::<Vec<_>>()[..],
        [preference, exchange] if preference.parse::<u16>().is_ok() && is_hostname(exchange)
    )
}

/// `<mname> <rname> <serial> <refresh> <retry> <expire> <minimum>`.
fn is_soa(rdata: &str) -> bool {
    match rdata.split(' ').collect::<Vec<_>>()[..] {
        [mname, rname, ref numbers @ ..] if numbers.len() == 5 => {
            is_hostname(mname)
                && is_hostname(rname)
                && numbers.iter().all(|n| n.parse::<u32>().is_ok())
        }
        _ => false,
    }
}

/// `<priority> <weight> <port> <target>`.
fn is_srv(rdata: &str) -> bool {
    match rdata.split(' ').collect::<Vec<_>>()[..] {
        [priority, weight, port, target] => {
            [priority, weight, port]
                .iter()
                .all(|n| n.parse::<u16>().is_ok())
                && is_hostname(target)
        }
        _ => false,
    }
}

/// Printable ASCII, same as Python's `string.printable`.
fn is_txt(rdata: &str) -> bool {
    rdata
        .chars()
        .all(|c| c.is_ascii_graphic() || matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c'))
}

#[cfg(test)]
mod tests {
    #[test]
    fn is_valid_rdata() {
        let ok = [
            ("A", "192.0.2.1"),
            ("AAAA", "2001:db8::1"),
            ("CNAME", "www.example.com."),
            ("CNAME", "example"),
            ("NS", "ns1.example.com."),
            ("MX", "10 mail.example.com."),
            (
                "SOA",
                "ns1.example.id. hostmaster.example.id. 2026111801 3600 1800 604800 86400",
            ),
            ("SRV", "0 5 5060 sip.example.com."),
            ("TXT", "v=spf1 include:_spf.example.com ~all"),
        ];
        for (rtype, rdata) in ok {
            assert!(super::validate(rtype, rdata).is_ok(), "{rtype} {rdata}");
        }
        let bad = [
            ("A", ""),
            ("A", "2001:db8::1"),
            ("AAAA", "192.0.2.1"),
            ("CNAME", "@"),
            ("CNAME", "-www.example.com"),
            ("CNAME", "www..example.com"),
            ("MX", "mail.example.com."),
            ("MX", "70000 mail.example.com."),
            ("SOA", "ns1.example.id. hostmaster.example.id. 2026111801"),
            ("SRV", "0 5 sip.example.com."),
            ("TXT", "caf\u{e9}"),
            ("PTR", "host.example.com."),
        ];
        for (rtype, rdata) in bad {
            assert!(super::validate(rtype, rdata).is_err(), "{rtype} {rdata}");
        }
    }

    #[test]
    fn is_valid_owner() {
        for ok in ["@", "www", "_sip._tcp", "a-b.c"] {
            assert!(super::validate_owner(ok).is_ok(), "{ok}");
        }
        let long_label = "a".repeat(64);
        for bad in [
            "",
            "www.",
            "-www",
            "www-",
            "a.-b",
            "a(b)",
            long_label.as_str(),
        ] {
            assert!(super::validate_owner(bad).is_err(), "{bad}");
        }
    }
}
