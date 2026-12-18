use axum::{
    extract::{Path, State},
    http::{header, HeaderValue, Method},
    routing::get,
    Json, Router,
};
use chrono::{Datelike, Days, Utc};
use chrono_tz::Europe::Moscow;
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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AvailabilityResponse {
    meeting_type_id: String,
    timezone: &'static str,
    days: Vec<AvailabilityDay>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AvailabilityDay {
    date: String,
    available_times: Vec<String>,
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

async fn meeting_type_availability(
    State(meeting_types): State<MeetingTypes>,
    Path(meeting_type_id): Path<String>,
) -> Result<Json<AvailabilityResponse>, (axum::http::StatusCode, Json<ApiError>)> {
    let meeting_type = meeting_types
        .read()
        .expect("meeting types lock should not be poisoned")
        .iter()
        .find(|meeting_type| meeting_type.id == meeting_type_id)
        .cloned()
        .ok_or((
            axum::http::StatusCode::NOT_FOUND,
            Json(ApiError {
                message: "Meeting type not found.",
            }),
        ))?;

    let today = Utc::now().with_timezone(&Moscow).date_naive();
    let days = (1..=14)
        .map(|offset| {
            let date = today
                .checked_add_days(Days::new(offset))
                .expect("availability window dates should be valid");
            let available_times =
                if matches!(date.weekday(), chrono::Weekday::Sat | chrono::Weekday::Sun) {
                    Vec::new()
                } else {
                    (9 * 60..18 * 60)
                        .step_by(30)
                        .filter(|start| *start + meeting_type.duration_minutes <= 18 * 60)
                        .map(|start| format!("{:02}:{:02}", start / 60, start % 60))
                        .collect()
                };

            AvailabilityDay {
                date: date.format("%Y-%m-%d").to_string(),
                available_times,
            }
        })
        .collect();

    Ok(Json(AvailabilityResponse {
        meeting_type_id,
        timezone: "Europe/Moscow",
        days,
    }))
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
        .route(
            "/api/meeting-types/{meeting_type_id}/availability",
            get(meeting_type_availability),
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
    use chrono::{Datelike, Days, NaiveDate, Utc};
    use chrono_tz::Europe::Moscow;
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

    #[tokio::test]
    async fn availability_for_an_unknown_meeting_type_returns_the_contract_error() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api/meeting-types/unknown/availability")
                    .body(Body::empty())
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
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
            serde_json::json!({ "message": "Meeting type not found." })
        );
    }

    async fn availability_for_duration(
        duration_minutes: u32,
    ) -> (StatusCode, serde_json::Value, String) {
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
                            "durationMinutes": duration_minutes
                        })
                        .to_string(),
                    ))
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");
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
        let meeting_type_id = meeting_type_id.to_owned();

        let response = router
            .oneshot(
                Request::builder()
                    .uri(format!("/api/meeting-types/{meeting_type_id}/availability"))
                    .body(Body::empty())
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");
        let status = response.status();
        let body = response
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        let payload = serde_json::from_slice(&body).expect("response should be valid JSON");

        (status, payload, meeting_type_id)
    }

    #[tokio::test]
    async fn availability_returns_the_next_14_moscow_dates_and_weekday_slots_on_the_half_hour() {
        let (status, availability, meeting_type_id) = availability_for_duration(30).await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(availability["timezone"], "Europe/Moscow");
        assert_eq!(availability["meetingTypeId"], meeting_type_id);
        let days = availability["days"]
            .as_array()
            .expect("availability should contain calendar dates");
        assert_eq!(days.len(), 14);

        let tomorrow = Utc::now()
            .with_timezone(&Moscow)
            .date_naive()
            .checked_add_days(Days::new(1))
            .expect("tomorrow should be a valid date");
        for (index, day) in days.iter().enumerate() {
            let expected_date = tomorrow
                .checked_add_days(Days::new(index as u64))
                .expect("window date should be valid");
            let actual_date = NaiveDate::parse_from_str(
                day["date"].as_str().expect("date should be a string"),
                "%Y-%m-%d",
            )
            .expect("date should use ISO format");
            assert_eq!(actual_date, expected_date);

            let slots = day["availableTimes"]
                .as_array()
                .expect("date should contain available times");
            if matches!(
                expected_date.weekday(),
                chrono::Weekday::Sat | chrono::Weekday::Sun
            ) {
                assert!(slots.is_empty(), "weekends must not have slots");
            } else {
                let expected_slots: Vec<_> = (0..18)
                    .flat_map(|hour| {
                        [0, 30]
                            .into_iter()
                            .map(move |minute| format!("{hour:02}:{minute:02}"))
                    })
                    .filter(|time| time.as_str() >= "09:00" && time.as_str() <= "17:30")
                    .collect();
                let actual_slots: Vec<_> = slots
                    .iter()
                    .map(|slot| {
                        slot.as_str()
                            .expect("slot should be a local time string")
                            .to_owned()
                    })
                    .collect();
                assert_eq!(actual_slots, expected_slots);
            }
        }
    }

    #[tokio::test]
    async fn availability_only_includes_slots_that_finish_by_1800() {
        let (status, availability, _) = availability_for_duration(45).await;

        assert_eq!(status, StatusCode::OK);
        for day in availability["days"]
            .as_array()
            .expect("availability should contain dates")
        {
            let slots = day["availableTimes"]
                .as_array()
                .expect("date should contain available times");
            if !slots.is_empty() {
                assert_eq!(slots.last().and_then(|slot| slot.as_str()), Some("17:00"));
                assert!(!slots.iter().any(|slot| slot == "17:30"));
            }
        }

        let (status, availability, _) = availability_for_duration(540).await;
        assert_eq!(status, StatusCode::OK);
        for day in availability["days"]
            .as_array()
            .expect("availability should contain dates")
        {
            let slots = day["availableTimes"]
                .as_array()
                .expect("date should contain available times");
            if !slots.is_empty() {
                assert_eq!(slots, &[serde_json::json!("09:00")]);
            }
        }

        let (status, availability, _) = availability_for_duration(541).await;
        assert_eq!(status, StatusCode::OK);
        assert!(availability["days"]
            .as_array()
            .expect("availability should contain dates")
            .iter()
            .all(|day| day["availableTimes"] == serde_json::json!([])));
    }
}
