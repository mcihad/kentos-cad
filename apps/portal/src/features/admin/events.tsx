// The platform's record (docs/adr/9000 §3): every change to organisations, accounts and professionals' registrations,
// and the files the scan turned back; who, when, what. The record is never deleted.
import { BadgeCheck, Building2, ScrollText, Settings, ShieldAlert, UserRound } from 'lucide-react';
import type { PlatformEventView } from '@/api/types';
import { ListEmpty } from '@/components/list-empty';
import { moment } from '@/lib/format';

function iconOf(e: PlatformEventView) {
  switch (e.targetKind) {
    case 'tenant':
      return Building2;
    case 'professional':
      return BadgeCheck;
    case 'setting':
      return Settings;
    case 'file':
      return ShieldAlert;
    default:
      return UserRound;
  }
}

export function EventList({ events }: { events: PlatformEventView[] }) {
  if (!events.length) return <ListEmpty icon={ScrollText} title="Kayıt yok" description="Kurum, hesap ve meslek mensubu işlemleri burada tarihiyle görünür." />;
  return (
    <ul className="divide-y">
      {events.map((e) => {
        const Icon = iconOf(e);
        return (
          <li key={e.id} className="flex items-start gap-3 px-5 py-3">
            <span className="bg-muted text-muted-foreground mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-lg">
              <Icon className="size-4" />
            </span>
            <div className="grid min-w-0 flex-1 gap-0.5">
              <span className="text-sm">{e.text}</span>
              <span className="text-muted-foreground text-xs">
                {e.actorName} · <span className="tabular">{moment(e.at)}</span>
              </span>
            </div>
          </li>
        );
      })}
    </ul>
  );
}
