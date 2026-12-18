import "@typespec/http";
import "@typespec/openapi3";

using TypeSpec.Http;
using TypeSpec.OpenAPI;

@service(#{ title: "Calendar Booking API" })
@server("http://localhost:3000", "Local development server")
namespace CalendarBooking;

@route("/api/health")
@summary("Checks API availability")
@get
op health(): HealthResponse;

@route("/api/meeting-types")
@tag("Meeting types")
interface MeetingTypes {
  @get
  @summary("Lists meeting types available to guests")
  list(): MeetingType[];

  @post
  @summary("Creates a meeting type")
  create(@body request: CreateMeetingTypeRequest): CreateMeetingTypeResponse | BadRequestResponse;
}

model HealthResponse {
  status: "ok";
}

model MeetingType {
  id: string;
  name: string;
  description: string;
  durationMinutes: int32;
}

model CreateMeetingTypeRequest {
  name: string;
  description: string;
  @minValue(1)
  durationMinutes: int32;
}

model CreateMeetingTypeResponse {
  @statusCode statusCode: 201;
  @body body: MeetingType;
}

model BadRequestResponse {
  @statusCode statusCode: 400;
  @body body: ApiError;
}

model ApiError {
  message: string;
}
