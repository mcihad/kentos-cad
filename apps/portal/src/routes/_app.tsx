// The signed-in frame (docs/adr/9000 §8): the person and the catalog loaded once, the sidebar, the bar, the page. A
// session that is not there sends the person to sign in and back here afterwards.
import { useQueryClient } from '@tanstack/react-query';
import { Outlet, createFileRoute, redirect } from '@tanstack/react-router';
import { useEffect } from 'react';
import { toast } from 'sonner';
import { catalogQuery, meQuery } from '@/api/queries';
import { portal } from '@/api/portal';
import type { PortalMe } from '@/api/types';
import { AppSidebar } from '@/components/app-sidebar';
import { SiteHeader } from '@/components/site-header';
import { SidebarInset, SidebarProvider } from '@/components/ui/sidebar';
import { isUnauthorized } from '@/lib/errors';

export const Route = createFileRoute('/_app')({
  beforeLoad: async ({ context, location }) => {
    try {
      const me = await context.queryClient.ensureQueryData(meQuery);
      return { me };
    } catch (e) {
      if (isUnauthorized(e)) throw redirect({ to: '/giris', search: { sonra: location.href } });
      throw e;
    }
  },
  loader: ({ context }) => {
    void context.queryClient.prefetchQuery(catalogQuery);
  },
  component: AppLayout,
});

/**
 * Notifications as they happen (docs/adr/9000 §23): the server's stream pushes the unread count; the browser opens it
 * again by itself when it drops. Asking every five minutes stays as the fallback.
 */
function useLiveNotifications() {
  const client = useQueryClient();
  useEffect(() => {
    const set = (n: number) => {
      const before = client.getQueryData<PortalMe>(meQuery.queryKey)?.unread ?? 0;
      client.setQueryData<PortalMe>(meQuery.queryKey, (m) => (m ? { ...m, unread: n } : m));
      if (n > before) {
        toast.info('Yeni bildiriminiz var.');
        void client.invalidateQueries({ queryKey: ['notifications'] });
        void client.invalidateQueries({ queryKey: ['org'] });
        void client.invalidateQueries({ queryKey: ['pro'] });
        void client.invalidateQueries({ queryKey: ['dossier'] });
      }
    };
    const live = typeof EventSource === 'undefined' ? null : new EventSource('/v1/me/notifications/stream');
    live?.addEventListener('unread', (e) => {
      const n = Number(JSON.parse((e as MessageEvent<string>).data).unread);
      if (Number.isFinite(n)) set(n);
    });
    const poll = window.setInterval(() => {
      void portal
        .notifications(true)
        .then((r) => set(r.unread))
        .catch(() => undefined);
    }, 300_000);
    return () => {
      live?.close();
      window.clearInterval(poll);
    };
  }, [client]);
}

function AppLayout() {
  useLiveNotifications();
  return (
    <SidebarProvider>
      <AppSidebar />
      <SidebarInset className="min-w-0">
        <SiteHeader />
        <main className="flex flex-1 flex-col">
          <Outlet />
        </main>
      </SidebarInset>
    </SidebarProvider>
  );
}
