
# Booking


## Properties

Name | Type
------------ | -------------
`id` | string
`meetingTypeId` | string
`meetingTypeName` | string
`date` | Date
`startTime` | string
`endTime` | string
`guestName` | string
`guestEmail` | string

## Example

```typescript
import type { Booking } from 'calendar-api'

// TODO: Update the object below with actual values
const example = {
  "id": null,
  "meetingTypeId": null,
  "meetingTypeName": null,
  "date": null,
  "startTime": null,
  "endTime": null,
  "guestName": null,
  "guestEmail": null,
} satisfies Booking

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as Booking
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


