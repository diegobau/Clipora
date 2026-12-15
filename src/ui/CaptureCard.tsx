import { useEffect, useState } from 'react';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { CaptureActions } from './CaptureActions';
import { useDragPreview } from './DragPreview';
import { expired, pauseTimer, resumeTimer, type Timer } from './Shelf';
import type { ShelfItem } from './useShelf';

type ItemVariant = 'classic' | 'list' | 'clothesline';

export function CaptureCard({ item, toast, close, pin, variant, index = 0, durationSeconds = 8, persistIndefinitely = false, timed = true, viewerOpen = false, confirming = false, remove = () => {} }: { item: ShelfItem; toast: (message: string) => void; close: (id: string) => Promise<void>; pin: (id: string) => Promise<void>; variant: ItemVariant; index?: number; durationSeconds?: number; persistIndefinitely?: boolean; timed?: boolean; viewerOpen?: boolean; confirming?: boolean; remove?: (id: string) => void }) {
  const [timer, setTimer] = useState<Timer>(() => ({ elapsed: 0, startedAt: Date.now() }));
  const [closing, setClosing] = useState(false);
  const [menu, setMenu] = useState(false);
  const pause = () => setTimer(t => pauseTimer(t, Date.now()));
  const resume = () => { if (!confirming) setTimer(t => resumeTimer(t, Date.now())); };
  const openViewer = () => { void invoke('open_viewer', { id: item.capture.id }).catch(error => toast(`No se pudo abrir el visor: ${String(error)}`)); };
  const drag = useDragPreview(item.capture.id, toast, pause, resume, viewerOpen ? openViewer : undefined);
  useEffect(() => { if (confirming) pause(); else resume(); }, [confirming]);
  useEffect(() => { if (!timed || item.pinned || closing || persistIndefinitely || confirming) return; const interval = window.setInterval(() => { if (expired(timer, Date.now(), durationSeconds * 1000)) setClosing(true); }, 100); return () => window.clearInterval(interval); }, [timer, item.pinned, closing, durationSeconds, persistIndefinitely, timed, confirming]);
  useEffect(() => { if (!closing) return; const id = window.setTimeout(() => void close(item.capture.id).catch(e => toast(String(e))), 180); return () => window.clearTimeout(id); }, [closing]);
  const actions = { id: item.capture.id, pinned: item.pinned, toast, close, pin, remove };
  const baseStyle = {
    classic: { width: 260, height: 180, borderRadius: 12, padding: '12px 16px' },
    list: { width: 260, height: 48, borderRadius: 8, padding: '8px' },
    clothesline: { width: 220, height: 160, borderRadius: 12, padding: '9px 9px 24px' },
  }[variant];
  const shadow = {
    classic: '0 3px 12px #0007',
    list: '0 2px 8px #0005',
    clothesline: '0 3px 12px #0007',
  }[variant];
  const rotateDeg = variant === 'clothesline' ? (index % 2 ? 1 : -1) : 0;
  const timeStr = item.pinned && variant !== 'list' ? '' : ` · ${new Date(item.addedAt).toLocaleTimeString()}`;
  const metaStr = variant !== 'clothesline' ? `${item.capture.width} × ${item.capture.height}${timeStr}` : `${item.capture.width} × ${item.capture.height}`;
  return <article className={`shelf-item ${closing ? 'shelf-exit' : ''} shelf-item-${variant}`} style={{ ...baseStyle, boxShadow: shadow, transition: 'transform 180ms ease, box-shadow 180ms ease', transform: rotateDeg !== 0 ? `rotate(${rotateDeg}deg)` : 'none' }} onDoubleClick={e => { if ((e.target as HTMLElement).closest('button')) return; openViewer(); }} onPointerEnter={pause} onPointerLeave={() => { if (!drag.dragging.current && !drag.down.current && !menu) resume(); }} onContextMenu={e => { e.preventDefault(); pause(); setMenu(true); }}>
    <img src={convertFileSrc(`thumb-${item.capture.id}`, 'clipora')} alt="Captura" draggable={false} style={{ ...(variant === 'clothesline' ? { width: '100%', height: '100%', objectFit: 'contain' as const } : {}), borderRadius: variant === 'clothesline' ? 0 : 8, transform: drag.lifted ? 'translateY(-7px) scale(1.04)' : undefined, boxShadow: drag.lifted ? '0 12px 24px #0007' : undefined, transition: 'transform 180ms ease, box-shadow 180ms ease' }} onPointerDown={drag.onPointerDown} onPointerMove={drag.onPointerMove} onPointerUp={drag.onPointerUp} onPointerCancel={drag.onPointerCancel} onLostPointerCapture={drag.onLostPointerCapture} />
    {variant === 'clothesline' && <span className="clothesline-clip" aria-hidden="true" />}
    <div className="shelf-meta">{metaStr}{item.pinned && <span>Fijada</span>}</div>
    <CaptureActions {...actions} />
    {menu && <CaptureActions {...actions} menu onDone={() => { setMenu(false); resume(); }} />}
  </article>;
}
