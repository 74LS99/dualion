import { describe, expect, it } from 'vitest';
import { hotlistIndexForKey, normalizeHotlistKey } from './hotlist';

describe('favorite shortcuts', () => {
  it('accepts only one lowercase letter or digit', () => {
    expect(normalizeHotlistKey(' A ')).toBe('a');
    expect(normalizeHotlistKey('7')).toBe('7');
    expect(normalizeHotlistKey('ab')).toBe('');
    expect(normalizeHotlistKey('-')).toBe('');
    expect(normalizeHotlistKey('')).toBe('');
  });

  it('finds the favorite bound to a key case-insensitively', () => {
    const items = [{ key: 'w' }, { key: undefined }, { key: '2' }];
    expect(hotlistIndexForKey(items, 'W')).toBe(0);
    expect(hotlistIndexForKey(items, '2')).toBe(2);
    expect(hotlistIndexForKey(items, 'x')).toBe(-1);
    expect(hotlistIndexForKey(items, 'Enter')).toBe(-1);
  });
});
