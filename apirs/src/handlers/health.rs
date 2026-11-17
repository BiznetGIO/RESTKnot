#[utoipa::path(
    get,
    path = "/ping",
    responses(
        (status = 200, description = "Service is up."),
    ),
)]
pub async fn ping() -> Result<(), crate::Error> {
    Ok(())
}
