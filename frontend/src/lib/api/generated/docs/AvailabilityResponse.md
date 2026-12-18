
# AvailabilityResponse


## Properties

Name | Type
------------ | -------------
`meetingTypeId` | string
`timezone` | string
`days` | [Array&lt;AvailabilityDay&gt;](AvailabilityDay.md)

## Example

```typescript
import type { AvailabilityResponse } from 'calendar-api'

// TODO: Update the object below with actual values
const example = {
  "meetingTypeId": null,
  "timezone": null,
  "days": null,
} satisfies AvailabilityResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as AvailabilityResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


