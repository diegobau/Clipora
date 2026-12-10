import { describe, expect, it } from 'vitest';
import { elapsed, pauseTimer, resumeTimer, expired } from './ui/Shelf';

describe('shelf timer', () => {
  it('counts elapsed time and expires at the threshold', () => {
    const timer = { elapsed: 500, startedAt: 1000 };
    expect(elapsed(timer, 1500)).toBe(1000);
    expect(expired(timer, 8499, 8000)).toBe(false);
    expect(expired(timer, 8500, 8000)).toBe(true);
  });
  it('pauses and resumes without counting paused time', () => {
    const paused = pauseTimer({ elapsed: 0, startedAt: 1000 }, 2000);
    expect(elapsed(paused, 9000)).toBe(1000);
    expect(elapsed(resumeTimer(paused, 10000), 10500)).toBe(1500);
  });
});
