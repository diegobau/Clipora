import type { ShelfSettings } from '../shelfSettings';

type Args = Record<string, unknown>;
export function installDemoRuntime(params: URLSearchParams) {
  const pick = <T extends string>(key: string, values: readonly T[], fallback: T): T => {
    const value = params.get(key);
    return values.find(item => item === value) ?? fallback;
  };
  const view = pick('view', ['shelf', 'main', 'settings', 'viewer'] as const, 'main');
  const style = pick('style', ['Classic', 'List', 'Clothesline', 'ClotheslineFull'] as const, 'Classic');
  const animation = pick('animation', ['Full', 'Reduced', 'None'] as const, 'Full');
  const requested = Number(params.get('count') ?? 12);
  const count = Number.isFinite(requested) ? Math.max(0, Math.min(24, Math.floor(requested))) : 12;
  const settings: ShelfSettings = { shelfStyle: style, shelfPosition: 'BottomRight', shelfFullPosition: 'TopRight', shelfFullOffsetPx: 80, shelfHistoryDays: 7, shelfMonitor: null, shelfThumbnailSize: 240, shelfMaxVisible: 3, shelfDurationSeconds: 8, shelfPersistIndefinitely: params.get('persist') === '1', shelfAnimation: animation, shelfOpacity: 1, shelfAutohide: false, theme: params.get('theme') === 'light' ? 'Light' : 'Dark', copyOnCapture: true, allowShelfCapture: false, shelfHotkey: 'Ctrl+Shift+5', shelfHotkeyError: null };
  const sizes = [[480, 300], [300, 480], [640, 360], [400, 400], [560, 315]];
  let captures = Array.from({ length: count }, (_, i) => ({ id: String(i + 1), width: sizes[i % sizes.length][0], height: sizes[i % sizes.length][1], createdAt: 1735689600000 - i * 60000, copied: false, source: 'clipora', sourceApp: null, lastSeenAt: 1735689600000 - i * 60000, seenCount: 1 }));
  type Capture = (typeof captures)[number];
  type Item = { capture: Capture; pinned: boolean; addedAt: number };
  let session: Item[] = captures.map(capture => ({ capture, pinned: false, addedAt: capture.createdAt }));
  const hidden = new Set<string>(params.get('animate') === '1' ? captures.map(capture => capture.id) : []);
  if (params.get('animate') === '1') session = [];
  const callbacks = new Map<number, (value: unknown) => void>();
  const listeners = new Map<number, { event: string; handler: number }>();
  let next = 1;
  let resize: { width: unknown; height: unknown } | undefined;
  let monitor = { consent: true, paused: false, running: true };
  let autostart = false;
  let viewerOpen = params.get('viewer') === '1';
  let pending: string | null = null;
  const emit = (event: string, payload: unknown) => { for (const [id, listener] of listeners) if (listener.event === event) callbacks.get(listener.handler)?.({ event, id, payload }); };
  const state = () => {
    const historyMode = settings.shelfStyle === 'ClotheslineFull';
    const items = historyMode ? captures.filter(c => !hidden.has(c.id)).map(capture => ({ capture, pinned: session.some(item => item.capture.id === capture.id && item.pinned), addedAt: capture.createdAt })) : session;
    const maxVisible = historyMode ? 500 : Math.max(1, Math.min(3, settings.shelfMaxVisible));
    const visibleItems = historyMode ? items : [...items.filter(item => item.pinned), ...items.filter(item => !item.pinned)].slice(0, maxVisible);
    return { mode: historyMode ? 'history' : 'session', items, visibleItems, shownIds: visibleItems.map(item => item.capture.id), total: items.length, maxVisible, style: settings.shelfStyle, durationSeconds: settings.shelfDurationSeconds, persistIndefinitely: settings.shelfPersistIndefinitely, opacity: settings.shelfOpacity, animation: settings.shelfAnimation, viewerOpen };
  };
  const refresh = () => emit('shelf-changed', state());
  const push = (capture: Capture) => {
    const pinned = session.find(item => item.capture.id === capture.id)?.pinned ?? false;
    session = [{ capture, pinned, addedAt: capture.createdAt }, ...session.filter(item => item.capture.id !== capture.id)].slice(0, 50);
    hidden.delete(capture.id);
  };
  if (params.get('animate') === '1') {
    const arrivals = Math.max(0, Math.min(count, Number(params.get('arrive') ?? count) || 0));
    const delay = params.get('recording') === '1' ? 4000 : 400;
    captures.slice(0, arrivals).forEach((capture, index) => setTimeout(() => { push(capture); refresh(); }, delay + index * 1000));
  }
  const invoke = async (command: string, args: Args = {}): Promise<unknown> => {
    const id = String(args.id ?? '');
    switch (command) {
      case 'plugin:event|listen': { const listenerId = next++; listeners.set(listenerId, { event: String(args.event), handler: Number(args.handler) }); return listenerId; }
      case 'plugin:event|unlisten': listeners.delete(Number(args.eventId)); return;
      case 'plugin:event|emit': case 'plugin:event|emit_to': emit(String(args.event), args.payload); return;
      case 'plugin:window|close': viewerOpen = false; emit('viewer-state', { open: false }); return;
      case 'shelf_state': return state();
      case 'shelf_resize': resize = { width: args.width, height: args.height }; return;
      case 'get_shelf_settings': return { ...settings };
      case 'set_shelf_setting': { const key = String(args.key) as keyof ShelfSettings; let value: unknown = args.value; try { value = JSON.parse(String(value)); } catch { /* enum string */ } Object.assign(settings, { [key]: value }); if (key === 'theme') emit('theme-changed', value); refresh(); return; }
      case 'list_captures': return captures.map(capture => ({ ...capture }));
      case 'get_monitor_state': return { ...monitor };
      case 'set_monitor_consent': monitor = { ...monitor, consent: Boolean(args.granted), running: Boolean(args.granted) && !monitor.paused }; return;
      case 'set_monitor_paused': monitor = { ...monitor, paused: Boolean(args.paused), running: monitor.consent && !args.paused }; return;
      case 'get_autostart': return autostart;
      case 'set_autostart': autostart = Boolean(args.enabled); return;
      case 'hotkey_error': return null;
      case 'take_pending_open_capture': { const capture = captures.find(c => c.id === pending) ?? null; pending = null; return capture; }
      case 'get_diagnostics': return { version: '0.1.0-alpha.1', commit: 'demo', monitor_running: monitor.running, monitor_consent: monitor.consent, monitor_paused: monitor.paused, last_event: null, last_error: null, diagnostic_logs: [], shelf_items: state().total, shelf_visible: state().visibleItems.length };
      case 'viewer_neighbors': return captures.map(c => c.id);
      case 'open_viewer': viewerOpen = true; emit('viewer-open', { id }); emit('viewer-state', { open: true }); return;
      case 'open_capture_in_main': pending = id; emit('open-capture', null); return;
      case 'delete_capture': captures = captures.filter(c => c.id !== id); session = session.filter(item => item.capture.id !== id); hidden.delete(id); refresh(); emit('capture-saved', null); return;
      case 'shelf_close': if (state().mode === 'history') hidden.add(id); else session = session.filter(item => item.capture.id !== id); refresh(); return;
      case 'shelf_close_all': if (state().mode === 'history') state().visibleItems.forEach(item => hidden.add(item.capture.id)); else session = []; refresh(); return;
      case 'shelf_toggle_pin': { let item = session.find(item => item.capture.id === id); if (!item && state().mode === 'history') { const capture = state().visibleItems.find(entry => entry.capture.id === id)?.capture; if (capture) { push(capture); item = session[0]; } } if (item) item.pinned = !item.pinned; refresh(); return; }
      case 'shelf_show_capture': { const capture = captures.find(c => c.id === id); if (capture) push(capture); refresh(); return; }
      case 'save_capture': return `C:\\Users\\Demo\\Pictures\\Clipora\\${id}.png`;
      case 'copy_capture_to_clipboard': case 'drag_capture': case 'start_capture': case 'finish_selection': case 'cancel_selection': case 'dismiss_preview': case 'open_settings': case 'open_shelf': case 'show_test_thumbnail': case 'shelf_dismiss': return;
      case 'selection_info': return { width: 480, height: 300 };
      case 'preview_capture': return captures[0] ?? null;
      default: throw new Error(`Unknown demo command: ${command}`);
    }
  };
  const runtime = { invoke, transformCallback: (callback: (value: unknown) => void) => { const id = next++; callbacks.set(id, callback); return id; }, convertFileSrc: (path: string) => { const id = Number(path.replace(/^thumb-/, '')); return `/demo-assets/demo-${String(Number.isInteger(id) && id >= 1 && id <= 24 ? id : 1).padStart(2, '0')}.png`; }, metadata: { currentWindow: { label: view }, currentWebview: { label: view, windowLabel: view } } };
  Object.assign(window, { __TAURI_INTERNALS__: runtime, __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: (_event: string, id: number) => listeners.delete(id) } });
  if (view === 'viewer' && !params.has('id')) { const url = new URL(location.href); url.searchParams.set('id', '1'); history.replaceState(null, '', url); }
  return { get resize() { return resize; } };
}
