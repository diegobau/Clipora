import { describe, expect, it } from 'vitest';
import { acceleratorFromKeydown, validateHotkey } from './hotkey';

describe('shelf shortcut', () => {
  it('formats physical keys with modifiers', () => {
    expect(acceleratorFromKeydown({ code: 'Digit5', ctrlKey: true, shiftKey: true, altKey: false, metaKey: false })).toBe('Ctrl+Shift+5');
    expect(acceleratorFromKeydown({ code: 'KeyA', ctrlKey: false, shiftKey: false, altKey: true, metaKey: false })).toBe('Alt+A');
  });
  it('rejects modifier-only, unmodified and conflicting shortcuts', () => {
    expect(acceleratorFromKeydown({ code: 'ShiftLeft', ctrlKey: false, shiftKey: true, altKey: false, metaKey: false })).toBeNull();
    expect(acceleratorFromKeydown({ code: 'KeyA', ctrlKey: false, shiftKey: false, altKey: false, metaKey: false })).toBeNull();
    expect(validateHotkey('Ctrl+Shift+4')).toBeTruthy();
    expect(validateHotkey('Super+Shift+S')).toBeTruthy();
    expect(validateHotkey('Ctrl+Shift+5')).toBeNull();
  });
});
