import { describe, expect, it } from 'vitest';
import { en } from './en';
import { format, pickMessages } from './index';
import { tr } from './tr';

describe('i18n', () => {
  it('picks Turkish for tr locales and English otherwise', () => {
    expect(pickMessages('tr-TR')).toBe(tr);
    expect(pickMessages('de-DE')).toBe(en);
  });

  it('fills placeholders and keeps unknown ones', () => {
    expect(format('a {x} {y}', { x: '1' })).toBe('a 1 {y}');
  });
});
