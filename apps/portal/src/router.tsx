// The portal's router (docs/adr/9005): TanStack Router's file routes (src/routes) on the address's hash, so the links
// the server sends (`/#/kurum/…/dosya/…`, `/#/bildirimler`, `/#/hesabim`) keep opening the same pages and the server
// serves one page for all of them. Its context carries the query client the routes load through.
import { MutationCache, QueryCache, QueryClient } from '@tanstack/react-query';
import { createHashHistory, createRouter } from '@tanstack/react-router';
import { ApiError } from '@/api/client';
import { NotFound, PageError, PagePending } from '@/components/route-states';
import { isUnauthorized } from '@/lib/errors';
import { routeTree } from './routeTree.gen';

/** A session that ended (expired, closed elsewhere): to the sign-in page, back here afterwards. */
function signedOut(): void {
  if (/^#\/(giris|kayit)/.test(location.hash)) return;
  queryClient.clear();
  void router.navigate({ to: '/giris', search: { sonra: router.state.location.href } });
}

export const queryClient = new QueryClient({
  queryCache: new QueryCache({ onError: (e) => isUnauthorized(e) && signedOut() }),
  mutationCache: new MutationCache({ onError: (e) => isUnauthorized(e) && signedOut() }),
  defaultOptions: {
    queries: {
      staleTime: 20_000,
      refetchOnWindowFocus: true,
      // What the server refused stays refused; a dropped connection is tried again.
      retry: (n, e) => !(e instanceof ApiError && e.status >= 400 && e.status < 500) && n < 2,
    },
  },
});

export const router = createRouter({
  routeTree,
  history: createHashHistory(),
  context: { queryClient },
  defaultPreload: 'intent',
  // Data is TanStack Query's to keep: the router always asks it.
  defaultPreloadStaleTime: 0,
  scrollRestoration: true,
  defaultPendingMs: 150,
  defaultPendingComponent: PagePending,
  defaultErrorComponent: PageError,
  defaultNotFoundComponent: NotFound,
});

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router;
  }
  interface StaticDataRouteOption {
    /** The page's name in the breadcrumbs, when its loader does not give one. */
    crumb?: string;
  }
}
