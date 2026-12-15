import { useEffect, useState } from 'react';
import { useShelfSettings, type ShelfSettings } from '../shelfSettings';

export function ShelfStyleSettings() {
  const style = useShelfSettings(state => state.shelfStyle);
  const load = useShelfSettings(state => state.load);
  const setField = useShelfSettings(state => state.setField);
  const [ready, setReady] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    let active = true;
    void load().then(
      () => { if (active) setReady(true); },
      error => { if (active) setError(`No se pudo cargar el estilo: ${String(error)}`); },
    );
    return () => { active = false; };
  }, [load]);

  async function saveStyle(value: ShelfSettings['shelfStyle']) {
    setError('');
    setSaving(true);
    try { await setField('shelfStyle', value); }
    catch (error) { setError(`No se pudo guardar el estilo: ${String(error)}`); }
    finally { setSaving(false); }
  }

  return <section aria-label="Configuración de la bandeja" className="shelf-style-settings">
    <label>Estilo de la bandeja{' '}
      <select value={style} disabled={!ready || saving} onChange={event => void saveStyle(event.target.value as ShelfSettings['shelfStyle'])}>
        <option value="Classic">Clásico</option>
        <option value="List">Lista</option>
        <option value="Clothesline">Tendedero</option>
        <option value="ClotheslineFull">Tendedero a pantalla completa</option>
      </select>
    </label>
    <p className="muted">Se aplica a partir de la próxima captura que aparezca en la bandeja.</p>
    {error && <p role="alert">{error}</p>}
  </section>;
}
