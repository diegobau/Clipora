import { describe, expect, it } from 'vitest';
import { clampScroll, inertiaStep, positionLabel, ropeScrollLeft, wheelScrollLeft, startWindowTimer, pauseWindowTimer, resumeWindowTimer, remainingWindowMs, HISTORY_CARD_WIDTH } from './historyView';

describe('history horizontal scroll mapping', () => {
  it('clamps scroll offsets to the content range at both ends', () => {
    expect(clampScroll(-40, 1850, 1000)).toBe(0);
    expect(clampScroll(900, 1850, 1000)).toBe(850);
    expect(clampScroll(120, 1850, 1000)).toBe(120);
    expect(clampScroll(50, 200, 1000)).toBe(0);
  });
  it('drags the rope one-to-one: pulling left reveals older cards on the right', () => {
    expect(ropeScrollLeft(100, 300, 240, 1850, 1000)).toBe(160);
    expect(ropeScrollLeft(100, 300, 360, 1850, 1000)).toBe(40);
    expect(ropeScrollLeft(10, 300, 360, 1850, 1000)).toBe(0);
    expect(ropeScrollLeft(800, 300, -5000, 1850, 1000)).toBe(850);
    expect(ropeScrollLeft(0, 300, 900, 1850, 1000)).toBe(0);
  });
  it('maps horizontal trackpad deltas and vertical wheel deltas to horizontal movement', () => {
    expect(wheelScrollLeft(100, 53, 2, 1850, 1000)).toBe(153);
    expect(wheelScrollLeft(100, 0, 40, 1850, 1000)).toBe(140);
    expect(wheelScrollLeft(840, 100, 0, 1850, 1000)).toBe(850);
    expect(wheelScrollLeft(10, -100, 0, 1850, 1000)).toBe(0);
  });
  it('reports the first visible card as N de M from the horizontal offset', () => {
    expect(HISTORY_CARD_WIDTH).toBe(230);
    expect(positionLabel(0, 230, 10)).toBe('1 de 10');
    expect(positionLabel(229, 230, 10)).toBe('1 de 10');
    expect(positionLabel(230, 230, 10)).toBe('2 de 10');
    expect(positionLabel(9999, 230, 10)).toBe('10 de 10');
    expect(positionLabel(0, 230, 0)).toBe('0 de 0');
  });
});

describe('history inertia', () => {
  it('moves by velocity times elapsed time and decays toward rest', () => {
    const first = inertiaStep(1, 16);
    expect(first.delta).toBeCloseTo(16, 5);
    expect(first.velocity).toBeLessThan(1);
    expect(first.velocity).toBeGreaterThan(0);
  });
  it('stops once the velocity is negligible and keeps the direction of the throw', () => {
    let step = { delta: 0, velocity: -2 };
    let total = 0;
    for (let frame = 0; frame < 2000 && step.velocity !== 0; frame++) {
      step = inertiaStep(step.velocity, 16);
      total += step.delta;
    }
    expect(step.velocity).toBe(0);
    expect(total).toBeLessThan(0);
    expect(Math.abs(total)).toBeGreaterThan(40);
    expect(inertiaStep(0, 16)).toEqual({ delta: 0, velocity: 0 });
  });
});

describe('window dismissal timer', () => {
  it('counts down only while running', () => {
    let timer = startWindowTimer(0);
    expect(remainingWindowMs(timer, 4000, 8000)).toBe(4000);
    timer = pauseWindowTimer(timer, 4000);
    expect(remainingWindowMs(timer, 60000, 8000)).toBe(4000);
    timer = resumeWindowTimer(timer, 60000);
    expect(remainingWindowMs(timer, 64000, 8000)).toBe(0);
    expect(remainingWindowMs(timer, 90000, 8000)).toBe(0);
  });
  it('ignores repeated pause and resume calls', () => {
    const paused = pauseWindowTimer(startWindowTimer(0), 1000);
    expect(pauseWindowTimer(paused, 5000)).toEqual(paused);
    const running = resumeWindowTimer(paused, 5000);
    expect(resumeWindowTimer(running, 6000)).toEqual(running);
  });
});
