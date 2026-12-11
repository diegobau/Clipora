import { useEffect, useRef, useState } from 'react';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

type Timer = { elapsed: number; startedAt: number | null };
export const elapsed = (timer: Timer, now: number) => timer.elapsed + (timer.startedAt === null ? 0 : Math.max(0, now - timer.startedAt));
export const pauseTimer = (timer: Timer, now: number): Timer => ({ elapsed: elapsed(timer, now), startedAt: null });
export const resumeTimer = (timer: Timer, now: number): Timer => timer.startedAt === null ? { ...timer, startedAt: now } : timer;
export const expired = (timer: Timer, now: number, duration: number) => elapsed(timer, now) >= duration;

type Item = { capture: { id: string; width: number; height: number }; pinned: boolean; addedAt: number };
type ShelfState = { items: Item[]; visibleItems: Item[]; total: number; maxVisible: number };
const autoDismissSeconds = 8;

function Thumbnail({ item, toast }: { item: Item; toast: (message: string) => void }) {
  const [timer, setTimer] = useState<Timer>(() => ({ elapsed: 0, startedAt: Date.now() }));
  const [closing, setClosing] = useState(false);
  const [menu, setMenu] = useState(false);
  const down = useRef<{ x: number; y: number } | null>(null);
  const dragging = useRef(false);
  const command = (name: string) => { void invoke(name, { id: item.capture.id }).catch(e => toast(String(e))); };
  useEffect(() => {
    if (item.pinned || closing) return;
    const interval = window.setInterval(() => { if (expired(timer, Date.now(), autoDismissSeconds * 1000)) setClosing(true); }, 100);
    return () => window.clearInterval(interval);
  }, [timer, item.pinned, closing]);
  useEffect(() => { if (!closing) return; const id = window.setTimeout(() => command('shelf_close'), 180); return () => window.clearTimeout(id); }, [closing]);
  const pause = () => setTimer(t => pauseTimer(t, Date.now()));
  const resume = () => setTimer(t => resumeTimer(t, Date.now()));
  const action = async (name: string, success: string) => {
    try { const result = await invoke<string | undefined>(name, { id: item.capture.id }); toast(result ? `${success}: ${result}` : success); }
    catch (error) { toast(`No se pudo completar: ${String(error)}`); }
  };
  const startDrag = async () => {
    dragging.current = true; pause(); toast('Arrastre nativo iniciado');
    try { await invoke('drag_capture', { id: item.capture.id }); toast('Arrastre completado'); }
    catch (error) { toast(String(error).includes('Drag cancelled') ? 'Arrastre cancelado' : `No se pudo arrastrar: ${String(error)}`); }
    finally { dragging.current = false; resume(); }
  };
  const copy = () => void action('copy_capture_to_clipboard', 'Copiado al portapapeles');
  const open = () => void action('open_capture_in_main', 'Abierto en detalles de la biblioteca');
  return <article className={`shelf-item ${closing ? 'shelf-exit' : ''}`} onPointerEnter={pause} onPointerLeave={() => { if (!dragging.current && !down.current && !menu) resume(); }} onContextMenu={e => { e.preventDefault(); pause(); setMenu(true); }}>
    <img src={convertFileSrc(`thumb-${item.capture.id}`, 'clipora')} alt="Captura" draggable={false} onPointerDown={e => { if (e.button !== 0 || dragging.current) return; pause(); e.currentTarget.setPointerCapture(e.pointerId); down.current = { x: e.clientX, y: e.clientY }; }} onPointerMove={e => { const start = down.current; if (start && (e.buttons & 1) && Math.hypot(e.clientX - start.x, e.clientY - start.y) >= 4) { down.current = null; e.currentTarget.releasePointerCapture(e.pointerId); void startDrag(); } }} onPointerUp={() => { down.current = null; if (!dragging.current) resume(); }} onLostPointerCapture={() => { down.current = null; }} />
    <div className="shelf-actions"><button onClick={copy}>Copiar</button><button onClick={open}>Abrir detalles</button><button onClick={() => void action('save_capture', 'Guardado')}>Guardar</button><button onClick={() => command('shelf_toggle_pin')}>{item.pinned ? 'Desfijar' : 'Fijar'}</button><button aria-label="Cerrar" onClick={() => command('shelf_close')}>×</button></div>
    {menu && <div className="shelf-menu">{['Copiar', 'Abrir', 'Eliminar de la biblioteca', item.pinned ? 'Desfijar' : 'Fijar', 'Cerrar'].map(label => <button key={label} onClick={() => { setMenu(false); resume(); if (label === 'Eliminar de la biblioteca') void action('delete_capture', 'Eliminado de la biblioteca'); else if (label === 'Cerrar') command('shelf_close'); else if (label === 'Fijar' || label === 'Desfijar') command('shelf_toggle_pin'); else if (label === 'Abrir') open(); else copy(); }}>{label}</button>)}</div>}
  </article>;
}

export function Shelf() {
  const [state, setState] = useState<ShelfState>({ items: [], visibleItems: [], total: 0, maxVisible: 3 });
  const [expanded, setExpanded] = useState(false);
  const [message, setMessage] = useState('');
  useEffect(() => {
    let active = true;
    const registration = listen<ShelfState>('shelf-changed', e => { if (active) setState(e.payload); });
    void registration.then(() => invoke<ShelfState>('shelf_state')).then(value => { if (active) setState(value); }).catch(e => setMessage(String(e)));
    return () => { active = false; void registration.then(stop => stop(), () => {}); };
  }, []);
  const items = expanded ? state.items : state.visibleItems;
  useEffect(() => { void invoke('shelf_resize', { width: 260, height: Math.min(640, Math.max(160, items.length * 164 + (state.total > 1 ? 32 : 0))) }).catch(e => setMessage(String(e))); }, [items.length, state.total]);
  useEffect(() => { if (!message) return; const id = window.setTimeout(() => setMessage(''), 3000); return () => window.clearTimeout(id); }, [message]);
  return <main className={`shelf ${state.total > 1 ? 'shelf-has-footer' : ''}`}><div className="shelf-list">{items.map(item => <div key={`${item.capture.id}-${item.addedAt}`} className="shelf-entry"><Thumbnail item={item} toast={setMessage} /></div>)}</div>{state.total > 1 && <div className="shelf-footer"><button onClick={() => setExpanded(!expanded)}>{expanded ? 'Ocultar' : `(+${Math.max(0, state.total - 1)} más)`}</button><button onClick={() => { void invoke('shelf_close_all').catch(e => setMessage(String(e))); }}>Cerrar todo</button></div>}{message && <div className="shelf-toast" role="status">{message}</div>}</main>;
}
