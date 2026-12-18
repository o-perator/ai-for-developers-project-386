import {
  BookingsApi,
  Configuration,
  DefaultApi,
  MeetingTypesApi,
} from '$lib/api/generated/src';

const configuredBasePath: unknown = import.meta.env.VITE_API_URL;
const basePath =
  typeof configuredBasePath === 'string' && configuredBasePath.length > 0
    ? configuredBasePath
    : 'http://localhost:3000';

const configuration = new Configuration({ basePath });

export const api = new DefaultApi(configuration);
export const meetingTypesApi = new MeetingTypesApi(configuration);
export const bookingsApi = new BookingsApi(configuration);
