import { useCallback, useEffect, useRef, useState, type PointerEvent } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { convertFileSrc } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { listen } from '@tauri-apps/api/event';
import { ArrowDownToLine, Check, Clock3, Copy, Image as ImageIcon, Moon, MousePointer2, Settings2, Sun, X } from 'lucide-react';
import { useTheme } from './useTheme';
import { useShelfSettings } from '../shelfSettings';
import { selectionFromDrag, type Point } from '../selection';
import { Button } from './Button';
import { MonitorPanel } from './MonitorPanel';
import { Shelf } from './Shelf';
import { EllipsisButton } from './EllipsisButton';
import { SettingsWindow } from './SettingsWindow';
import { Viewer } from './Viewer';
import { capturePointer, releasePointer } from './pointerCapture';

type Capture = { id: string; width: number; height: number; createdAt: number; copied: boolean };
type View = 'main' | 'selector' | 'preview' | 'shelf' | 'settings' | 'viewer';
type CopyState = { status: 'copying' } | { status: 'copied' } | { status: 'error'; message: string };
const unavailable = (error: unknown) => error instanceof Error ? error.message : String(error);

async function currentView(): Promise<View> {
  const query = new URLSearchParams(location.search).get('view');
  if (query === 'selector' || query === 'preview' || query === 'shelf' || query === 'settings' || query === 'viewer') return query;
  try {
    const label = getCurrentWindow().label;
    if (label === 'selector' || label === 'preview' || label === 'shelf' || label === 'settings' || label === 'viewer') return label;
  } catch { /* Browser preview falls back to the primary view. */ }
  return 'main';
}

export default function App() {
  const [view, setView] = useState<View>(() => {
    const query = new URLSearchParams(location.search).get('view');
    return query === 'selector' || query === 'preview' || query === 'shelf' || query === 'settings' || query === 'viewer' ? query : 'main';
  });
  const [captures, setCaptures] = useState<Capture[]>([]);
  const [featured, setFeatured] = useState<Capture | null>(null);
  const [expandedDetails, setExpandedDetails] = useState(false);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [snapshotSize, setSnapshotSize] = useState({ width: 0, height: 0 });
  const sizeRef = useRef(snapshotSize);
  const [hotkeyError, setHotkeyError] = useState<string | null>(null);
  const [copies, setCopies] = useState<Record<string, CopyState>>({});
  const [drag, setDrag] = useState<{ start: Point; end: Point } | null>(null);
  const [keyboardSelection, setKeyboardSelection] = useState<{ x: number; y: number; width: number; height: number } | null>(null);
  const startRef = useRef<Point | null>(null);
  const keyboardRectRef = useRef<{ x: number; y: number; width: number; height: number } | null>(null);
  const canvasRef = useRef<HTMLDivElement>(null);
  const appearance = useTheme(view === 'main');
  const setTheme = useShelfSettings(state => state.setField);

  const refresh = useCallback(async () => {
    try { setCaptures(await invoke<Capture[]>('list_captures')); setError(''); }
    catch (e) { setError(`Historial no disponible: ${unavailable(e)}`); }
  }, []);

  useEffect(() => { void currentView().then(setView); }, []);
  useEffect(() => {
    if (view !== 'main') return;
    void refresh();
    void invoke<string | null>('hotkey_error').then(setHotkeyError).catch((e) => setHotkeyError(unavailable(e)));
    const openPending = () => { void invoke<Capture | null>('take_pending_open_capture').then(capture => { if (capture) { setFeatured(capture); void refresh(); } }).catch(e => setError(unavailable(e))); };
    const openRegistration = listen('open-capture', openPending);
    void openRegistration.then(openPending).catch(e => setError(unavailable(e)));
    const registrations = [
      listen('capture-saved', () => { void refresh(); }),
      listen('capture-ingested', () => { void refresh(); }),
      openRegistration,
      listen<string>('capture-error', ({ payload }) => setError(payload)),
    ];
    return () => { for (const registration of registrations) void registration.then((stop) => stop(), () => {}); };
  }, [view, refresh]);

  const report = (action: () => Promise<void>) => {
    setBusy(true); setError('');
    void action().catch((e) => setError(unavailable(e))).finally(() => setBusy(false));
  };
  const startCapture = () => report(async () => { await invoke('start_capture'); });
  // Copy feedback lives on the card that was clicked, so the result is visible where the user acted.
  const copyCapture = async (id: string) => {
    setCopies(state => ({ ...state, [id]: { status: 'copying' } }));
    try {
      await invoke('copy_capture_to_clipboard', { id });
      setCopies(state => ({ ...state, [id]: { status: 'copied' } }));
    } catch (e) {
      setCopies(state => ({ ...state, [id]: { status: 'error', message: `No se pudo copiar: ${unavailable(e)}` } }));
    }
  };

  useEffect(() => {
    if (view !== 'selector') return;
    let cancelled = false;
    const cancel = () => { void invoke('cancel_selection').catch((e) => setError(unavailable(e))); };
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') { cancel(); return; }
      if (!['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Enter'].includes(event.key)) return;
      event.preventDefault();
      const snapshotSize = sizeRef.current;
      if (!snapshotSize.width || !snapshotSize.height) return;
      const current = keyboardRectRef.current;
      if (event.key === 'Enter') {
        if (current?.width && current.height) report(async () => { await invoke('finish_selection', { selection: current }); });
        return;
      }
      const step = event.shiftKey ? 10 : 1;
      const rect = current ?? { x: Math.floor(snapshotSize.width / 2), y: Math.floor(snapshotSize.height / 2), width: 1, height: 1 };
      let next = event.key === 'ArrowLeft' ? (event.shiftKey ? { ...rect, x: Math.max(0, rect.x - step), width: Math.min(snapshotSize.width, rect.width + step) } : { ...rect, x: Math.max(0, rect.x - step) })
        : event.key === 'ArrowRight' ? (event.shiftKey ? { ...rect, width: Math.min(snapshotSize.width - rect.x, rect.width + step) } : { ...rect, x: Math.min(snapshotSize.width - rect.width, rect.x + step) })
          : event.key === 'ArrowUp' ? (event.shiftKey ? { ...rect, y: Math.max(0, rect.y - step), height: Math.min(snapshotSize.height, rect.height + step) } : { ...rect, y: Math.max(0, rect.y - step) })
            : (event.shiftKey ? { ...rect, height: Math.min(snapshotSize.height - rect.y, rect.height + step) } : { ...rect, y: Math.min(snapshotSize.height - rect.height, rect.y + step) });
      next = { ...next, width: Math.min(next.width, snapshotSize.width - next.x), height: Math.min(next.height, snapshotSize.height - next.y) };
      keyboardRectRef.current = next;
      setKeyboardSelection(next);
    };
    window.addEventListener('keydown', onKey);
    void invoke<{ width: number; height: number }>('selection_info').then((size) => { if (!cancelled) { sizeRef.current = size; setSnapshotSize(size); setKeyboardSelection(null); } }).catch((e) => setError(unavailable(e)));
    return () => { cancelled = true; window.removeEventListener('keydown', onKey); };
  }, [view]);

  const pointAt = (event: PointerEvent): Point => {
    const rect = canvasRef.current!.getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  };
  const endSelection = (event: PointerEvent) => {
    if (!startRef.current || !canvasRef.current) return;
    const rect = canvasRef.current.getBoundingClientRect();
    const scaleX = snapshotSize.width / rect.width;
    const scaleY = snapshotSize.height / rect.height;
    // Overlay scale can differ by axis when the viewport is resized; use physical-axis scales.
    const finalPoint = pointAt(event);
    const start = { x: startRef.current.x * scaleX, y: startRef.current.y * scaleY };
    const end = { x: finalPoint.x * scaleX, y: finalPoint.y * scaleY };
    const selection = selectionFromDrag(start, end, 1, snapshotSize.width, snapshotSize.height);
    setDrag(null); startRef.current = null;
    if (!selection.width || !selection.height) return;
    report(async () => { await invoke('finish_selection', { selection }); });
  };

  const getPreview = (capture: Capture) => convertFileSrc(`thumb-${capture.id}`, 'clipora');
  const time = (ms: number) => new Intl.DateTimeFormat(undefined, { hour: 'numeric', minute: '2-digit' }).format(new Date(ms));

  if (view === 'selector') return <main className="selector" aria-label="Screen selection">
    <img className="snapshot" src={convertFileSrc('snapshot', 'clipora')} alt="Frozen desktop snapshot" draggable={false} />
    <div ref={canvasRef} className="selection-canvas" role="application" aria-label="Selection canvas. Use arrow keys to move, Shift and arrows to resize, Enter to confirm, or Escape to cancel." onPointerDown={(event) => { setKeyboardSelection(null); capturePointer(event.currentTarget, event.pointerId); const p = pointAt(event); startRef.current = p; setDrag({ start: p, end: p }); }} onPointerMove={(event) => { if (startRef.current) setDrag({ start: startRef.current, end: pointAt(event) }); }} onPointerUp={endSelection} onLostPointerCapture={() => { startRef.current = null; setDrag(null); }}>
      {drag && <div className="selection-box" style={{ left: Math.min(drag.start.x, drag.end.x), top: Math.min(drag.start.y, drag.end.y), width: Math.abs(drag.end.x - drag.start.x), height: Math.abs(drag.end.y - drag.start.y) }} />}
      {!drag && keyboardSelection && <div className="selection-box" style={{ left: keyboardSelection.x * (canvasRef.current?.clientWidth ?? 0) / snapshotSize.width, top: keyboardSelection.y * (canvasRef.current?.clientHeight ?? 0) / snapshotSize.height, width: keyboardSelection.width * (canvasRef.current?.clientWidth ?? 0) / snapshotSize.width, height: keyboardSelection.height * (canvasRef.current?.clientHeight ?? 0) / snapshotSize.height }} />}
    </div>
    <div className="selector-hint"><MousePointer2 size={15} /> Arrastra o usa flechas · Shift + flechas redimensiona · Enter confirma · Esc cancela</div>
    {error && <div className="toast" role="alert">{error}</div>}
  </main>;

  if (view === 'preview') return <Preview onError={setError} />;
  if (view === 'shelf') return <Shelf />;
  if (view === 'settings') return <SettingsWindow />;
  if (view === 'viewer') return <Viewer />;

  return <main className="app-shell" data-theme={appearance}>
    <header className="topbar"><a className="brand" href="#history" aria-label="Clipora home"><span className="brand-mark" aria-hidden="true" />Clipora</a><div className="top-actions"><Button aria-label={`Cambiar a ${appearance === 'dark' ? 'claro' : 'oscuro'} apariencia`} onClick={() => { void setTheme('theme', appearance === 'dark' ? 'Light' : 'Dark').catch(e => setError(unavailable(e))); }}>{appearance === 'dark' ? <Sun size={17} /> : <Moon size={17} />}</Button><Button onClick={() => report(async () => { await invoke('open_settings'); })}><Settings2 size={16} /> Configuración</Button><Button aria-label="Iniciar captura" variant="primary" onClick={startCapture} disabled={busy}><MousePointer2 size={16} /> Capturar</Button></div></header>
    <section className="content" id="history"><div className="page-heading"><div><p className="eyebrow">TU BIBLIOTECA</p><h1>Capturas recientes</h1><p className="subheading">Privadas, almacenadas en este dispositivo.</p></div><span className="count">{captures.length} {captures.length === 1 ? 'captura' : 'capturas'}</span></div>
      <MonitorPanel onError={setError} />
      {hotkeyError && <div className="error-banner" role="status">{hotkeyError}</div>}
      {error && <div className="error-banner" role="alert">{error}</div>}
      {!captures.length ? <div className="empty-state"><span className="empty-icon"><ImageIcon size={25} /></span><h2>Sin capturas aún</h2><p>Tus capturas guardadas aparecerán aquí.</p><Button variant="primary" onClick={startCapture} disabled={busy}><MousePointer2 size={16} /> Capturar</Button></div> : <div className="capture-grid" role="list" aria-label="Historial de capturas">{captures.map((capture) => <article key={capture.id} className={`capture-card ${featured?.id === capture.id ? 'selected' : ''}`} role="listitem" tabIndex={0} onClick={() => setFeatured(capture)} onKeyDown={(e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); setFeatured(capture); } }}><img className="capture-thumb" src={getPreview(capture)} alt={`Captura, ${capture.width} por ${capture.height} píxeles`} loading="lazy" /><div className="capture-meta"><div><strong>{capture.width} × {capture.height}</strong><span><Clock3 size={13} /> {time(capture.createdAt)}</span></div>{capture.copied || copies[capture.id]?.status === 'copied' ? <span className="copied"><Check size={13} /> Copiado</span> : <Button variant="primary" onClick={(e) => { e.stopPropagation(); void copyCapture(capture.id); }} disabled={copies[capture.id]?.status === 'copying'}>{copies[capture.id]?.status === 'copying' ? 'Copiando…' : <><Copy size={13} /> Copiar</>}</Button>}{copies[capture.id]?.status === 'error' && <span className="copy-error" role="alert">{(copies[capture.id] as Extract<CopyState, { status: 'error' }>).message}</span>}</div></article>)}</div>}
      {featured && <section className={expandedDetails ? "detail-panel expanded" : "detail-panel"} aria-label="Captura seleccionada"><div className="detail-heading"><div><p className="eyebrow">DETALLES DE CAPTURA</p><h2>{featured.width} × {featured.height}</h2></div><div className="detail-actions"><EllipsisButton captureId={featured.id} /><Button aria-pressed={expandedDetails} onClick={() => setExpandedDetails(expanded => !expanded)}>Ampliar</Button><Button aria-label="Cerrar detalles" onClick={() => setFeatured(null)}><X size={17} /></Button></div></div><img src={convertFileSrc(featured.id, 'clipora')} alt="Captura completa" /><span className="muted">{featured.copied ? 'Copiado al portapapeles' : 'No copiado'}</span><Button onClick={() => report(async () => { await invoke('shelf_show_capture', { id: featured.id }); })} disabled={busy}>Mostrar en bandeja</Button></section>}
    </section>
  </main>;
}

function Preview({ onError }: { onError: (message: string) => void }) {
  const [capture, setCapture] = useState<Capture | null>(null);
  const [status, setStatus] = useState('Cargando captura…');
  const down = useRef<{ x: number; y: number } | null>(null);
  const dragging = useRef(false);
  useEffect(() => { void invoke<Capture>('preview_capture').then((capture) => { setCapture(capture); setStatus('Listo para arrastrar'); }).catch((e) => setStatus(unavailable(e))); }, []);
  const dragCapture = async () => {
    if (!capture || dragging.current) return;
    dragging.current = true;
    setStatus('Iniciando arrastre nativo…');
    try { await invoke('drag_capture', { id: capture.id }); setStatus('Arrastre completado'); }
    catch (e) { setStatus(`El arrastre no se completó: ${unavailable(e)}`); }
    finally { dragging.current = false; }
  };
  useEffect(() => { const onKey = (e: KeyboardEvent) => { if (e.key === 'Escape') void invoke('dismiss_preview').catch((err) => onError(unavailable(err))); }; window.addEventListener('keydown', onKey); return () => window.removeEventListener('keydown', onKey); }, [onError]);
  return <main className="preview-window"><div className="preview-title"><span className="brand-mark" /> <strong>Captura de Clipora</strong><Button aria-label="Cerrar vista previa" onClick={() => { void invoke('dismiss_preview').catch((e) => onError(unavailable(e))); }}><X size={17} /></Button></div>{capture ? <><img className="preview-image" src={convertFileSrc(`thumb-${capture.id}`, 'clipora')} alt={`Vista previa de captura, ${capture.width} por ${capture.height} píxeles`} draggable={false} onPointerDown={(e) => { if (e.button === 0) { capturePointer(e.currentTarget, e.pointerId); down.current = { x: e.clientX, y: e.clientY }; } }} onPointerMove={(e) => { const start = down.current; if (start && (e.buttons & 1) && Math.hypot(e.clientX - start.x, e.clientY - start.y) >= 6) { down.current = null; releasePointer(e.currentTarget, e.pointerId); void dragCapture(); } }} onLostPointerCapture={() => { down.current = null; }} /><div className="preview-actions"><span><ArrowDownToLine size={16} /> Arrastra imagen a la app</span><span><Copy size={14} /> {capture.copied ? 'Copiado' : 'No copiado'}</span></div><p role="status" className="muted">{status} · Arrastra desde la imagen manteniendo presionado el botón del ratón.</p></> : <p role="status" className="muted">{status}</p>}</main>;
}
