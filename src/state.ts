import { create } from 'zustand';

type Preferences = { appearance: 'dark' | 'light'; setAppearance: (appearance: 'dark' | 'light') => void };
export const usePreferences = create<Preferences>((set) => ({
  appearance: 'dark',
  setAppearance: (appearance) => set({ appearance }),
}));
