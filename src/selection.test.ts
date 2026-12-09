import { describe, expect, it } from 'vitest';
import { selectionFromDrag } from './selection';

describe('selectionFromDrag', () => {
  it('normalizes reverse drags, scales to physical pixels, rounds, and clamps', () => {
    expect(selectionFromDrag({ x: 90.2, y: 70.5 }, { x: -10.4, y: -20.2 }, 1.5, 100, 80)).toEqual({
      x: 0, y: 0, width: 100, height: 80,
    });
  });

  it('converts a fractional forward drag into integer snapshot-relative pixels', () => {
    expect(selectionFromDrag({ x: 2, y: 3 }, { x: 12.4, y: 9.1 }, 2, 100, 80)).toEqual({
      x: 4, y: 6, width: 21, height: 13,
    });
  });
});
