#[derive(Debug)]
pub enum Error {
    // TTL
    TtlNotFound(i64),
    // Type
    TypeNotFound(i64),
    // User
    UserNotFound(i64),
    UserEmailNotFound(String),
    DuplicateEmail(String),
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
        }
    }
}
