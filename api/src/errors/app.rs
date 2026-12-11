#[derive(Debug, Clone)]
pub enum Error {
    // TTL
    TtlNotFound(i64),
    // Type
    TypeNotFound(i64),
    // User
    UserNotFound(i64),
    UserEmailNotFound(String),
    DuplicateEmail(String),
    // Record
    RecordNotFound(i64),
    ZoneNotFound(String),
    TtlValueNotFound(String),
    TypeNameNotFound(String),
    UnsupportedType(String),
    /// Record type, reason.
    InvalidRdata(String, String),
    /// Owner, reason.
    InvalidOwner(String, String),
    RecordExists,
    CnameOwnerExists,
    AOwnerExists,
    CnameAtRoot,
    NoSoaRecord(String),
    SerialLimitReached(String),
    SoaUndeletable,
    // Domain
    ZoneIdNotFound(i64),
    DuplicateZone(String),
    /// Zone, reason.
    InvalidZone(String, String),
}

impl std::convert::From<Error> for crate::Error {
    fn from(err: Error) -> Self {
        match err {
            // TTL
            Error::TtlNotFound(id) => crate::Error::NotFound(format!("TTL `{id}` not found")),
            // Type
            Error::TypeNotFound(id) => {
                crate::Error::NotFound(format!("Record type `{id}` not found"))
            }
            // User
            Error::UserNotFound(id) => crate::Error::NotFound(format!("User `{id}` not found")),
            Error::UserEmailNotFound(email) => {
                crate::Error::NotFound(format!("User `{email}` not found"))
            }
            Error::DuplicateEmail(email) => {
                crate::Error::Conflict(format!("Email `{email}` is already taken"))
            }
            // Record
            Error::RecordNotFound(id) => crate::Error::NotFound(format!("Record `{id}` not found")),
            Error::ZoneNotFound(zone) => crate::Error::NotFound(format!("Zone `{zone}` not found")),
            Error::TtlValueNotFound(ttl) => {
                crate::Error::NotFound(format!("TTL `{ttl}` not found"))
            }
            Error::TypeNameNotFound(rtype) => {
                crate::Error::NotFound(format!("Record type `{rtype}` not found"))
            }
            Error::UnsupportedType(rtype) => {
                crate::Error::InvalidArgument(format!("Record type `{rtype}` is not supported"))
            }
            Error::InvalidRdata(rtype, reason) => {
                crate::Error::InvalidArgument(format!("Bad {rtype} RDATA: {reason}"))
            }
            Error::InvalidOwner(owner, reason) => {
                crate::Error::InvalidArgument(format!("Bad owner `{owner}`: {reason}"))
            }
            Error::RecordExists => crate::Error::Conflict("The record already exists".into()),
            Error::CnameOwnerExists => {
                crate::Error::Conflict("A CNAME record already exists with that owner".into())
            }
            Error::AOwnerExists => {
                crate::Error::Conflict("An A record already exists with that owner".into())
            }
            Error::CnameAtRoot => crate::Error::Conflict("A CNAME owner can't be root".into()),
            Error::NoSoaRecord(zone) => crate::Error::Conflict(format!(
                "Zone `{zone}` has no SOA record. Any change to the zone is not doable"
            )),
            Error::SerialLimitReached(zone) => crate::Error::TooManyRequests(format!(
                "Zone `{zone}` reached its change limit for today"
            )),
            Error::SoaUndeletable => crate::Error::Forbidden("Can't delete SOA record".into()),
            // Domain
            Error::ZoneIdNotFound(id) => crate::Error::NotFound(format!("Zone `{id}` not found")),
            Error::DuplicateZone(zone) => {
                crate::Error::Conflict(format!("Zone `{zone}` already exists"))
            }
            Error::InvalidZone(zone, reason) => {
                crate::Error::InvalidArgument(format!("Bad zone name `{zone}`: {reason}"))
            }
        }
    }
}
