// The signed-in person, the catalog and the place they work in now, for every page inside the portal's frame.
import { useQuery, useSuspenseQuery } from '@tanstack/react-query';
import { useLocation } from '@tanstack/react-router';
import { useEffect } from 'react';
import { catalogQuery, meQuery } from '@/api/queries';
import type { PortalCatalog, PortalMe } from '@/api/types';
import { contextKey, contextOfPath, contextsOf, type WorkContext } from '@/lib/contexts';

/** The person; only inside the signed-in frame, which has loaded them. */
export function useMe(): PortalMe {
  return useSuspenseQuery(meQuery).data;
}

/** The catalog, when it could be read: without it codes show as they are. */
export function useCatalog(): PortalCatalog | undefined {
  return useQuery(catalogQuery).data;
}

const LAST = 'kentos-portal-context';

/** Where the person works now: the place the address names, else the one they were last in, else their first. */
export function useWorkContext(): WorkContext | null {
  const me = useMe();
  const path = useLocation({ select: (l) => l.pathname });
  const named = contextOfPath(me, path);
  useEffect(() => {
    if (!named) return;
    try {
      sessionStorage.setItem(LAST, contextKey(named));
    } catch {
      // Nothing kept: the first place next time.
    }
  }, [named]);
  if (named) return named;
  const all = contextsOf(me);
  let last: string | null = null;
  try {
    last = sessionStorage.getItem(LAST);
  } catch {
    last = null;
  }
  return all.find((c) => contextKey(c) === last) ?? all[0] ?? null;
}
