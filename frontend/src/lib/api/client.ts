import { Configuration, DefaultApi } from '$lib/api/generated/src';

const configuredBasePath: unknown = import.meta.env.VITE_API_URL;
const basePath =
  typeof configuredBasePath === 'string' && configuredBasePath.length > 0
    ? configuredBasePath
    : 'http://localhost:3000';

export const api = new DefaultApi(new Configuration({ basePath }));
