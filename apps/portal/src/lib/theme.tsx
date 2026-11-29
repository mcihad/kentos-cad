// The light and dark themes (docs/adr/9005): the person's choice, or the system's, kept in the browser. shadcn/ui
// reads the `dark` class on the document.
import { createContext, type ReactNode, useCallback, useContext, useEffect, useMemo, useState } from 'react';

export type ThemeChoice = 'light' | 'dark' | 'system';

const KEY = 'kentos-portal-theme';

type ThemeState = { choice: ThemeChoice; resolved: 'light' | 'dark'; setChoice: (t: ThemeChoice) => void };

const ThemeContext = createContext<ThemeState | null>(null);

function stored(): ThemeChoice {
  try {
    const v = localStorage.getItem(KEY);
    return v === 'light' || v === 'dark' || v === 'system' ? v : 'system';
  } catch {
    return 'system';
  }
}

const media = () => window.matchMedia('(prefers-color-scheme: dark)');

export function ThemeProvider({ children }: { children: ReactNode }) {
  const [choice, setChoiceState] = useState<ThemeChoice>(stored);
  const [systemDark, setSystemDark] = useState(() => media().matches);

  useEffect(() => {
    const m = media();
    const on = () => setSystemDark(m.matches);
    m.addEventListener('change', on);
    return () => m.removeEventListener('change', on);
  }, []);

  const resolved = choice === 'system' ? (systemDark ? 'dark' : 'light') : choice;

  useEffect(() => {
    const root = document.documentElement;
    root.classList.toggle('dark', resolved === 'dark');
    root.style.colorScheme = resolved;
  }, [resolved]);

  const setChoice = useCallback((t: ThemeChoice) => {
    setChoiceState(t);
    try {
      localStorage.setItem(KEY, t);
    } catch {
      // A browser that keeps nothing: the choice lasts this visit.
    }
  }, []);

  const value = useMemo(() => ({ choice, resolved, setChoice }), [choice, resolved, setChoice]);
  return <ThemeContext.Provider value={value}>{children}</ThemeContext.Provider>;
}

export function useTheme(): ThemeState {
  const t = useContext(ThemeContext);
  if (!t) throw new Error('useTheme: ThemeProvider yok');
  return t;
}
