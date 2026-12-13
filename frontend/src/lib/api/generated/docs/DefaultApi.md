# DefaultApi

All URIs are relative to *http://localhost:3000*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**health**](DefaultApi.md#health) | **GET** /api/health | Checks API availability |



## health

> HealthResponse health()

Checks API availability

### Example

```ts
import {
  Configuration,
  DefaultApi,
} from 'calendar-api';
import type { HealthRequest } from 'calendar-api';

async function example() {
  console.log("🚀 Testing calendar-api SDK...");
  const api = new DefaultApi();

  try {
    const data = await api.health();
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

[**HealthResponse**](HealthResponse.md)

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

