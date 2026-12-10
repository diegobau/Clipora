import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { monitorAction, monitorLabel, type MonitorState } from '../monitor';
import { Button } from './Button';

export function MonitorPanel({ onError }: { onError: (message: string) => void }) {
  const [state, setState] = useState<MonitorState | null>(null);
  const [asking, setAsking] = useState(false);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;
    void invoke<MonitorState>('get_monitor_state').then((value) => { if (active) setState(value); }).catch(() => {});
    return () => { active = false; };
  }, []);

  const update = async (command: string, args: Record<string, boolean>) => {
    setBusy(true);
    try {
      await invoke(command, args);
      setState(await invoke<MonitorState>('get_monitor_state'));
      setAsking(false);
    } catch (error) {
      onError(error instanceof Error ? error.message : String(error));
      try { setState(await invoke<MonitorState>('get_monitor_state')); } catch { /* Keep the last known state. */ }
    } finally { setBusy(false); }
  };

  if (!state) return null;
  const label = monitorLabel(state);
  const action = monitorAction(state);
  if (label === 'ask' || asking) return <section className="monitor-panel" aria-labelledby="monitor-consent-title">
    <h2 id="monitor-consent-title">Clipboard image monitoring</h2>
    <p>Clipora will watch the system clipboard for images and store them only on this device. Nothing is uploaded.</p>
    <p>Clipora cannot reliably know which app an image came from or whether it is a screenshot. It honors Windows opt-out markers for sensitive clipboard content.</p>
    <p>Clipora never blocks or changes system shortcuts: Win+Shift+S and Print Screen keep working. You can pause or turn off monitoring at any time.</p>
    <div className="monitor-actions"><Button variant="primary" disabled={busy} onClick={() => void update('set_monitor_consent', { granted: true })}>Enable monitoring</Button><Button disabled={busy} onClick={() => void update('set_monitor_consent', { granted: false })}>Not now</Button></div>
  </section>;
  return <section className="monitor-panel monitor-status" aria-label="Clipboard monitoring">
    <span role="status">Clipboard monitoring: {label === 'on' ? 'On' : label === 'paused' ? 'Paused' : label === 'off' ? 'Off' : 'Unavailable'}</span>
    <div className="monitor-actions">{action === 'enable' ? <Button disabled={busy} onClick={() => setAsking(true)}>Enable</Button> : <><Button disabled={busy} onClick={() => void update('set_monitor_paused', { paused: action === 'pause' })}>{action === 'resume' ? 'Resume' : 'Pause'}</Button><Button disabled={busy} onClick={() => void update('set_monitor_consent', { granted: false })}>Turn off</Button></>}</div>
  </section>;
}
