import { useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { CaptureCard } from './CaptureCard';
import { useShelf } from './useShelf';

export type Timer = { elapsed: number; startedAt: number | null };
export const elapsed = (timer: Timer, now: number) => timer.elapsed + (timer.startedAt === null ? 0 : Math.max(0, now - timer.startedAt));
export const pauseTimer = (timer: Timer, now: number): Timer => ({ elapsed: elapsed(timer, now), startedAt: null });
export const resumeTimer = (timer: Timer, now: number): Timer => timer.startedAt === null ? { ...timer, startedAt: now } : timer;
export const expired = (timer: Timer, now: number, duration: number) => elapsed(timer, now) >= duration;

type Engine = ReturnType<typeof useShelf>;
export function ClassicShelf({ shelf }: { shelf: Engine }) {
  const items = shelf.expanded ? shelf.items : shelf.visibleItems;
  return <div className="shelf-list">{items.map(item => <div key={`${item.capture.id}-${item.addedAt}`} className="shelf-entry"><CaptureCard item={item} toast={shelf.setMessage} close={shelf.closeCapture} pin={shelf.togglePin} /></div>)}</div>;
}
export function ListShelf(_props: { shelf: Engine }) { return <div className="shelf-list" />; }
export function ClotheslineShelf(_props: { shelf: Engine }) { return <div className="shelf-list" />; }
export function Shelf() {
  const shelf = useShelf();
  const items = shelf.expanded ? shelf.items : shelf.visibleItems;
  useEffect(() => { void invoke('shelf_resize', { width: 260, height: Math.min(640, Math.max(160, items.length * 164 + (shelf.total > 1 ? 32 : 0))) }).catch(e => shelf.setMessage(String(e))); }, [items.length, shelf.total]);
  useEffect(() => { if (!shelf.message) return; const id = window.setTimeout(() => shelf.setMessage(''), 3000); return () => window.clearTimeout(id); }, [shelf.message]);
  return <main className={`shelf ${shelf.total > 1 ? 'shelf-has-footer' : ''}`}>{shelf.style === 'List' ? <ListShelf shelf={shelf} /> : shelf.style === 'Clothesline' ? <ClotheslineShelf shelf={shelf} /> : <ClassicShelf shelf={shelf} />}{shelf.total > 1 && <div className="shelf-footer"><button onClick={() => shelf.setExpanded(!shelf.expanded)}>{shelf.expanded ? 'Ocultar' : `(+${Math.max(0, shelf.total - 1)} más)`}</button><button onClick={() => void shelf.closeAll()}>Cerrar todo</button></div>}{shelf.message && <div className="shelf-toast" role="status">{shelf.message}</div>}</main>;
}
