// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import { createElement } from 'react';
import { render, fireEvent, screen, waitFor, cleanup } from '@testing-library/react';

const mocks = vi.hoisted(() => ({ invoke: vi.fn(), listen: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke, convertFileSrc: (value: string) => value }));
vi.mock('@tauri-apps/api/event', () => ({ listen: mocks.listen }));
import { Shelf } from './ui/Shelf';
import { elapsed, pauseTimer, resumeTimer, expired } from './ui/Shelf';

describe('shelf actions', () => {
  it('copies the chosen capture through the native command and reports success', async () => {
    mocks.invoke.mockImplementation((name: string) => Promise.resolve(name === 'shelf_state' ? { items: [{ capture: { id: '1', width: 1, height: 1 }, pinned: true, addedAt: 1 }], visibleItems: [{ capture: { id: '1', width: 1, height: 1 }, pinned: true, addedAt: 1 }], total: 1, maxVisible: 3 } : undefined));
    mocks.listen.mockResolvedValue(() => {});
    render(createElement(Shelf));
    fireEvent.click(await screen.findByText('Copiar'));
    await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith('copy_capture_to_clipboard', { id: '1' }));
    expect(await screen.findByText('Copiado al portapapeles')).toBeTruthy();
    cleanup();
  });
});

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
