import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Ellipsis } from 'lucide-react';

type Props = { captureId: string };
type Feedback = { ok: true; message: string } | { ok: false; message: string };

export function EllipsisButton({ captureId }: Props) {
  const [open, setOpen] = useState(false);
  const [feedback, setFeedback] = useState<Feedback | null>(null);

  // The result is shown inside the menu, next to the action that produced it; the menu stays open to show it.
  const runAction = async (name: 'copy_capture_to_clipboard' | 'save_capture', success: string) => {
    setFeedback(null);
    try {
      const result = await invoke<string | undefined>(name, { id: captureId });
      setFeedback({ ok: true, message: result ? `${success}: ${result}` : success });
    } catch (error) {
      setFeedback({ ok: false, message: `No se pudo completar: ${String(error)}` });
    }
  };

  return (
    <div className="ellipsis-button">
      <button type="button" aria-label="Opciones de captura" aria-expanded={open} onClick={() => setOpen(!open)}>
        <Ellipsis size={18} aria-hidden="true" />
      </button>
      {open && (
        <div className="ellipsis-menu open">
          <button type="button" onClick={() => void runAction('copy_capture_to_clipboard', 'Copiado al portapapeles')}>Copiar al portapapeles</button>
          <button type="button" onClick={() => void runAction('save_capture', 'Guardado')}>Guardar</button>
          <button type="button" onClick={() => { setFeedback(null); setOpen(false); }}>Cerrar</button>
          {feedback && <span className={feedback.ok ? 'ellipsis-feedback' : 'ellipsis-feedback copy-error'} role={feedback.ok ? 'status' : 'alert'}>{feedback.message}</span>}
        </div>
      )}
    </div>
  );
}
