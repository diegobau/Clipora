// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import { capturePointer, releasePointer } from './pointerCapture';

describe('pointer capture', () => {
  it.each([['capture', capturePointer, 'setPointerCapture'], ['release', releasePointer, 'releasePointerCapture']] as const)('%s tolerates an inactive pointer but propagates other errors', (_name, action, method) => {
    const el = document.createElement('div');
    const call = vi.spyOn(el, method).mockImplementation(() => { throw new DOMException('inactive', 'NotFoundError'); });
    expect(() => action(el, 4)).not.toThrow();
    expect(call).toHaveBeenCalledWith(4);
    call.mockImplementation(() => { throw new Error('unexpected'); });
    expect(() => action(el, 4)).toThrow('unexpected');
    call.mockRestore();
  });
});
