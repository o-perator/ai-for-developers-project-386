import { describe, expect, it } from 'vitest';
import { resolveRoute, routes } from './routing';

describe('application routes', () => {
  it.each([
    [routes.home, 'home'],
    [`${routes.booking}/`, 'booking'],
    [routes.owner, 'owner'],
    ['/unknown', 'notFound'],
  ] as const)('resolves %s to %s', (pathname, route) => {
    expect(resolveRoute(pathname)).toBe(route);
  });
});
