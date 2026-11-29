// The bell (docs/adr/9000 §13, §23): the unread count the server's stream keeps current, the latest notifications in
// a panel; opening one marks it read and goes where it leads.
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Link, useRouter } from '@tanstack/react-router';
import { Bell, BellOff, CheckCheck } from 'lucide-react';
import { useState } from 'react';
import { meQuery, notificationsQuery } from '@/api/queries';
import { portal } from '@/api/portal';
import type { Notifications, PortalMe } from '@/api/types';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Skeleton } from '@/components/ui/skeleton';
import { useMe } from '@/hooks/use-session';
import { since } from '@/lib/format';
import { notificationPath } from '@/lib/notifications';
import { cn } from '@/lib/utils';

/** After a read: the new count in the person's record, the lists asked again. */
export function useMarkRead() {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ ids, all }: { ids: string[]; all?: boolean }) => portal.readNotifications(ids, all ?? false),
    onSuccess: (r: Notifications) => {
      client.setQueryData<PortalMe>(meQuery.queryKey, (m) => (m ? { ...m, unread: r.unread } : m));
      void client.invalidateQueries({ queryKey: ['notifications'] });
    },
  });
}

export function NotificationsMenu() {
  const me = useMe();
  const router = useRouter();
  const [open, setOpen] = useState(false);
  const list = useQuery({ ...notificationsQuery(false), enabled: open });
  const mark = useMarkRead();
  const items = (list.data?.items ?? []).slice(0, 8);
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button variant="ghost" size="icon" className="relative" aria-label={me.unread ? `Bildirimler, ${me.unread} okunmamış` : 'Bildirimler'}>
          <Bell />
          {me.unread > 0 && (
            <span className="bg-destructive absolute top-1 right-1 flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] leading-none font-semibold text-white">
              {me.unread > 99 ? '99+' : me.unread}
            </span>
          )}
        </Button>
      </PopoverTrigger>
      <PopoverContent align="end" className="w-96 p-0">
        <div className="flex items-center justify-between border-b px-4 py-3">
          <div>
            <p className="text-sm font-semibold">Bildirimler</p>
            <p className="text-muted-foreground text-xs">{me.unread ? `${me.unread} okunmamış` : 'Hepsi okundu'}</p>
          </div>
          <Button variant="ghost" size="sm" disabled={!me.unread || mark.isPending} onClick={() => mark.mutate({ ids: [], all: true })}>
            <CheckCheck /> Tümünü okundu say
          </Button>
        </div>
        <ScrollArea className="max-h-96">
          {list.isPending ? (
            <div className="flex flex-col gap-3 p-4">
              {Array.from({ length: 4 }, (_, i) => (
                <Skeleton key={i} className="h-12" />
              ))}
            </div>
          ) : items.length === 0 ? (
            <div className="text-muted-foreground flex flex-col items-center gap-2 px-4 py-10 text-sm">
              <BellOff className="size-5" />
              Bildirim yok.
            </div>
          ) : (
            <ul className="divide-y">
              {items.map((n) => (
                <li key={n.id}>
                  <button
                    type="button"
                    className={cn('hover:bg-accent flex w-full gap-3 px-4 py-3 text-left transition-colors', !n.read && 'bg-primary/[0.04]')}
                    onClick={() => {
                      if (!n.read) mark.mutate({ ids: [n.id] });
                      setOpen(false);
                      router.history.push(notificationPath(n));
                    }}
                  >
                    <span className={cn('mt-1.5 size-2 shrink-0 rounded-full', n.read ? 'bg-transparent' : 'bg-primary')} />
                    <span className="grid min-w-0 flex-1 gap-0.5">
                      <span className={cn('truncate text-sm', !n.read && 'font-medium')}>{n.title}</span>
                      {n.body && <span className="text-muted-foreground line-clamp-2 text-xs">{n.body}</span>}
                      <span className="text-muted-foreground text-[11px]">{since(n.at)}</span>
                    </span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </ScrollArea>
        <div className="border-t p-2">
          <Button variant="ghost" size="sm" className="w-full" asChild onClick={() => setOpen(false)}>
            <Link to="/bildirimler">Bütün bildirimler</Link>
          </Button>
        </div>
      </PopoverContent>
    </Popover>
  );
}
