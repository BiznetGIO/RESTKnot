use crate::db::Db;
use crate::errors::app::Error::DuplicateEmail;
use crate::models::user as model;
use crate::repos::user as repo;
use validator::ValidateEmail;

pub async fn all(db: &Db) -> Result<Vec<model::User>, crate::Error> {
    let users = repo::all(db).await?;
    Ok(users)
}

pub async fn find(db: &Db, query: &model::UserQuery) -> Result<model::User, crate::Error> {
    match (&query.email, query.id) {
        (Some(email), _) => repo::by_email(db, email.trim()).await,
        (None, Some(id)) => repo::one(db, id).await,
        (None, None) => Err(crate::Error::InvalidArgument(
            "either `id` or `email` is required".into(),
        )),
    }
}

pub async fn create(db: &Db, input: &model::UserInput) -> Result<model::User, crate::Error> {
    let email = validate(input)?;
    ensure_unique(db, &email, None).await?;
    let user = repo::create(db, email).await?;
    Ok(user)
}

pub async fn update(
    db: &Db,
    id: i64,
    input: &model::UserInput,
) -> Result<model::User, crate::Error> {
    let email = validate(input)?;
    ensure_unique(db, &email, Some(id)).await?;
    let user = repo::update(db, id, email).await?;
    Ok(user)
}

pub async fn delete(db: &Db, id: i64) -> Result<(), crate::Error> {
    repo::delete(db, id).await?;
    Ok(())
}

/// Rejects an email already taken by another user.
async fn ensure_unique(db: &Db, email: &str, except_id: Option<i64>) -> Result<(), crate::Error> {
    match repo::find_by_email(db, email).await? {
        Some(user) if Some(user.id) != except_id => Err(DuplicateEmail(email.to_string()).into()),
        _ => Ok(()),
    }
}

fn validate(input: &model::UserInput) -> Result<String, crate::Error> {
    let email = input.email.trim();
    if !is_valid_email(email) {
        return Err(crate::Error::InvalidArgument(format!(
            "`email` is not a valid email address, got `{email}`"
        )));
    }
    Ok(email.to_string())
}

/// HTML5 email rule, via `validator`.
fn is_valid_email(email: &str) -> bool {
    email.validate_email()
}

#[cfg(test)]
mod tests {
    #[test]
    fn is_valid_email() {
        for ok in [
            "a@b.c",
            "first.last+tag@mail.example.co.id",
            "x_y-z@sub-domain.io",
            // Looser than v0.7: dotless domains, special-use domains, IP literals.
            "a@b",
            "a@localhost",
            "a@[127.0.0.1]",
        ] {
            assert!(super::is_valid_email(ok), "{ok}");
        }
        for bad in [
            "",
            "a",
            "a@",
            "@b.c",
            "a@.c",
            "a@b.",
            "a b@c.d",
            "a@b@c.d",
            "a@b_c.d",
            // Non-ASCII local part.
            "üser@exämple.com",
        ] {
            assert!(!super::is_valid_email(bad), "{bad}");
        }
    }
}
