# BookingsApi

All URIs are relative to *http://localhost:3000*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**bookingsCreate**](BookingsApi.md#bookingscreate) | **POST** /api/bookings | Books a free slot for a guest |
| [**bookingsListUpcoming**](BookingsApi.md#bookingslistupcoming) | **GET** /api/bookings | Lists upcoming bookings for the calendar owner |



## bookingsCreate

> Booking bookingsCreate(createBookingRequest)

Books a free slot for a guest

### Example

```ts
import {
  Configuration,
  BookingsApi,
} from 'calendar-api';
import type { BookingsCreateRequest } from 'calendar-api';

async function example() {
  console.log("🚀 Testing calendar-api SDK...");
  const api = new BookingsApi();

  const body = {
    // CreateBookingRequest
    createBookingRequest: ...,
  } satisfies BookingsCreateRequest;

  try {
    const data = await api.bookingsCreate(body);
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters


| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **createBookingRequest** | [CreateBookingRequest](CreateBookingRequest.md) |  | |

### Return type

[**Booking**](Booking.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: `application/json`
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **201** | The request has succeeded and a new resource has been created as a result. |  -  |
| **400** | The server could not understand the request due to invalid syntax. |  -  |
| **404** | The server cannot find the requested resource. |  -  |
| **409** | The request conflicts with the current state of the server. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## bookingsListUpcoming

> Array&lt;Booking&gt; bookingsListUpcoming()

Lists upcoming bookings for the calendar owner

### Example

```ts
import {
  Configuration,
  BookingsApi,
} from 'calendar-api';
import type { BookingsListUpcomingRequest } from 'calendar-api';

async function example() {
  console.log("🚀 Testing calendar-api SDK...");
  const api = new BookingsApi();

  try {
    const data = await api.bookingsListUpcoming();
    console.log(data);
  } catch (error) {
    console.error(error);
  }
}

// Run the test
example().catch(console.error);
```

### Parameters

This endpoint does not need any parameter.

### Return type

[**Array&lt;Booking&gt;**](Booking.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The request has succeeded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)

