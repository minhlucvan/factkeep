use axum::response::IntoResponse;
pub(crate) async fn handle() -> impl IntoResponse {
    crate::refused::Refused::new(axum::http::StatusCode::NOT_IMPLEMENTED, "not_built", "not built yet")
}
