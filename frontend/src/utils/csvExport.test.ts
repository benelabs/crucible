import { describe, expect, it } from 'vitest';
import { escapeCsv, toCsv } from './csvExport';

describe('csvExport', () => {
  it('escapes fields and keeps the requested column order', () => {
    expect(escapeCsv('a,"b"\n')).toBe('"a,""b""\n"');
    expect(toCsv([{ name: 'Alice', note: 'ready, now' }], ['name', 'note']))
      .toBe('name,note\nAlice,"ready, now"\n');
  });
});
