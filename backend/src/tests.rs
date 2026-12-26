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

#[tokio::test]
async fn check_media_type_before_reading_the_body() {
    for value in [None, Some("text/plain"), Some("application/jsonp")] {
        let mut request = post_cv("");
        request.headers_mut().remove(header::CONTENT_TYPE);
        if let Some(value) = value {
            request
                .headers_mut()
                .insert(header::CONTENT_TYPE, value.parse().unwrap());
        }
        assert_error(pdf(request).await, 415, "unsupported_media_type").await;
    }
    let mut compressed = post_cv("");
    compressed
        .headers_mut()
        .insert(header::CONTENT_ENCODING, "gzip".parse().unwrap());
    assert_error(pdf(compressed).await, 415, "unsupported_media_type").await;
}

#[tokio::test]
async fn count_streamed_bytes_without_content_length() {
    for size in [2 * 1024 * 1024, 2 * 1024 * 1024 + 1] {
        let stream = Body::from(vec![b' '; size]).into_data_stream();
        let mut request = post_cv(Body::from_stream(stream));
        request
            .headers_mut()
            .insert(header::CONTENT_ENCODING, "identity".parse().unwrap());
        let response = pdf(request).await;
        if size == 2 * 1024 * 1024 {
            assert_error(response, 400, "invalid_json").await;
        } else {
            assert_error(response, 413, "payload_too_large").await;
        }
    }
}
