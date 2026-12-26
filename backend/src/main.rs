use axum::Router;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new();
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("Listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, header};
    use axum::response::Response;

    fn post_cv(body: impl Into<Body>) -> Request<Body> {
        Request::post("/cv/pdf")
            .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
            .body(body.into())
            .unwrap()
    }

    async fn assert_error(response: Response, status: u16, code: &str) {
        assert_eq!(response.status(), status);
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
        let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(value["error"], code);
        assert!(!value["message"].as_str().unwrap().is_empty());
        assert!(!value.to_string().contains("private"));
    }

    #[tokio::test]
    async fn download_full_or_header_only_cv() {
        for input in [
            include_str!("../../cv.json"),
            r#"{"header":{"name":"Zoë"},"sections":[]}"#,
        ] {
            let response = pdf(post_cv(input)).await;
            assert_eq!(response.status(), 200);
            assert_eq!(response.headers()[header::CONTENT_TYPE], "application/pdf");
            assert_eq!(
                response.headers()[header::CONTENT_DISPOSITION],
                r#"attachment; filename="cv.pdf""#
            );
            assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
            let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            assert!(bytes.starts_with(b"%PDF-"));
        }
    }

    #[tokio::test]
    async fn distinguish_json_and_cv_errors() {
        for input in [
            "",
            "   ",
            "{",
            r#"{"header":{"name":"private"},"sections":[]} []"#,
        ] {
            assert_error(pdf(post_cv(input)).await, 400, "invalid_json").await;
        }
        assert_error(pdf(post_cv(vec![0xff])).await, 400, "invalid_json").await;
        for input in [
            "null",
            "[]",
            "{}",
            r#"{"header":{"name":" "},"sections":[]}"#,
            r#"{"header":{"name":"private"},"sections":[{"type":"other","entries":[]}]}"#,
        ] {
            assert_error(pdf(post_cv(input)).await, 422, "invalid_cv").await;
        }
    }

    #[tokio::test]
    async fn renderer_errors_are_private() {
        assert_error(
            render_error(backend::CvError::Compilation("private diagnostic".into())),
            500,
            "render_failed",
        )
        .await;
    }
}
