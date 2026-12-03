//! RDATA and owner validation, using hickory's zone-file parser so the rules
//! match what Knot accepts.

use std::str::FromStr;

use hickory_proto::rr::{Name, RData, RecordType};

use crate::errors::app::Error::{InvalidOwner, InvalidRdata, UnsupportedType};

/// Record types RESTKnot manages.
const SUPPORTED: [RecordType; 8] = [
    RecordType::A,
    RecordType::AAAA,
    RecordType::CNAME,
    RecordType::MX,
    RecordType::NS,
    RecordType::SOA,
    RecordType::SRV,
    RecordType::TXT,
];

/// Validate `rdata` for an (uppercased) record type, in zone-file syntax.
pub fn validate(rtype: &str, rdata: &str) -> Result<(), crate::Error> {
    let record_type = RecordType::from_str(rtype)
        .ok()
        .filter(|t| SUPPORTED.contains(t))
        .ok_or_else(|| UnsupportedType(rtype.to_string()))?;
    let bad = |reason: String| InvalidRdata(rtype.to_string(), reason);

    let parsed = RData::try_from_str(record_type, rdata).map_err(|e| bad(e.to_string()))?;

    // hickory stops once it has every field, so `1.2.3.4 junk` parses as
    // `1.2.3.4`. We store and send the raw input, so reject leftovers. TXT is
    // exempt: any number of strings is valid, and its `Display` drops spaces.
    let fields = |s: &str| s.split_whitespace().count();
    if record_type != RecordType::TXT && fields(rdata) != fields(&parsed.to_string()) {
        return Err(bad(format!("unexpected extra fields, expected `{parsed}`")).into());
    }
    Ok(())
}

/// Owner is `@` (the zone apex) or a name relative to the zone.
pub fn validate_owner(owner: &str) -> Result<(), crate::Error> {
    let bad = |reason: &str| InvalidOwner(owner.to_string(), reason.to_string());
    if owner == "@" {
        return Ok(());
    }
    if owner.is_empty() {
        return Err(bad("can't be empty").into());
    }
    if owner.ends_with('.') {
        return Err(bad("must be relative to the zone, without a trailing `.`").into());
    }
    Name::from_ascii(owner).map_err(|e| bad(&e.to_string()))?;
    Ok(())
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
            ("CNAME", "example-one.com"),
            ("NS", "ns1.example.com."),
            ("MX", "10 mail.example.com."),
            (
                "SOA",
                "ns1.example.id. hostmaster.example.id. 2026111801 3600 1800 604800 86400",
            ),
            ("SRV", "0 5 5060 sip.example.com."),
            ("TXT", "v=spf1 include:_spf.example.com ~all"),
            ("TXT", r#""say \"hi\"""#),
            // Looser than v0.7: Knot accepts UTF-8 TXT, and DNS allows
            // trailing hyphens and wildcard labels in names.
            ("TXT", "caf\u{e9}"),
            ("CNAME", "example-"),
            ("CNAME", "*.abc"),
        ];
        for (rtype, rdata) in ok {
            assert!(super::validate(rtype, rdata).is_ok(), "{rtype} {rdata}");
        }
        let bad = [
            ("A", ""),
            ("A", "192.0.2"),
            ("A", "2001:db8::1"),
            ("A", "192.0.2.1 junk"),
            ("AAAA", "2001:db8:10::2::"),
            ("CNAME", "@"),
            ("CNAME", "-example"),
            ("CNAME", "www..example.com"),
            ("CNAME", "www example.com"),
            ("MX", "mail.example.com."),
            ("MX", "70000 mail.example.com."),
            ("SOA", "ns1.example.id. hostmaster.example.id. 2026111801"),
            (
                "SOA",
                "ns.example.co hostmaster.example.com. 2018070410 imnotint 3600 3600 3600",
            ),
            ("SRV", "0 5 sip.example.com."),
            ("SRV", "0 5 notanumber sip.example.com."),
            ("TXT", ""),
            ("PTR", "host.example.com."),
            ("BOGUS", "x"),
        ];
        for (rtype, rdata) in bad {
            assert!(super::validate(rtype, rdata).is_err(), "{rtype} {rdata}");
        }
    }

    #[test]
    fn is_valid_owner() {
        let max_label = format!("ns.{}", "a".repeat(63));
        for ok in [
            "@",
            "*",
            "ns",
            "a.b.c",
            "ns-ns-1",
            "_sip._tcp",
            max_label.as_str(),
            // Looser than v0.7: DNS allows trailing hyphens.
            "ns-",
        ] {
            assert!(super::validate_owner(ok).is_ok(), "{ok}");
        }
        let long_label = format!("ns.{}", "a".repeat(64));
        // Four 63-byte labels: each fits, but the name exceeds 255 bytes.
        let long_owner = vec!["a".repeat(63); 4].join(".");
        for bad in [
            "",
            "ns.",
            "-ns",
            "ns()ns",
            "a..b",
            long_label.as_str(),
            long_owner.as_str(),
        ] {
            assert!(super::validate_owner(bad).is_err(), "{bad}");
        }
    }
}
