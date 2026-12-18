# MeetingTypesApi

All URIs are relative to *http://localhost:3000*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**meetingTypesAvailability**](MeetingTypesApi.md#meetingtypesavailability) | **GET** /api/meeting-types/{meetingTypeId}/availability | Lists available meeting times in the next 14 calendar dates |
| [**meetingTypesCreate**](MeetingTypesApi.md#meetingtypescreate) | **POST** /api/meeting-types | Creates a meeting type |
| [**meetingTypesDelete**](MeetingTypesApi.md#meetingtypesdelete) | **DELETE** /api/meeting-types/{meetingTypeId} | Deletes a meeting type while preserving existing bookings |
| [**meetingTypesList**](MeetingTypesApi.md#meetingtypeslist) | **GET** /api/meeting-types | Lists meeting types available to guests |



## meetingTypesAvailability

> AvailabilityResponse meetingTypesAvailability(meetingTypeId)

Lists available meeting times in the next 14 calendar dates

### Example

```ts
import {
  Configuration,
  MeetingTypesApi,
} from 'calendar-api';
import type { MeetingTypesAvailabilityRequest } from 'calendar-api';

async function example() {
  console.log("🚀 Testing calendar-api SDK...");
  const api = new MeetingTypesApi();

  const body = {
    // string
    meetingTypeId: meetingTypeId_example,
  } satisfies MeetingTypesAvailabilityRequest;

  try {
    const data = await api.meetingTypesAvailability(body);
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
| **meetingTypeId** | `string` |  | [Defaults to `undefined`] |

### Return type

[**AvailabilityResponse**](AvailabilityResponse.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The request has succeeded. |  -  |
| **404** | The server cannot find the requested resource. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## meetingTypesCreate

> MeetingType meetingTypesCreate(createMeetingTypeRequest)

Creates a meeting type

### Example

```ts
import {
  Configuration,
  MeetingTypesApi,
} from 'calendar-api';
import type { MeetingTypesCreateRequest } from 'calendar-api';

async function example() {
  console.log("🚀 Testing calendar-api SDK...");
  const api = new MeetingTypesApi();

  const body = {
    // CreateMeetingTypeRequest
    createMeetingTypeRequest: ...,
  } satisfies MeetingTypesCreateRequest;

  try {
    const data = await api.meetingTypesCreate(body);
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
| **createMeetingTypeRequest** | [CreateMeetingTypeRequest](CreateMeetingTypeRequest.md) |  | |

### Return type

[**MeetingType**](MeetingType.md)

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

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## meetingTypesDelete

> meetingTypesDelete(meetingTypeId)

Deletes a meeting type while preserving existing bookings

### Example

```ts
import {
  Configuration,
  MeetingTypesApi,
} from 'calendar-api';
import type { MeetingTypesDeleteRequest } from 'calendar-api';

async function example() {
  console.log("🚀 Testing calendar-api SDK...");
  const api = new MeetingTypesApi();

  const body = {
    // string
    meetingTypeId: meetingTypeId_example,
  } satisfies MeetingTypesDeleteRequest;

  try {
    const data = await api.meetingTypesDelete(body);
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
| **meetingTypeId** | `string` |  | [Defaults to `undefined`] |

### Return type

`void` (Empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: `application/json`


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **204** | There is no content to send for this request, but the headers may be useful.  |  -  |
| **404** | The server cannot find the requested resource. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


## meetingTypesList

> Array&lt;MeetingType&gt; meetingTypesList()

Lists meeting types available to guests

### Example

```ts
import {
  Configuration,
  MeetingTypesApi,
} from 'calendar-api';
import type { MeetingTypesListRequest } from 'calendar-api';

async function example() {
  console.log("🚀 Testing calendar-api SDK...");
  const api = new MeetingTypesApi();

  try {
    const data = await api.meetingTypesList();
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

[**Array&lt;MeetingType&gt;**](MeetingType.md)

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

