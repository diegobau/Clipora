// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from 'vitest';

const { invoke } = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));

import { useShelfSettings } from './shelfSettings';

describe('shelf settings', () => {
  beforeEach(() => invoke.mockReset());

  it('copies each own capture to the clipboard by default', () => {
    expect(useShelfSettings.getState().copyOnCapture).toBe(true);
  });

  it('persists the copy-on-capture choice as a boolean', async () => {
    invoke.mockResolvedValueOnce(undefined);
    await useShelfSettings.getState().setField('copyOnCapture', false);
    expect(invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'copyOnCapture', value: 'false' });
    expect(useShelfSettings.getState().copyOnCapture).toBe(false);
  });

  it('loads settings into local state', async () => {
    const values = { shelfStyle: 'List', shelfPosition: 'TopLeft', shelfMonitor: 'display', shelfThumbnailSize: 128, shelfMaxVisible: 5, shelfDurationSeconds: 12, shelfPersistIndefinitely: true, shelfAnimation: 'Reduced', shelfOpacity: 0.5, shelfAutohide: true, theme: 'Dark' };
    invoke.mockResolvedValueOnce(values);
    await useShelfSettings.getState().load();
    expect(invoke).toHaveBeenCalledWith('get_shelf_settings');
    expect(useShelfSettings.getState()).toMatchObject(values);
  });

  it('defaults to excluding the shelf and persists the capture visibility preference', async () => {
    expect(useShelfSettings.getState().allowShelfCapture).toBe(false);
    invoke.mockResolvedValueOnce(undefined);
    await useShelfSettings.getState().setField('allowShelfCapture', true);
    expect(invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'allowShelfCapture', value: 'true' });
    expect(useShelfSettings.getState().allowShelfCapture).toBe(true);
  });

  it('persists and updates a field', async () => {
    invoke.mockResolvedValueOnce(undefined);
    await useShelfSettings.getState().setField('shelfStyle', 'Clothesline');
    expect(invoke).toHaveBeenCalledWith('set_shelf_setting', { key: 'shelfStyle', value: 'Clothesline' });
    expect(useShelfSettings.getState().shelfStyle).toBe('Clothesline');
  });
});
