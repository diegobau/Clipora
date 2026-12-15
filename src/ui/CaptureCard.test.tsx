// @vitest-environment jsdom
import { afterEach, expect, it, vi } from 'vitest';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';
import { CaptureCard } from './CaptureCard';
vi.mock('@tauri-apps/api/core', () => ({ convertFileSrc: (s: string) => s, invoke: vi.fn() }));
const item = { capture: { id: 'one', width: 10, height: 10 }, pinned: false, addedAt: 1 };
afterEach(() => { cleanup(); vi.useRealTimers(); });
it('opens the viewer on double click without starting a drag', () => {
  vi.mocked(invoke).mockResolvedValue(undefined);
  render(<CaptureCard item={item} close={vi.fn()} pin={vi.fn()} toast={vi.fn()} variant="clothesline" />);
  const image = screen.getByAltText('Captura');
  fireEvent.pointerDown(image, { button: 0, pointerId: 1 });
  fireEvent.pointerUp(image, { button: 0, pointerId: 1 });
  fireEvent.pointerDown(image, { button: 0, pointerId: 1, detail: 2, clientX: 10 });
  fireEvent.pointerMove(image, { buttons: 1, pointerId: 1, clientX: 20 });
  fireEvent.pointerUp(image, { button: 0, pointerId: 1 });
  fireEvent.doubleClick(image);
  expect(invoke).toHaveBeenCalledWith('open_viewer', { id: 'one' });
  expect(invoke).not.toHaveBeenCalledWith('drag_capture', { id: 'one' });
});
it('expires after configured duration, but does not expire when persistent', () => {
  vi.useFakeTimers();
  const close = vi.fn().mockResolvedValue(undefined);
  const props = { item, close, pin: vi.fn(), toast: vi.fn(), variant: 'classic' as const, durationSeconds: 2, persistIndefinitely: false };
  const view = render(<CaptureCard {...props} />);
  act(() => { vi.advanceTimersByTime(1900); });
  expect(close).not.toHaveBeenCalled();
  act(() => { vi.advanceTimersByTime(100); });
  act(() => { vi.advanceTimersByTime(180); });
  expect(close).toHaveBeenCalledWith('one');
  view.unmount();
  close.mockClear();
  render(<CaptureCard {...props} persistIndefinitely />);
  act(() => { vi.advanceTimersByTime(10000); });
  expect(close).not.toHaveBeenCalled();
});
