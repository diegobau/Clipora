import { useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { CaptureCard } from './CaptureCard';
import { ListShelf } from './ListShelf';
import { ClotheslineShelf } from './ClotheslineShelf';
import { useShelf } from './useShelf';
import { HISTORY_ROW_HEIGHT, pauseWindowTimer, remainingWindowMs, startWindowTimer, type WindowTimer } from './historyView';

export type Timer = { elapsed: number; startedAt: number | null };
export const elapsed = (timer: Timer, now: number) => timer.elapsed + (timer.startedAt === null ? 0 : Math.max(0, now - timer.startedAt));
export const pauseTimer = (timer: Timer, now: number): Timer => ({ elapsed: elapsed(timer, now), startedAt: null });
export const resumeTimer = (timer: Timer, now: number): Timer => timer.startedAt === null ? { ...timer, startedAt: now } : timer;
export const expired = (timer: Timer, now: number, duration: number) => elapsed(timer, now) >= duration;

type Engine = ReturnType<typeof useShelf>;
export function ClassicShelf({ shelf }: { shelf: Engine }) {
  const items = shelf.expanded ? shelf.items : shelf.visibleItems;
  return <div className="shelf-list">{items.map(item => <CaptureCard item={item} viewerOpen={shelf.viewerOpen} confirming={shelf.deleteId !== null} remove={shelf.setDeleteId} toast={shelf.setMessage} close={shelf.closeCapture} pin={shelf.togglePin} durationSeconds={shelf.durationSeconds} persistIndefinitely={shelf.persistIndefinitely} variant="classic" key={`${item.capture.id}-${item.addedAt}`} />)}</div>;
}
export function Shelf() {
  const shelf = useShelf();
  const items = shelf.expanded ? shelf.items : shelf.visibleItems;
  const history = shelf.mode === 'history';
  // Window-level dismissal for the full-width history view: one timeout, paused while hovered, held, or scrolling.
  const dismissable = history && !shelf.persistIndefinitely;
  const durationMs = (shelf.durationSeconds ?? 8) * 1000;
  // The timer lives in a ref and is paused/resumed synchronously, so input handlers never depend on a re-render.
  const holds = useRef({ hover: false, held: false, scroll: false, inertia: false, viewer: false, dialog: false });
  const timer = useRef<WindowTimer>(startWindowTimer(Date.now()));
  const scrollEnd = useRef<number | undefined>(undefined);
  const lastMovement = useRef(Date.now());
  const pointer = useRef<{ x: number; y: number } | null>(null);
  const hold = (key: keyof typeof holds.current, on: boolean) => {
    if (on && !Object.values(holds.current).some(Boolean)) lastMovement.current = Date.now();
    holds.current = { ...holds.current, [key]: on };
    const active = Object.values(holds.current).some(Boolean);
    timer.current = active ? { elapsedMs: 0, runningSince: null } : startWindowTimer(Date.now());
  };
  useEffect(() => {
    timer.current = startWindowTimer(Date.now());
    if (Object.values(holds.current).some(Boolean)) timer.current = pauseWindowTimer(timer.current, Date.now());
  }, [dismissable, durationMs]);
  useEffect(() => {
    if (!dismissable) return;
    const id = window.setInterval(() => {
      const now = Date.now();
      const { hover, held, scroll, inertia, viewer, dialog } = holds.current;
      if ((hover || held || scroll || inertia) && now - lastMovement.current >= 10000) {
        holds.current = { hover: false, held: false, scroll: false, inertia: false, viewer, dialog };
        timer.current = viewer || dialog ? { elapsedMs: 0, runningSince: null } : startWindowTimer(now);
      }
      if (Object.values(holds.current).some(Boolean) || remainingWindowMs(timer.current, now, durationMs) > 0) return;
      window.clearInterval(id);
      void invoke('shelf_dismiss').catch(e => shelf.setMessage(String(e)));
    }, 250);
    return () => window.clearInterval(id);
  }, [dismissable, durationMs]);
  useEffect(() => { hold('viewer', shelf.viewerOpen); }, [shelf.viewerOpen]);
  useEffect(() => { hold('dialog', shelf.deleteId !== null); }, [shelf.deleteId]);
  useEffect(() => {
    const release = () => hold('held', false);
    const events = ['pointerup', 'pointercancel', 'blur', 'dragend', 'lostpointercapture'] as const;
    events.forEach(event => window.addEventListener(event, release));
    return () => { events.forEach(event => window.removeEventListener(event, release)); window.clearTimeout(scrollEnd.current); };
  }, []);
  useEffect(() => {
    if (!history) return;
    const onKey = (event: KeyboardEvent) => { if (event.key === 'Escape') void invoke('shelf_dismiss').catch(e => shelf.setMessage(String(e))); };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [history]);
  const confirmDelete = async () => {
    if (shelf.deleteId === null) return;
    try { await invoke('delete_capture', { id: shelf.deleteId }); shelf.setDeleteId(null); }
    catch (error) { shelf.setMessage(`No se pudo eliminar: ${String(error)}`); }
  };
  const onWheel = () => {
    hold('scroll', true);
    window.clearTimeout(scrollEnd.current);
    scrollEnd.current = window.setTimeout(() => hold('scroll', false), 600);
  };
  // The full-width rope is always one row tall (rope + card + margin, plus the footer when there are several items); Rust sizes it the same way.
  useEffect(() => { const footer = shelf.total > 1 ? 32 : 0; const size = shelf.style === 'ClotheslineFull' ? { width: 260, height: HISTORY_ROW_HEIGHT + 10 + footer } : { width: 260, height: Math.min(640, Math.max(160, items.length * (shelf.style === 'List' ? 52 : 184) + 10 + footer)) }; void invoke('shelf_resize', size).catch(e => shelf.setMessage(String(e))); }, [items.length, shelf.total, shelf.style]);
  useEffect(() => { if (!shelf.message) return; const id = window.setTimeout(() => shelf.setMessage(''), 3000); return () => window.clearTimeout(id); }, [shelf.message]);
  return <main className={`shelf ${shelf.total > 1 || history ? 'shelf-has-footer' : ''}`} style={{ opacity: shelf.opacity ?? 1 }} data-animation={shelf.animation ?? 'Full'} onPointerOver={() => hold('hover', true)} onPointerOut={e => { if (!e.currentTarget.contains(e.relatedTarget as Node | null)) hold('hover', false); }} onPointerLeave={() => { hold('hover', false); hold('held', false); }} onPointerMove={e => { if (!pointer.current || pointer.current.x !== e.clientX || pointer.current.y !== e.clientY) { pointer.current = { x: e.clientX, y: e.clientY }; lastMovement.current = Date.now(); } }} onPointerDown={() => { lastMovement.current = Date.now(); hold('held', true); }} onWheel={onWheel}>{shelf.style === 'List' ? <ListShelf shelf={shelf} /> : shelf.style === 'Clothesline' || shelf.style === 'ClotheslineFull' ? <ClotheslineShelf shelf={shelf} onInertiaChange={active => hold('inertia', active)} /> : <ClassicShelf shelf={shelf} />}{shelf.mode === 'history' ? <button className="shelf-dismiss" onClick={() => { void invoke('shelf_dismiss').catch(e => shelf.setMessage(String(e))); }}>✕ Cerrar</button> : shelf.total > 1 && <div className="shelf-footer">{(shelf.expanded || shelf.total > shelf.visibleItems.length) && <button onClick={() => shelf.setExpanded(!shelf.expanded)}>{shelf.expanded ? 'Ocultar' : `(+${Math.max(0, shelf.total - shelf.visibleItems.length)} más)`}</button>}<button onClick={() => void shelf.closeAll()}>Cerrar todo</button></div>}{shelf.deleteId !== null && <div className="shelf-dialog" role="dialog" aria-modal="true" aria-labelledby="shelf-delete-title"><p id="shelf-delete-title">¿Eliminar esta captura de forma permanente?</p><p>Se eliminará del historial y se intentará borrar el archivo original y su miniatura del almacenamiento de Clipora. Las copias guardadas no se eliminan.</p><button onClick={() => void confirmDelete()}>Eliminar</button><button onClick={() => shelf.setDeleteId(null)}>Cancelar</button></div>}{shelf.message && <div className="shelf-toast" role="status">{shelf.message}</div>}</main>;
}
