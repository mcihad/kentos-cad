// Every notification of the person (docs/adr/9000 §6, §13), newest first and by day; opening one marks it read and
// goes where it leads.
import { useSuspenseQuery } from '@tanstack/react-query';
import { Link, createFileRoute, useNavigate } from '@tanstack/react-router';
import { BadgeCheck, Bell, BellOff, CheckCheck, FileText, Settings2 } from 'lucide-react';
import { z } from 'zod';
import { notificationsQuery } from '@/api/queries';
import type { NotificationView } from '@/api/types';
import { ListEmpty } from '@/components/list-empty';
import { useMarkRead } from '@/components/notifications-menu';
import { Page, PageHeader } from '@/components/page';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { useMe } from '@/hooks/use-session';
import { notificationPath } from '@/lib/notifications';
import { cn } from '@/lib/utils';

export const Route = createFileRoute('/_app/bildirimler')({
  validateSearch: z.object({ okunmamis: z.boolean().optional().catch(undefined) }),
  loaderDeps: ({ search }) => ({ unread: search.okunmamis ?? false }),
  loader: ({ context, deps }) => context.queryClient.ensureQueryData(notificationsQuery(deps.unread)),
  staticData: { crumb: 'Bildirimler' },
  component: NotificationsPage,
});

const DAY = new Intl.DateTimeFormat('tr-TR', { day: 'numeric', month: 'long', year: 'numeric', weekday: 'long' });
const TIME = new Intl.DateTimeFormat('tr-TR', { hour: '2-digit', minute: '2-digit' });

/** "Bugün", "Dün", else the day in words. */
function dayLabel(iso: string, now = new Date()): string {
  const d = new Date(iso);
  const start = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const diff = Math.round((start(now) - start(d)) / 86_400_000);
  if (diff === 0) return 'Bugün';
  if (diff === 1) return 'Dün';
  return DAY.format(d);
}

function groups(items: NotificationView[]): [string, NotificationView[]][] {
  const out: [string, NotificationView[]][] = [];
  for (const n of items) {
    const label = dayLabel(n.at);
    const last = out[out.length - 1];
    if (last && last[0] === label) last[1].push(n);
    else out.push([label, [n]]);
  }
  return out;
}

function iconOf(n: NotificationView) {
  if (n.dossierId) return FileText;
  if (n.kind.startsWith('professional.')) return BadgeCheck;
  return Bell;
}

function NotificationsPage() {
  const me = useMe();
  const { okunmamis } = Route.useSearch();
  const navigate = useNavigate();
  const got = useSuspenseQuery(notificationsQuery(okunmamis ?? false)).data;
  const mark = useMarkRead();
  const open = (n: NotificationView) => {
    if (!n.read) mark.mutate({ ids: [n.id] });
    void navigate({ to: notificationPath(n) });
  };
  return (
    <Page className="max-w-4xl">
      <PageHeader
        title="Bildirimler"
        description={me.unread ? `${me.unread} okunmamış bildiriminiz var.` : 'Bütün bildirimleriniz okundu.'}
        actions={
          <>
            <Button variant="outline" asChild>
              <Link to="/hesabim" search={{ bolum: 'bildirim' }}>
                <Settings2 /> Tercihler
              </Link>
            </Button>
            <Button disabled={!me.unread || mark.isPending} onClick={() => mark.mutate({ ids: [], all: true })}>
              <CheckCheck /> Tümünü okundu say
            </Button>
          </>
        }
      />
      <Tabs value={okunmamis ? 'unread' : 'all'} onValueChange={(v) => void navigate({ to: '.', search: { okunmamis: v === 'unread' || undefined } })}>
        <TabsList>
          <TabsTrigger value="all">Tümü</TabsTrigger>
          <TabsTrigger value="unread" className="gap-1.5">
            Okunmamış
            {me.unread > 0 && <span className="bg-primary/10 text-primary tabular rounded-full px-1.5 text-[11px] leading-4 font-semibold">{me.unread}</span>}
          </TabsTrigger>
        </TabsList>
      </Tabs>
      {got.items.length === 0 ? (
        <Card>
          <ListEmpty
            icon={okunmamis ? CheckCheck : BellOff}
            title={okunmamis ? 'Okunmamış bildirim yok' : 'Bildirim yok'}
            description="Bir dosyada size düşen bir adım ya da yeni bir ileti olunca burada görünür."
          />
        </Card>
      ) : (
        <div className="flex flex-col gap-6">
          {groups(got.items).map(([label, items]) => (
            <section key={label} className="flex flex-col gap-2">
              <h2 className="text-muted-foreground px-1 text-sm font-medium">{label}</h2>
              <Card className="gap-0 overflow-hidden py-0">
                <ul className="divide-y">
                  {items.map((n) => {
                    const Icon = iconOf(n);
                    return (
                      <li key={n.id}>
                        <button
                          type="button"
                          onClick={() => open(n)}
                          className={cn('hover:bg-muted/50 flex w-full items-start gap-3 px-4 py-3.5 text-left transition-colors', !n.read && 'bg-primary/[0.03]')}
                        >
                          <span
                            className={cn(
                              'mt-0.5 flex size-9 shrink-0 items-center justify-center rounded-lg',
                              n.read ? 'bg-muted text-muted-foreground' : 'bg-primary/10 text-primary',
                            )}
                          >
                            <Icon className="size-4" />
                          </span>
                          <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                            <span className={cn('text-sm', n.read ? 'font-normal' : 'font-semibold')}>{n.title}</span>
                            {n.body && <span className="text-muted-foreground line-clamp-2 text-sm">{n.body}</span>}
                          </span>
                          <span className="flex shrink-0 flex-col items-end gap-1.5">
                            <span className="text-muted-foreground tabular text-xs">{TIME.format(new Date(n.at))}</span>
                            {!n.read && <span className="bg-primary size-2 rounded-full" aria-label="Okunmamış" />}
                          </span>
                        </button>
                      </li>
                    );
                  })}
                </ul>
              </Card>
            </section>
          ))}
        </div>
      )}
    </Page>
  );
}
