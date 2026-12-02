import type { ReactNode } from 'react';

import { createContext, useCallback, useContext, useMemo, useState } from 'react';

type Route =
  | { name: 'overview' }
  | {
      name: 'transactions';
      importId?: number;
      category?: string;
      month?: string;
      /** Open in the shared view, with everybody's shared transactions. */
      mode?: 'shared';
    }
  | { name: 'uploads' }
  | { name: 'settings' };

type NavigationValue = {
  route: Route;
  navigate: (route: Route) => void;
};

const NavigationContext = createContext<NavigationValue | null>(null);

/**
 * Minimal in-memory router: the app has a handful of screens and no URLs.
 */
const NavigationProvider = ({ children }: { children: ReactNode }) => {
  const [route, setRoute] = useState<Route>({ name: 'overview' });
  const navigate = useCallback((next: Route) => setRoute(next), []);
  const value = useMemo(() => ({ route, navigate }), [route, navigate]);
  return <NavigationContext.Provider value={value}>{children}</NavigationContext.Provider>;
};

/**
 * Current route and `navigate()`.
 */
const useNavigation = (): NavigationValue => {
  const value = useContext(NavigationContext);
  if (!value) {
    throw new Error('useNavigation must be used inside NavigationProvider');
  }
  return value;
};

export type { Route };
export { NavigationProvider, useNavigation };
