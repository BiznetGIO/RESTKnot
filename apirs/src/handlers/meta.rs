use axum::Json;

use crate::{
    models::{meta::Version, response::Data},
    services::meta as service,
};

#[utoipa::path(
    get,
    path = "/meta/version",
    responses(
        (status = 200, description = "Build version", body = Data<Version>),
    ),
)]
pub async fn version() -> Result<Json<Data<Version>>, crate::Error> {
    let response = service::version().await?;
    Ok(Json(Data::new(response)))
}
