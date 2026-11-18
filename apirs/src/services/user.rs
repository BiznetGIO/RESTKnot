use crate::db::Db;
use crate::errors::app::Error::DuplicateEmail;
use crate::models::user as model;
use crate::repos::user as repo;

/// Same rule as v0.7: `local@label.rest`.
fn is_valid_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    let Some((label, rest)) = domain.split_once('.') else {
        return false;
    };
    let is_local = |c: char| c.is_ascii_alphanumeric() || "_.+-".contains(c);
    let is_label = |c: char| c.is_ascii_alphanumeric() || c == '-';
    let is_rest = |c: char| is_label(c) || c == '.';

    !local.is_empty()
        && !label.is_empty()
        && !rest.is_empty()
        && local.chars().all(is_local)
        && label.chars().all(is_label)
        && rest.chars().all(is_rest)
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

/// Rejects an email already taken by another user.
async fn ensure_unique(db: &Db, email: &str, except_id: Option<i64>) -> Result<(), crate::Error> {
    match repo::find_by_email(db, email).await? {
        Some(user) if Some(user.id) != except_id => Err(DuplicateEmail(email.to_string()).into()),
        _ => Ok(()),
    }
}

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

#[cfg(test)]
mod tests {
    use super::is_valid_email;

    #[test]
    fn email() {
        for ok in [
            "a@b.c",
            "first.last+tag@mail.example.co.id",
            "x_y-z@sub-domain.io",
        ] {
            assert!(is_valid_email(ok), "{ok}");
        }
        for bad in [
            "", "a", "a@", "@b.c", "a@b", "a@.c", "a@b.", "a b@c.d", "a@b@c.d", "a@b_c.d",
        ] {
            assert!(!is_valid_email(bad), "{bad}");
        }
    }
}
