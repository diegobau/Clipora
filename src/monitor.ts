export type MonitorState = { consent: boolean | null; paused: boolean; running: boolean };

export function monitorLabel(state: MonitorState): 'ask' | 'off' | 'paused' | 'on' | 'unavailable' {
  if (state.consent === null) return 'ask';
  if (!state.consent) return 'off';
  if (state.paused) return 'paused';
  return state.running ? 'on' : 'unavailable';
}

export function monitorAction(state: MonitorState): 'ask' | 'enable' | 'resume' | 'pause' {
  const label = monitorLabel(state);
  return label === 'ask' ? 'ask' : label === 'off' ? 'enable' : label === 'paused' ? 'resume' : 'pause';
}
