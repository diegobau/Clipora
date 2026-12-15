import { describe, expect, it } from 'vitest';
import { neighbor, clampZoom, toggleZoom } from './viewerLogic';

describe('viewer navigation and zoom', () => {
  it('wraps neighbors in both directions and handles missing captures', () => {
    expect(neighbor(['a', 'b', 'c'], 'a', -1)).toBe('c');
    expect(neighbor(['a', 'b', 'c'], 'c', 1)).toBe('a');
    expect(neighbor([], 'a', 1)).toBeNull();
    expect(neighbor(['a'], 'missing', 1)).toBeNull();
  });
  it('clamps zoom and toggles fit and actual size', () => {
    expect(clampZoom(0)).toBe(0.1);
    expect(clampZoom(20)).toBe(5);
    expect(clampZoom(2)).toBe(2);
    expect(toggleZoom(null)).toBe(1);
    expect(toggleZoom(1)).toBeNull();
  });
});
