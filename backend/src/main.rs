use axum::{
    extract::{Path, State},
    http::{header, HeaderValue, Method, StatusCode, Uri},
    response::{Html, IntoResponse},
    routing::{delete, get},
    Json, Router,
};
use chrono::{Datelike, Days, NaiveDate, Timelike, Utc};
use chrono_tz::Europe::Moscow;
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, RwLock,
};
use tower_http::{cors::CorsLayer, services::ServeDir};

static NEXT_MEETING_TYPE_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_BOOKING_ID: AtomicU64 = AtomicU64::new(1);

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

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateBooking {
    meeting_type_id: String,
    date: String,
    start_time: String,
    guest_name: String,
    guest_email: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Booking {
    id: String,
    meeting_type_id: String,
    meeting_type_name: String,
    date: String,
    start_time: String,
    end_time: String,
    guest_name: String,
    guest_email: String,
    #[serde(skip)]
    start_minutes: u32,
    #[serde(skip)]
    end_minutes: u32,
}

#[derive(Default)]
struct CalendarData {
    meeting_types: Vec<MeetingType>,
    bookings: Vec<Booking>,
}

type Calendar = Arc<RwLock<CalendarData>>;

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn spa_fallback(uri: Uri) -> impl IntoResponse {
    if uri.path().starts_with("/api/") {
        return (StatusCode::NOT_FOUND, "Not Found").into_response();
    }

    let frontend_dir = std::env::var("FRONTEND_DIR").unwrap_or_else(|_| "frontend/dist".to_owned());
    match tokio::fs::read_to_string(format!("{frontend_dir}/index.html")).await {
        Ok(index) => Html(index).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn list_meeting_types(State(calendar): State<Calendar>) -> Json<Vec<MeetingType>> {
    Json(
        calendar
            .read()
            .expect("meeting types lock should not be poisoned")
            .meeting_types
            .clone(),
    )
}

async fn create_meeting_type(
    State(calendar): State<Calendar>,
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
    calendar
        .write()
        .expect("meeting types lock should not be poisoned")
        .meeting_types
        .push(meeting_type.clone());

    Ok((axum::http::StatusCode::CREATED, Json(meeting_type)))
}

async fn delete_meeting_type(
    State(calendar): State<Calendar>,
    Path(meeting_type_id): Path<String>,
) -> Result<axum::http::StatusCode, (axum::http::StatusCode, Json<ApiError>)> {
    let mut calendar_data = calendar
        .write()
        .expect("meeting types lock should not be poisoned");
    let Some(index) = calendar_data
        .meeting_types
        .iter()
        .position(|meeting_type| meeting_type.id == meeting_type_id)
    else {
        return Err((
            axum::http::StatusCode::NOT_FOUND,
            Json(ApiError {
                message: "Meeting type not found.",
            }),
        ));
    };

    calendar_data.meeting_types.remove(index);
    Ok(axum::http::StatusCode::NO_CONTENT)
}

async fn meeting_type_availability(
    State(calendar): State<Calendar>,
    Path(meeting_type_id): Path<String>,
) -> Result<Json<AvailabilityResponse>, (axum::http::StatusCode, Json<ApiError>)> {
    let calendar_data = calendar
        .read()
        .expect("calendar lock should not be poisoned");
    let meeting_type = calendar_data
        .meeting_types
        .iter()
        .find(|meeting_type| meeting_type.id == meeting_type_id)
        .cloned();
    let meeting_type = meeting_type.ok_or((
        axum::http::StatusCode::NOT_FOUND,
        Json(ApiError {
            message: "Meeting type not found.",
        }),
    ))?;
    let bookings = calendar_data.bookings.clone();
    drop(calendar_data);

    let today = Utc::now().with_timezone(&Moscow).date_naive();
    let days = (1..=14)
        .map(|offset| {
            let date = today
                .checked_add_days(Days::new(offset))
                .expect("availability window dates should be valid");
            let date_string = date.format("%Y-%m-%d").to_string();
            let available_times =
                if matches!(date.weekday(), chrono::Weekday::Sat | chrono::Weekday::Sun) {
                    Vec::new()
                } else {
                    (9_u32 * 60..18_u32 * 60)
                        .step_by(30)
                        .filter(|start| {
                            start
                                .checked_add(meeting_type.duration_minutes)
                                .is_some_and(|end| end <= 18 * 60)
                        })
                        .filter(|start| {
                            let start = *start;
                            let end = start + meeting_type.duration_minutes;
                            !bookings.iter().any(|booking| {
                                booking.date == date_string
                                    && intervals_overlap(
                                        start,
                                        end,
                                        booking.start_minutes,
                                        booking.end_minutes,
                                    )
                            })
                        })
                        .map(|start| format!("{:02}:{:02}", start / 60, start % 60))
                        .collect()
                };

            AvailabilityDay {
                date: date_string,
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

fn intervals_overlap(first_start: u32, first_end: u32, second_start: u32, second_end: u32) -> bool {
    first_start < second_end && first_end > second_start
}

async fn create_booking(
    State(calendar): State<Calendar>,
    Json(request): Json<CreateBooking>,
) -> Result<(axum::http::StatusCode, Json<Booking>), (axum::http::StatusCode, Json<ApiError>)> {
    use axum::http::StatusCode;

    if request.guest_name.trim().is_empty()
        || request.guest_email.trim().is_empty()
        || !request.guest_email.contains('@')
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                message: "A guest name and valid email are required.",
            }),
        ));
    }

    let date = NaiveDate::parse_from_str(&request.date, "%Y-%m-%d").map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                message: "The selected date and time are not available.",
            }),
        )
    })?;
    let (hour, minute) = request.start_time.split_once(':').ok_or((
        StatusCode::BAD_REQUEST,
        Json(ApiError {
            message: "The selected date and time are not available.",
        }),
    ))?;
    let hour = hour.parse::<u32>().map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                message: "The selected date and time are not available.",
            }),
        )
    })?;
    let minute = minute.parse::<u32>().map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                message: "The selected date and time are not available.",
            }),
        )
    })?;
    if hour >= 24 || minute >= 60 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                message: "The selected date and time are not available.",
            }),
        ));
    }
    let start_minutes = hour * 60 + minute;

    // Keep occupancy validation and insertion inside one write lock so that two
    // overlapping requests cannot both observe the slot as free.
    let mut calendar_data = calendar
        .write()
        .expect("calendar lock should not be poisoned");
    let meeting_type = calendar_data
        .meeting_types
        .iter()
        .find(|meeting_type| meeting_type.id == request.meeting_type_id)
        .cloned()
        .ok_or((
            StatusCode::NOT_FOUND,
            Json(ApiError {
                message: "Meeting type not found.",
            }),
        ))?;
    let today = Utc::now().with_timezone(&Moscow).date_naive();
    let final_date = today
        .checked_add_days(Days::new(14))
        .expect("availability window dates should be valid");
    let Some(end_minutes) = start_minutes.checked_add(meeting_type.duration_minutes) else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                message: "The selected date and time are not available.",
            }),
        ));
    };
    if date <= today
        || date > final_date
        || matches!(date.weekday(), chrono::Weekday::Sat | chrono::Weekday::Sun)
        || !(9 * 60..18 * 60).contains(&start_minutes)
        || (start_minutes - 9 * 60) % 30 != 0
        || end_minutes > 18 * 60
    {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                message: "The selected date and time are not available.",
            }),
        ));
    }
    if calendar_data.bookings.iter().any(|booking| {
        booking.date == request.date
            && intervals_overlap(
                start_minutes,
                end_minutes,
                booking.start_minutes,
                booking.end_minutes,
            )
    }) {
        return Err((
            StatusCode::CONFLICT,
            Json(ApiError {
                message: "This time was just booked. Refresh availability and choose another slot.",
            }),
        ));
    }

    let booking = Booking {
        id: format!(
            "booking-{}",
            NEXT_BOOKING_ID.fetch_add(1, Ordering::Relaxed)
        ),
        meeting_type_id: request.meeting_type_id,
        meeting_type_name: meeting_type.name,
        date: request.date,
        start_time: format!("{hour:02}:{minute:02}"),
        end_time: format!("{:02}:{:02}", end_minutes / 60, end_minutes % 60),
        guest_name: request.guest_name.trim().to_owned(),
        guest_email: request.guest_email.trim().to_owned(),
        start_minutes,
        end_minutes,
    };
    calendar_data.bookings.push(booking.clone());
    Ok((StatusCode::CREATED, Json(booking)))
}

async fn list_upcoming_bookings(State(calendar): State<Calendar>) -> Json<Vec<Booking>> {
    let now = Utc::now().with_timezone(&Moscow);
    let today = now.date_naive().format("%Y-%m-%d").to_string();
    let current_second = now.time().num_seconds_from_midnight();
    let mut bookings: Vec<_> = calendar
        .read()
        .expect("calendar lock should not be poisoned")
        .bookings
        .iter()
        .filter(|booking| {
            booking.date > today
                || (booking.date == today && booking.start_minutes * 60 > current_second)
        })
        .cloned()
        .collect();
    bookings.sort_by(|left, right| {
        left.date
            .cmp(&right.date)
            .then_with(|| left.start_minutes.cmp(&right.start_minutes))
    });
    Json(bookings)
}

fn app() -> Router {
    let frontend_origin =
        std::env::var("FRONTEND_ORIGIN").unwrap_or_else(|_| "http://localhost:5173".to_owned());
    let frontend_dir = std::env::var("FRONTEND_DIR").unwrap_or_else(|_| "frontend/dist".to_owned());
    let allowed_origin = frontend_origin
        .parse::<HeaderValue>()
        .expect("FRONTEND_ORIGIN must be a valid HTTP origin");

    let cors = CorsLayer::new()
        .allow_origin(allowed_origin)
        .allow_methods([Method::GET, Method::POST, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE]);

    Router::new()
        .route("/api/health", get(health))
        .route(
            "/api/meeting-types",
            get(list_meeting_types).post(create_meeting_type),
        )
        .route(
            "/api/meeting-types/{meeting_type_id}",
            delete(delete_meeting_type),
        )
        .route(
            "/api/meeting-types/{meeting_type_id}/availability",
            get(meeting_type_availability),
        )
        .route(
            "/api/bookings",
            get(list_upcoming_bookings).post(create_booking),
        )
        .nest_service("/assets", ServeDir::new(format!("{frontend_dir}/assets")))
        .route_service(
            "/calendar.svg",
            tower_http::services::ServeFile::new(format!("{frontend_dir}/calendar.svg")),
        )
        .route_service(
            "/favicon.svg",
            tower_http::services::ServeFile::new(format!("{frontend_dir}/favicon.svg")),
        )
        .with_state(Arc::new(RwLock::new(CalendarData::default())))
        .layer(cors)
        .fallback(spa_fallback)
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
        response::Response,
        Router,
    };
    use chrono::{Datelike, Days, NaiveDate, Utc};
    use chrono_tz::Europe::Moscow;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn create_type(router: &Router, name: &str, duration_minutes: u32) -> String {
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/meeting-types")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "name": name,
                            "description": "A test meeting",
                            "durationMinutes": duration_minutes
                        })
                        .to_string(),
                    ))
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");
        let body = response
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        let meeting_type: serde_json::Value =
            serde_json::from_slice(&body).expect("meeting type should be JSON");
        meeting_type["id"]
            .as_str()
            .expect("meeting type should have an ID")
            .to_owned()
    }

    fn next_weekday() -> String {
        (1..=7)
            .map(|offset| {
                Utc::now()
                    .with_timezone(&Moscow)
                    .date_naive()
                    .checked_add_days(Days::new(offset))
                    .expect("date should be valid")
            })
            .find(|date| !matches!(date.weekday(), chrono::Weekday::Sat | chrono::Weekday::Sun))
            .expect("a weekday should occur within seven days")
            .format("%Y-%m-%d")
            .to_string()
    }

    async fn book(
        router: &Router,
        meeting_type_id: &str,
        date: &str,
        start_time: &str,
    ) -> Response {
        router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/bookings")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "meetingTypeId": meeting_type_id,
                            "date": date,
                            "startTime": start_time,
                            "guestName": "Ada Lovelace",
                            "guestEmail": "ada@example.test"
                        })
                        .to_string(),
                    ))
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request")
    }

    async fn delete_type(router: &Router, meeting_type_id: &str) -> Response {
        router
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/api/meeting-types/{meeting_type_id}"))
                    .body(Body::empty())
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request")
    }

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
    async fn guest_can_book_a_free_slot_and_it_disappears_from_availability() {
        let router = app();
        let meeting_type_id = create_type(&router, "Introduction", 30).await;
        let date = next_weekday();

        let response = book(&router, &meeting_type_id, &date, "09:00").await;
        assert_eq!(response.status(), StatusCode::CREATED);
        let body = response
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        let booking: serde_json::Value =
            serde_json::from_slice(&body).expect("booking response should be JSON");
        assert_eq!(booking["meetingTypeId"], meeting_type_id);
        assert_eq!(booking["date"], date);
        assert_eq!(booking["startTime"], "09:00");
        assert_eq!(booking["endTime"], "09:30");
        assert_eq!(booking["guestName"], "Ada Lovelace");
        assert_eq!(booking["guestEmail"], "ada@example.test");

        let availability = router
            .oneshot(
                Request::builder()
                    .uri(format!("/api/meeting-types/{meeting_type_id}/availability"))
                    .body(Body::empty())
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");
        let body = availability
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        let availability: serde_json::Value =
            serde_json::from_slice(&body).expect("availability should be JSON");
        let day = availability["days"]
            .as_array()
            .expect("availability should contain days")
            .iter()
            .find(|day| day["date"] == date)
            .expect("requested weekday should be in the availability window");
        assert!(!day["availableTimes"]
            .as_array()
            .expect("available times should be an array")
            .iter()
            .any(|time| time == "09:00"));
    }

    #[tokio::test]
    async fn overlapping_bookings_with_different_durations_conflict() {
        let router = app();
        let long_meeting = create_type(&router, "Long meeting", 60).await;
        let short_meeting = create_type(&router, "Short meeting", 30).await;
        let date = next_weekday();

        assert_eq!(
            book(&router, &long_meeting, &date, "09:00").await.status(),
            StatusCode::CREATED
        );
        let conflict = book(&router, &short_meeting, &date, "09:30").await;
        assert_eq!(conflict.status(), StatusCode::CONFLICT);
        let body = conflict
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        let error: serde_json::Value =
            serde_json::from_slice(&body).expect("conflict should be JSON");
        assert_eq!(
            error["message"],
            "This time was just booked. Refresh availability and choose another slot."
        );
    }

    #[tokio::test]
    async fn meetings_from_different_types_cannot_overlap() {
        let router = app();
        let first_type = create_type(&router, "First type", 30).await;
        let second_type = create_type(&router, "Second type", 30).await;
        let date = next_weekday();

        assert_eq!(
            book(&router, &first_type, &date, "10:00").await.status(),
            StatusCode::CREATED
        );
        assert_eq!(
            book(&router, &second_type, &date, "10:00").await.status(),
            StatusCode::CONFLICT
        );
    }

    #[tokio::test]
    async fn adjacent_meetings_are_allowed() {
        let router = app();
        let meeting_type_id = create_type(&router, "Half-hour meeting", 30).await;
        let date = next_weekday();

        assert_eq!(
            book(&router, &meeting_type_id, &date, "10:00")
                .await
                .status(),
            StatusCode::CREATED
        );
        assert_eq!(
            book(&router, &meeting_type_id, &date, "10:30")
                .await
                .status(),
            StatusCode::CREATED
        );
    }

    #[tokio::test]
    async fn concurrent_overlapping_requests_create_exactly_one_booking() {
        let router = app();
        let meeting_type_id = create_type(&router, "Thirty minutes", 30).await;
        let date = next_weekday();
        let first = book(&router, &meeting_type_id, &date, "11:00");
        let second = book(&router, &meeting_type_id, &date, "11:00");

        let (first, second) = tokio::join!(first, second);
        let statuses = [first.status(), second.status()];
        assert_eq!(
            statuses
                .iter()
                .filter(|status| **status == StatusCode::CREATED)
                .count(),
            1
        );
        assert_eq!(
            statuses
                .iter()
                .filter(|status| **status == StatusCode::CONFLICT)
                .count(),
            1
        );
    }

    #[tokio::test]
    async fn booking_requires_a_non_empty_guest_name_and_email_address() {
        let response = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/bookings")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "meetingTypeId": "meeting-type-1",
                            "date": next_weekday(),
                            "startTime": "09:00",
                            "guestName": "  ",
                            "guestEmail": "not-an-email"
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
            serde_json::from_slice(&body).expect("error response should be JSON");
        assert_eq!(
            error["message"],
            "A guest name and valid email are required."
        );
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
    async fn owner_can_delete_a_meeting_type_without_bookings() {
        let router = app();
        let meeting_type_id = create_type(&router, "Удаляемая встреча", 30).await;

        let response = delete_type(&router, &meeting_type_id).await;
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert!(response
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes()
            .is_empty());

        let catalog = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/meeting-types")
                    .body(Body::empty())
                    .expect("request should be valid"),
            )
            .await
            .expect("router should handle the request");
        let body = catalog
            .into_body()
            .collect()
            .await
            .expect("response body should be readable")
            .to_bytes();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&body).expect("catalog should be JSON"),
            serde_json::json!([])
        );

        assert_eq!(
            router
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(format!("/api/meeting-types/{meeting_type_id}/availability"))
                        .body(Body::empty())
                        .expect("request should be valid"),
                )
                .await
                .expect("router should handle the request")
                .status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            book(&router, &meeting_type_id, &next_weekday(), "09:00")
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn deleting_a_meeting_type_preserves_existing_upcoming_bookings() {
        let router = app();
        let meeting_type_id = create_type(&router, "Сохранённая встреча", 30).await;
        let date = next_weekday();
        assert_eq!(
            book(&router, &meeting_type_id, &date, "09:00")
                .await
                .status(),
            StatusCode::CREATED
        );

        assert_eq!(
            delete_type(&router, &meeting_type_id).await.status(),
            StatusCode::NO_CONTENT
        );

        let response = router
            .oneshot(
                Request::builder()
                    .uri("/api/bookings")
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
        let bookings: serde_json::Value =
            serde_json::from_slice(&body).expect("bookings should be JSON");
        assert_eq!(bookings.as_array().map(Vec::len), Some(1));
        assert!(!bookings[0]["id"].as_str().unwrap_or_default().is_empty());
        assert_eq!(bookings[0]["meetingTypeId"], meeting_type_id);
        assert_eq!(bookings[0]["meetingTypeName"], "Сохранённая встреча");
        assert_eq!(bookings[0]["date"], date);
        assert_eq!(bookings[0]["startTime"], "09:00");
        assert_eq!(bookings[0]["endTime"], "09:30");
        assert_eq!(bookings[0]["guestName"], "Ada Lovelace");
        assert_eq!(bookings[0]["guestEmail"], "ada@example.test");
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

    #[tokio::test]
    async fn owner_can_list_upcoming_bookings_from_all_types_in_chronological_order() {
        let router = app();
        let later_type = create_type(&router, "Later meeting", 30).await;
        let earlier_type = create_type(&router, "Earlier meeting", 30).await;
        let date = next_weekday();
        let later_date = (1..=7)
            .map(|offset| {
                NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                    .expect("the selected date should be valid")
                    .checked_add_days(Days::new(offset))
                    .expect("the later date should be valid")
            })
            .find(|candidate| {
                !matches!(
                    candidate.weekday(),
                    chrono::Weekday::Sat | chrono::Weekday::Sun
                )
            })
            .expect("a later weekday should occur within seven days")
            .format("%Y-%m-%d")
            .to_string();

        assert_eq!(
            book(&router, &later_type, &date, "11:00").await.status(),
            StatusCode::CREATED
        );
        assert_eq!(
            book(&router, &earlier_type, &date, "09:00").await.status(),
            StatusCode::CREATED
        );
        assert_eq!(
            book(&router, &earlier_type, &later_date, "09:00")
                .await
                .status(),
            StatusCode::CREATED
        );

        let response = router
            .oneshot(
                Request::builder()
                    .uri("/api/bookings")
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
        let bookings: serde_json::Value =
            serde_json::from_slice(&body).expect("bookings should be JSON");
        assert_eq!(bookings.as_array().map(Vec::len), Some(3));
        assert_eq!(bookings[0]["meetingTypeId"], earlier_type);
        assert_eq!(bookings[0]["meetingTypeName"], "Earlier meeting");
        assert_eq!(bookings[0]["date"], date);
        assert_eq!(bookings[0]["startTime"], "09:00");
        assert_eq!(bookings[0]["endTime"], "09:30");
        assert_eq!(bookings[0]["guestName"], "Ada Lovelace");
        assert_eq!(bookings[0]["guestEmail"], "ada@example.test");
        assert_eq!(bookings[1]["meetingTypeId"], later_type);
        assert_eq!(bookings[1]["meetingTypeName"], "Later meeting");
        assert_eq!(bookings[1]["date"], date);
        assert_eq!(bookings[1]["startTime"], "11:00");
        assert_eq!(bookings[1]["endTime"], "11:30");
        assert_eq!(bookings[1]["guestName"], "Ada Lovelace");
        assert_eq!(bookings[1]["guestEmail"], "ada@example.test");
        assert_eq!(bookings[2]["meetingTypeId"], earlier_type);
        assert_eq!(bookings[2]["meetingTypeName"], "Earlier meeting");
        assert_eq!(bookings[2]["date"], later_date);
        assert_eq!(bookings[2]["startTime"], "09:00");
        assert_eq!(bookings[2]["endTime"], "09:30");
        assert_eq!(bookings[2]["guestName"], "Ada Lovelace");
        assert_eq!(bookings[2]["guestEmail"], "ada@example.test");
    }

    #[tokio::test]
    async fn owner_sees_an_empty_list_when_there_are_no_upcoming_bookings() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api/bookings")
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
        let bookings: serde_json::Value =
            serde_json::from_slice(&body).expect("bookings should be JSON");
        assert_eq!(bookings, serde_json::json!([]));
    }
}
