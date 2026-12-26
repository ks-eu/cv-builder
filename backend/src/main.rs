use axum::{
    Json, Router,
    body::Bytes,
    extract::{FromRequest, Request},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use backend::{CvError, generate_pdf};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/cv/pdf", post(pdf));
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("Listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app).await
}

fn error(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(serde_json::json!({"error":code,"message":message})),
    )
        .into_response()
}

fn invalid_json() -> Response {
    error(
        StatusCode::BAD_REQUEST,
        "invalid_json",
        "Expected a UTF-8 JSON document.",
    )
}

fn render_failed() -> Response {
    error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "render_failed",
        "Could not generate the PDF.",
    )
}

fn render_error(err: CvError) -> Response {
    match err {
        CvError::Json(err) if err.is_syntax() || err.is_eof() => invalid_json(),
        CvError::Json(_) => error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_cv",
            "Check the CV fields and their types.",
        ),
        CvError::Invalid(message) => error(StatusCode::UNPROCESSABLE_ENTITY, "invalid_cv", message),
        CvError::Compilation(_) => render_failed(),
    }
}

async fn pdf(request: Request) -> Response {
    let Ok(bytes) = Bytes::from_request(request, &()).await else {
        return error(
            StatusCode::BAD_REQUEST,
            "invalid_body",
            "Could not read the request body.",
        );
    };
    if std::str::from_utf8(&bytes).is_err() {
        return invalid_json();
    }
    match tokio::task::spawn_blocking(move || generate_pdf(&bytes)).await {
        Ok(Ok(pdf)) => (
            [
                (header::CONTENT_TYPE, "application/pdf"),
                (
                    header::CONTENT_DISPOSITION,
                    r#"attachment; filename="cv.pdf""#,
                ),
                (header::CACHE_CONTROL, "no-store"),
            ],
            pdf,
        )
            .into_response(),
        Ok(Err(err)) => render_error(err),
        Err(_) => render_failed(),
    }
}

#[cfg(test)]
mod tests;
