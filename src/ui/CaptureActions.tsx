import { invoke } from '@tauri-apps/api/core';

type Props = { id: string; pinned: boolean; toast: (message: string) => void; menu?: boolean; onDone?: () => void; close: (id: string) => Promise<void>; pin: (id: string) => Promise<void> };
export function CaptureActions({ id, pinned, toast, menu = false, onDone, close, pin }: Props) {
  const action = async (name: string, success: string) => { try { const result = await invoke<string | undefined>(name, { id }); toast(result ? `${success}: ${result}` : success); } catch (error) { toast(`No se pudo completar: ${String(error)}`); } };
  const run = (fn: () => void) => { onDone?.(); fn(); };
  const shelfAction = async (fn: (id: string) => Promise<void>, success: string) => { try { await fn(id); toast(success); } catch (error) { toast(`No se pudo completar: ${String(error)}`); } };
  const copy = () => void action('copy_capture_to_clipboard', 'Copiado al portapapeles');
  const open = () => void action('open_capture_in_main', 'Abierto en detalles de la biblioteca');
  return <div className={menu ? 'shelf-menu' : 'shelf-actions'}>
    <button onClick={() => run(copy)}>Copiar</button><button onClick={() => run(open)}>{menu ? 'Abrir' : 'Abrir detalles'}</button>
    {menu ? <button onClick={() => run(() => void action('delete_capture', 'Eliminado de la biblioteca'))}>Eliminar de la biblioteca</button> : <button onClick={() => run(() => void action('save_capture', 'Guardado'))}>Guardar</button>}
    <button onClick={() => run(() => void shelfAction(pin, pinned ? 'Desfijado' : 'Fijado'))}>{pinned ? 'Desfijar' : 'Fijar'}</button><button aria-label="Cerrar" onClick={() => run(() => void shelfAction(close, 'Cerrado'))}>{menu ? 'Cerrar' : '×'}</button>
  </div>;
}
