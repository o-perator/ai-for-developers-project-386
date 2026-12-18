
# CreateBookingRequest


## Properties

Name | Type
------------ | -------------
`meetingTypeId` | string
`date` | Date
`startTime` | string
`guestName` | string
`guestEmail` | string

## Example

```typescript
import type { CreateBookingRequest } from 'calendar-api'

// TODO: Update the object below with actual values
const example = {
  "meetingTypeId": null,
  "date": null,
  "startTime": null,
  "guestName": null,
  "guestEmail": null,
} satisfies CreateBookingRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateBookingRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


