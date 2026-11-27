use axum::{
    body::Bytes,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use service_proto::v1::{
    ClampRequest, ClampResponse, SaturatingAddRequest, SaturatingAddResponse,
};
use tower_http::trace::TraceLayer;

const PROTOBUF_MIME: &str = "application/x-protobuf";

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

#[derive(Deserialize)]
struct ClampJsonRequest {
    value: u32,
    min: u32,
    max: u32,
}

#[derive(Serialize)]
struct ClampJsonResponse {
    result: u32,
}

#[derive(Deserialize)]
struct AddJsonRequest {
    a: u32,
    b: u32,
}

#[derive(Serialize)]
struct AddJsonResponse {
    result: u32,
}

fn is_protobuf(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.starts_with(PROTOBUF_MIME))
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn clamp(headers: HeaderMap, body: Bytes) -> Response {
    let use_proto = is_protobuf(&headers);

    let (value, min, max) = if use_proto {
        match ClampRequest::decode(body) {
            Ok(req) => (req.value, req.min, req.max),
            Err(err) => return (StatusCode::BAD_REQUEST, err.to_string()).into_response(),
        }
    } else {
        match serde_json::from_slice::<ClampJsonRequest>(&body) {
            Ok(req) => (req.value, req.min, req.max),
            Err(err) => return (StatusCode::BAD_REQUEST, err.to_string()).into_response(),
        }
    };

    // Enforce the verified core's precondition (`min <= max`) at the I/O boundary.
    if min > max {
        return (
            StatusCode::BAD_REQUEST,
            "invalid range: min must be <= max",
        )
            .into_response();
    }

    let result = service_core::clamp_value(value, min, max);

    if use_proto {
        let payload = ClampResponse { result }.encode_to_vec();
        ([(header::CONTENT_TYPE, PROTOBUF_MIME)], payload).into_response()
    } else {
        Json(ClampJsonResponse { result }).into_response()
    }
}

async fn saturating_add(headers: HeaderMap, body: Bytes) -> Response {
    let use_proto = is_protobuf(&headers);

    let (a, b) = if use_proto {
        match SaturatingAddRequest::decode(body) {
            Ok(req) => (req.a, req.b),
            Err(err) => return (StatusCode::BAD_REQUEST, err.to_string()).into_response(),
        }
    } else {
        match serde_json::from_slice::<AddJsonRequest>(&body) {
            Ok(req) => (req.a, req.b),
            Err(err) => return (StatusCode::BAD_REQUEST, err.to_string()).into_response(),
        }
    };

    let result = service_core::add_saturating(a, b);

    if use_proto {
        let payload = SaturatingAddResponse { result }.encode_to_vec();
        ([(header::CONTENT_TYPE, PROTOBUF_MIME)], payload).into_response()
    } else {
        Json(AddJsonResponse { result }).into_response()
    }
}

pub fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/clamp", post(clamp))
        .route("/v1/saturating-add", post(saturating_add))
        .layer(TraceLayer::new_for_http())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "http_service=info,tower_http=info".into()),
        )
        .init();

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("0.0.0.0:{port}");
    tracing::info!("http-service listening on {addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
            tracing::info!("http-service shutting down");
        })
        .await
        .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_returns_ok() {
        let res = app()
            .oneshot(Request::get("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn clamp_json_works() {
        let res = app()
            .oneshot(
                Request::post("/v1/clamp")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"value":42,"min":1,"max":10}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["result"], 10);
    }

    #[tokio::test]
    async fn clamp_protobuf_works() {
        let payload = ClampRequest {
            value: 0,
            min: 5,
            max: 20,
        }
        .encode_to_vec();

        let res = app()
            .oneshot(
                Request::post("/v1/clamp")
                    .header(header::CONTENT_TYPE, PROTOBUF_MIME)
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let decoded = ClampResponse::decode(bytes).unwrap();
        assert_eq!(decoded.result, 5);
    }

    #[tokio::test]
    async fn clamp_rejects_invalid_range() {
        let res = app()
            .oneshot(
                Request::post("/v1/clamp")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"value":5,"min":20,"max":10}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn saturating_add_protobuf_works() {
        let payload = SaturatingAddRequest {
            a: u32::MAX,
            b: 42,
        }
        .encode_to_vec();

        let res = app()
            .oneshot(
                Request::post("/v1/saturating-add")
                    .header(header::CONTENT_TYPE, PROTOBUF_MIME)
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let decoded = SaturatingAddResponse::decode(bytes).unwrap();
        assert_eq!(decoded.result, u32::MAX);
    }
}
