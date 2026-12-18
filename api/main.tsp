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

  @delete
  @route("/{meetingTypeId}")
  @summary("Deletes a meeting type while preserving existing bookings")
  delete(@path meetingTypeId: string): DeleteMeetingTypeResponse | NotFoundResponse;

  @get
  @route("/{meetingTypeId}/availability")
  @summary("Lists available meeting times in the next 14 calendar dates")
  availability(@path meetingTypeId: string): AvailabilityResponse | NotFoundResponse;
}

@route("/api/bookings")
@tag("Bookings")
interface Bookings {
  @get
  @summary("Lists upcoming bookings for the calendar owner")
  listUpcoming(): Booking[];

  @post
  @summary("Books a free slot for a guest")
  create(
    @body request: CreateBookingRequest,
  ): CreateBookingResponse | BadRequestResponse | NotFoundResponse | ConflictResponse;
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

model AvailabilityResponse {
  meetingTypeId: string;
  timezone: "Europe/Moscow";
  days: AvailabilityDay[];
}

model AvailabilityDay {
  date: plainDate;
  availableTimes: string[];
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

model DeleteMeetingTypeResponse {
  @statusCode statusCode: 204;
}

model BadRequestResponse {
  @statusCode statusCode: 400;
  @body body: ApiError;
}

model NotFoundResponse {
  @statusCode statusCode: 404;
  @body body: ApiError;
}

model ApiError {
  message: string;
}

model CreateBookingRequest {
  meetingTypeId: string;
  date: plainDate;
  startTime: string;
  guestName: string;
  guestEmail: string;
}

model Booking {
  id: string;
  meetingTypeId: string;
  meetingTypeName: string;
  date: plainDate;
  startTime: string;
  endTime: string;
  guestName: string;
  guestEmail: string;
}

model CreateBookingResponse {
  @statusCode statusCode: 201;
  @body body: Booking;
}

model ConflictResponse {
  @statusCode statusCode: 409;
  @body body: ApiError;
}
