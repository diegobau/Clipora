import { useEffect, useState } from 'react';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useTheme } from './useTheme';
import { clampZoom, neighbor, toggleZoom } from './viewerLogic';

const message = (error: unknown) => error instanceof Error ? error.message : String(error);

export function Viewer() {
  const [id, setId] = useState(() => new URLSearchParams(location.search).get('id') ?? '');
  const [ids, setIds] = useState<string[]>([]);
  const [zoom, setZoom] = useState<number | null>(null);
  const [imageWidth, setImageWidth] = useState(0);
  const [feedback, setFeedback] = useState('');
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const theme = useTheme();
  const close = () => { void getCurrentWindow().close().catch(e => setFeedback(message(e))); };
  useEffect(() => {
    const registration = listen<{ id: string }>('viewer-open', ({ payload }) => setId(payload.id));
    return () => { void registration.then(stop => stop(), () => {}); };
  }, []);
  useEffect(() => {
    let active = true;
    setFeedback(''); setConfirming(false); setZoom(null); setIds([]);
    if (id) void invoke<string[]>('viewer_neighbors', { id }).then(result => { if (active) setIds(result); }).catch(e => { if (active) setFeedback(message(e)); });
    return () => { active = false; };
  }, [id]);
  const navigate = (direction: -1 | 1) => { const next = neighbor(ids, id, direction); if (next) setId(next); };
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') close();
      else if (event.key === 'ArrowLeft') navigate(-1);
      else if (event.key === 'ArrowRight') navigate(1);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [id, ids]);
  const action = async (command: string, success: (result: string) => string) => {
    setBusy(true); setFeedback('');
    try { const result = await invoke<string>(command, { id }); setFeedback(success(result)); }
    catch (e) { setFeedback(message(e)); }
    finally { setBusy(false); }
  };
  const remove = async () => {
    setBusy(true); setFeedback('');
    try {
      await invoke('delete_capture', { id });
      const remaining = ids.filter(value => value !== id);
      if (!remaining.length) close();
      else { const index = ids.indexOf(id); setId(remaining[Math.min(Math.max(index, 0), remaining.length - 1)]); }
    } catch (e) { setFeedback(message(e)); }
    finally { setBusy(false); }
  };
  return <main className="viewer" data-theme={theme}>
    <header className="viewer-bar">
      <button disabled={busy} onClick={() => void action('copy_capture_to_clipboard', () => 'Copiado al portapapeles')}>Copiar</button>
      <button disabled={busy} onClick={() => void action('save_capture', path => `Guardado en: ${path}`)}>Guardar copia en Imágenes</button>
      <button disabled={busy} onClick={() => void action('open_capture_in_main', () => 'Abierto en Clipora')}>Abrir en Clipora</button>
      <button disabled={busy} onClick={() => setConfirming(true)}>Eliminar</button>
      <button onClick={() => navigate(-1)} disabled={!ids.length}>Anterior</button>
      <span>{Math.max(0, ids.indexOf(id) + 1)} de {ids.length}</span>
      <button onClick={() => navigate(1)} disabled={!ids.length}>Siguiente</button>
      <button onClick={() => setZoom(toggleZoom)}>Ajustar / 100%</button>
      <button onClick={close}>✕ Cerrar</button>
    </header>
    {confirming && <div className="viewer-feedback" role="alert">¿Eliminar de forma permanente del historial? <button disabled={busy} onClick={() => void remove()}>Confirmar</button> <button disabled={busy} onClick={() => setConfirming(false)}>Cancelar</button></div>}
    {feedback && <p className="viewer-feedback" role="status">{feedback}</p>}
    <div className="viewer-image-area" onWheel={event => { event.preventDefault(); setZoom(value => clampZoom((value ?? 1) * (event.deltaY < 0 ? 1.1 : 1 / 1.1))); }}>
      {id && <img src={convertFileSrc(id, 'clipora')} alt="Captura completa" draggable={false} onLoad={event => setImageWidth(event.currentTarget.naturalWidth)} style={zoom === null ? undefined : { width: imageWidth * zoom, maxWidth: 'none', maxHeight: 'none', objectFit: 'contain' }} />}
    </div>
  </main>;
}
