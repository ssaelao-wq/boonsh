import { describe, expect, it } from 'vitest';
import { windowRange } from '../useWindowed';

describe('windowRange', () => {
  it('draws the top of a long list with space for the rest', () => {
    const r = windowRange(10000, 1, 28, 0, 560);
    expect(r.first).toBe(0);
    expect(r.padTop).toBe(0);
    expect(r.last).toBe(20 + 6); // 20 visible rows + buffer
    expect(r.padBottom).toBe((10000 - 26) * 28);
  });

  it('keeps total height the same wherever it is scrolled', () => {
    for (const scroll of [0, 5000, 123456, 279000]) {
      const r = windowRange(10000, 1, 28, scroll, 560);
      expect(r.padTop + (r.last - r.first) * 28 + r.padBottom).toBe(10000 * 28);
    }
  });

  it('works in whole grid rows and trims the gap from the spacers', () => {
    const r = windowRange(1000, 4, 132, 13200, 600, 12); // pitch 120 + 12
    expect(r.first % 4).toBe(0);
    expect(r.padTop).toBe(r.first / 4 * 132 - 12);
    expect(r.last).toBeLessThanOrEqual(1000);
  });

  it('stays in range past the end and for a short list', () => {
    const r = windowRange(10, 1, 28, 99999, 560);
    expect(r.last).toBe(10);
    expect(r.first).toBeLessThanOrEqual(10);
    expect(r.padBottom).toBe(0);
  });
});
