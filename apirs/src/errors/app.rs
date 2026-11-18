#[derive(Debug)]
pub enum Error {
    // TTL
    TtlNotFound(i64),
}

impl std::convert::From<Error> for crate::Error {
    fn from(err: Error) -> Self {
        match err {
            // TTL
            Error::TtlNotFound(id) => crate::Error::NotFound(format!("TTL `{id}` not found")),
        }
    }
}
