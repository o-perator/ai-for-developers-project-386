use axum::{
    extract::State,
    http::{header, HeaderValue, Method},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, RwLock,
};
use tower_http::cors::CorsLayer;

static NEXT_MEETING_TYPE_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct MeetingType {
    id: String,
    name: String,
    description: String,
    duration_minutes: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateMeetingType {
    name: String,
    description: String,
    duration_minutes: u32,
}

#[derive(Serialize)]
struct ApiError {
    message: &'static str,
}

type MeetingTypes = Arc<RwLock<Vec<MeetingType>>>;

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn list_meeting_types(State(meeting_types): State<MeetingTypes>) -> Json<Vec<MeetingType>> {
    Json(
        meeting_types
            .read()
            .expect("meeting types lock should not be poisoned")
            .clone(),
    )
}

async fn create_meeting_type(
    State(meeting_types): State<MeetingTypes>,
    Json(request): Json<CreateMeetingType>,
) -> Result<(axum::http::StatusCode, Json<MeetingType>), (axum::http::StatusCode, Json<ApiError>)> {
    if request.name.trim().is_empty()
        || request.description.trim().is_empty()
        || request.duration_minutes == 0
    {
        return Err((
            axum::http::StatusCode::BAD_REQUEST,
            Json(ApiError {
                message: "Name, description, and a positive duration are required.",
            }),
        ));
    }

    let meeting_type = MeetingType {
        id: format!(
            "meeting-type-{}",
            NEXT_MEETING_TYPE_ID.fetch_add(1, Ordering::Relaxed)
        ),
        name: request.name,
        description: request.description,
        duration_minutes: request.duration_minutes,
    };
    meeting_types
        .write()
        .expect("meeting types lock should not be poisoned")
        .push(meeting_type.clone());

    Ok((axum::http::StatusCode::CREATED, Json(meeting_type)))
}

fn app() -> Router {
    let frontend_origin =
        std::env::var("FRONTEND_ORIGIN").unwrap_or_else(|_| "http://localhost:5173".to_owned());
    let allowed_origin = frontend_origin
        .parse::<HeaderValue>()
        .expect("FRONTEND_ORIGIN must be a valid HTTP origin");

    let cors = CorsLayer::new()
        .allow_origin(allowed_origin)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE]);

    Router::new()
        .route("/api/health", get(health))
        .route(
            "/api/meeting-types",
            get(list_meeting_types).post(create_meeting_type),
        )
        .with_state(Arc::new(RwLock::new(Vec::new())))
        .layer(cors)
}

#[tokio::main]
async fn main() {
    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_owned());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_owned());
    let address = format!("{host}:{port}");
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("failed to bind API address");

    println!("Calendar API listening on {address}");
    axum::serve(listener, app())
        .await
        .expect("API server failed");
}

#[cfg(test)]
mod tests {
    use super::app;
    use axum::{
        body::Body,
        http::{header, Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_endpoint_matches_openapi_contract() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .body(Body::empty())
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");

        assert_eq!(response.status(), StatusCode::OK);

        let body = response
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        let payload: serde_json::Value =
            serde_json::from_slice(&body).expect("response should be valid JSON");

        assert_eq!(payload, serde_json::json!({ "status": "ok" }));
    }

    #[tokio::test]
    async fn owner_can_create_a_meeting_type_that_appears_in_the_guest_catalog() {
        let router = app();
        let created = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/meeting-types")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "name": "Планирование",
                            "description": "Обсудить следующие шаги",
                            "durationMinutes": 45
                        })
                        .to_string(),
                    ))
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");

        assert_eq!(created.status(), StatusCode::CREATED);
        let created_body = created
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        let created_type: serde_json::Value =
            serde_json::from_slice(&created_body).expect("response should be valid JSON");
        let meeting_type_id = created_type["id"]
            .as_str()
            .expect("the server should generate a meeting type ID");
        assert!(!meeting_type_id.is_empty());
        assert_eq!(
            created_type,
            serde_json::json!({
                "id": meeting_type_id,
                "name": "Планирование",
                "description": "Обсудить следующие шаги",
                "durationMinutes": 45
            })
        );

        let catalog = router
            .oneshot(
                Request::builder()
                    .uri("/api/meeting-types")
                    .body(Body::empty())
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");

        assert_eq!(catalog.status(), StatusCode::OK);
        let catalog_body = catalog
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        let catalog_types: serde_json::Value =
            serde_json::from_slice(&catalog_body).expect("response should be valid JSON");
        assert_eq!(catalog_types, serde_json::json!([created_type]));
    }

    #[tokio::test]
    async fn guest_catalog_is_empty_before_any_meeting_types_are_created() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api/meeting-types")
                    .body(Body::empty())
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");

        assert_eq!(response.status(), StatusCode::OK);
        let body = response
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        let catalog: serde_json::Value =
            serde_json::from_slice(&body).expect("response should be valid JSON");
        assert_eq!(catalog, serde_json::json!([]));
    }

    #[tokio::test]
    async fn creating_a_meeting_type_requires_a_positive_duration() {
        let response = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/meeting-types")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "name": "Планирование",
                            "description": "Обсудить следующие шаги",
                            "durationMinutes": 0
                        })
                        .to_string(),
                    ))
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = response
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        let error: serde_json::Value =
            serde_json::from_slice(&body).expect("response should be valid JSON");
        assert_eq!(
            error,
            serde_json::json!({
                "message": "Name, description, and a positive duration are required."
            })
        );
    }
}
