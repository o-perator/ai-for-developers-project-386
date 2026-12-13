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

model HealthResponse {
  status: "ok";
}
