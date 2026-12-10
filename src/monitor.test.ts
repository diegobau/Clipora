import { describe, expect, it } from 'vitest';
import { monitorAction, monitorLabel } from './monitor';

describe('clipboard monitor presentation', () => {
  it.each([
    [{ consent: null, paused: false, running: false }, 'ask', 'ask'],
    [{ consent: false, paused: true, running: false }, 'off', 'enable'],
    [{ consent: true, paused: true, running: false }, 'paused', 'resume'],
    [{ consent: true, paused: false, running: true }, 'on', 'pause'],
    [{ consent: true, paused: false, running: false }, 'unavailable', 'pause'],
  ] as const)('maps %o to %s and %s', (state, label, action) => {
    expect(monitorLabel(state)).toBe(label);
    expect(monitorAction(state)).toBe(action);
  });
});
