import { describe, expect, it } from 'vitest';
import { imageWeight, ropeSag, springPosition } from './ropePhysics';

describe('rope weight', () => {
  it('bounds image weight and makes larger images pull further', () => {
    expect(imageWeight(0, 0)).toBe(0.5);
    expect(imageWeight(100, 100)).toBeLessThan(imageWeight(1000, 1000));
    expect(imageWeight(100000, 100000)).toBe(2);
    expect(ropeSag(2)).toBeGreaterThan(ropeSag(0.5));
  });
  it('dips on landing, rebounds, and settles with bounded weight', () => {
    expect(springPosition(0, 1)).toBeCloseTo(0);
    expect(springPosition(120, 1)).toBeGreaterThan(0);
    expect(springPosition(400, 1)).toBeLessThan(0);
    expect(Math.abs(springPosition(2000, 1))).toBeLessThan(0.01);
    expect(springPosition(120, 2)).toBeGreaterThan(springPosition(120, 0.5));
  });
});
