import { useEffect, useState } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import { CaptureActions } from './CaptureActions';
import { useDragPreview } from './DragPreview';
import { expired, pauseTimer, resumeTimer, type Timer } from './Shelf';
import type { ShelfItem } from './useShelf';

export function CaptureCard({ item, toast, close, pin }: { item: ShelfItem; toast: (message: string) => void; close: (id: string) => Promise<void>; pin: (id: string) => Promise<void> }) {
  const [timer, setTimer] = useState<Timer>(() => ({ elapsed: 0, startedAt: Date.now() }));
  const [closing, setClosing] = useState(false);
  const [menu, setMenu] = useState(false);
  const pause = () => setTimer(t => pauseTimer(t, Date.now()));
  const resume = () => setTimer(t => resumeTimer(t, Date.now()));
  const drag = useDragPreview(item.capture.id, toast, pause, resume);
  useEffect(() => { if (item.pinned || closing) return; const interval = window.setInterval(() => { if (expired(timer, Date.now(), 8000)) setClosing(true); }, 100); return () => window.clearInterval(interval); }, [timer, item.pinned, closing]);
  useEffect(() => { if (!closing) return; const id = window.setTimeout(() => void close(item.capture.id).catch(e => toast(String(e))), 180); return () => window.clearTimeout(id); }, [closing]);
  const actions = { id: item.capture.id, pinned: item.pinned, toast, close, pin };
  return <article className={`shelf-item ${closing ? 'shelf-exit' : ''}`} onPointerEnter={pause} onPointerLeave={() => { if (!drag.dragging.current && !drag.down.current && !menu) resume(); }} onContextMenu={e => { e.preventDefault(); pause(); setMenu(true); }}>
    <img src={convertFileSrc(`thumb-${item.capture.id}`, 'clipora')} alt="Captura" draggable={false} style={drag.lifted ? { transform: 'scale(1.04)', boxShadow: '0 8px 20px #0005', transition: 'transform 180ms, box-shadow 180ms' } : { transition: 'transform 180ms, box-shadow 180ms' }} onPointerDown={drag.onPointerDown} onPointerMove={drag.onPointerMove} onPointerUp={drag.onPointerUp} onPointerCancel={drag.onPointerCancel} onLostPointerCapture={drag.onLostPointerCapture} />
    <div>{item.capture.width} × {item.capture.height} · {new Date(item.addedAt).toLocaleTimeString()} {item.pinned && <span>Fijada</span>}</div>
    <CaptureActions {...actions} />
    {menu && <CaptureActions {...actions} menu onDone={() => { setMenu(false); resume(); }} />}
  </article>;
}
