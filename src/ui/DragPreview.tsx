import { useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { PointerEvent } from 'react';
import { capturePointer, releasePointer } from './pointerCapture';

export function useDragPreview(id: string, toast: (message: string) => void, pause: () => void, resume: () => void, click?: () => void) {
  const down = useRef<{ x: number; y: number } | null>(null);
  const dragging = useRef(false);
  const [lifted, setLifted] = useState(false);
  const start = async () => {
    dragging.current = true; setLifted(true); pause(); toast('Arrastre nativo iniciado');
    try { await invoke('drag_capture', { id }); toast('Arrastre completado'); }
    catch (error) { toast(String(error).includes('Drag cancelled') ? 'Arrastre cancelado' : `No se pudo arrastrar: ${String(error)}`); }
    finally { dragging.current = false; setLifted(false); resume(); }
  };
  return { dragging, down, lifted,
    onPointerDown: (e: PointerEvent<HTMLImageElement>) => { if (e.button !== 0 || e.detail > 1 || dragging.current) return; pause(); setLifted(true); capturePointer(e.currentTarget, e.pointerId); down.current = { x: e.clientX, y: e.clientY }; },
    onPointerMove: (e: PointerEvent<HTMLImageElement>) => { const origin = down.current; if (origin && (e.buttons & 1) && Math.hypot(e.clientX - origin.x, e.clientY - origin.y) >= 4) { down.current = null; void start(); releasePointer(e.currentTarget, e.pointerId); } },
    onPointerUp: (e: PointerEvent<HTMLImageElement>) => { const origin = down.current; down.current = null; if (!dragging.current) { setLifted(false); resume(); if (origin && Math.hypot(e.clientX - origin.x, e.clientY - origin.y) < 4) click?.(); } },
    onPointerCancel: () => { down.current = null; if (!dragging.current) { setLifted(false); resume(); } },
    onLostPointerCapture: () => { down.current = null; if (!dragging.current) { setLifted(false); resume(); } },
  };
}
