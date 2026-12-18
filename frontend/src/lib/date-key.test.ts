import { describe, expect, it } from 'vitest';
import { dateKey } from './date-key';

describe('dateKey', () => {
  it('returns the UTC calendar date for a date value', () => {
    expect(dateKey(new Date('2026-03-01T00:30:00+02:00'))).toBe('2026-02-28');
  });
});
