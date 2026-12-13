import { describe, expect, it } from 'vitest';
import { HealthResponseFromJSON } from './generated/src';

describe('generated health response', () => {
  it('parses the response defined by the OpenAPI contract', () => {
    expect(HealthResponseFromJSON({ status: 'ok' })).toEqual({ status: 'ok' });
  });
});
