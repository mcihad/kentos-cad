// The sessions open on browsers and devices (docs/adr/9000 §12): what each is as its owner knows it, when it was last
// used, and ending one (a lost phone, a computer the person does not recognise).
import { useQueryClient, useSuspenseQuery } from '@tanstack/react-query';
import { Bot, Globe, KeyRound, LogOut, Monitor, Smartphone } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { sessionsQuery } from '@/api/queries';
import { account } from '@/api/portal';
import type { SessionView } from '@/api/types';
import { ListEmpty } from '@/components/list-empty';
import { Section } from '@/components/page';
import { Badge } from '@/components/reui/badge';
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { messageOf } from '@/lib/errors';
import { moment, since } from '@/lib/format';

/** What a session is, as its owner knows it: the browser, or the program and its device. */
function sessionName(s: SessionView): { icon: typeof Globe; name: string; sub: string } {
  const how = s.method === 'oidc' ? 'kurum kimliğiyle' : s.method === 'token' ? 'erişim anahtarıyla' : 'parolayla';
  if (s.kind === 'cookie') return { icon: Globe, name: 'Tarayıcı', sub: `Web portalı, ${how}` };
  const kinds: Record<string, [typeof Globe, string]> = {
    mobile: [Smartphone, 'Mobil uygulama'],
    desktop: [Monitor, 'KentOS masaüstü'],
    agent: [Bot, 'Yapay zekâ ajanı'],
    mcp: [Bot, 'Yapay zekâ ajanı'],
    python: [KeyRound, 'Betik'],
  };
  const [icon, name] = kinds[s.client ?? ''] ?? [KeyRound, 'Program'];
  return { icon, name: s.label ?? name, sub: s.label ? `${name}, ${how}` : how };
}

function EndSession({ s, onClose }: { s: SessionView; onClose: () => void }) {
  const qc = useQueryClient();
  const [busy, setBusy] = useState(false);
  return (
    <AlertDialog open onOpenChange={(o) => !o && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Oturum kapatılsın mı?</AlertDialogTitle>
          <AlertDialogDescription>{sessionName(s).name} hemen çıkış yapmış sayılır; yeniden girmesi gerekir.</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Vazgeç</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            disabled={busy}
            onClick={async (e) => {
              e.preventDefault();
              setBusy(true);
              try {
                await account.endSession(s.id);
                toast.success('Oturum kapatıldı.');
                onClose();
                await qc.invalidateQueries({ queryKey: sessionsQuery.queryKey });
              } catch (err) {
                toast.error(messageOf(err));
                setBusy(false);
              }
            }}
          >
            Oturumu kapat
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

export function Sessions() {
  const list = useSuspenseQuery(sessionsQuery).data;
  const [ending, setEnding] = useState<SessionView | null>(null);
  return (
    <Section title="Açık oturumlar" description="Kaybolan bir telefonun ya da tanımadığınız bir cihazın oturumunu buradan kapatın.">
      {list.length === 0 ? (
        <ListEmpty icon={Globe} title="Açık oturum yok" description="Giriş yaptığınız tarayıcılar ve cihazlar burada görünür." />
      ) : (
        <ul className="divide-y">
          {list.map((s) => {
            const n = sessionName(s);
            const Icon = n.icon;
            return (
              <li key={s.id} className="flex flex-col gap-3 px-5 py-4 sm:flex-row sm:items-center">
                <div className="flex min-w-0 flex-1 items-center gap-3">
                  <span className="bg-muted text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg">
                    <Icon className="size-4" />
                  </span>
                  <div className="grid min-w-0 gap-0.5">
                    <div className="flex items-center gap-2">
                      <span className="truncate text-sm font-medium">{n.name}</span>
                      {s.current && (
                        <Badge variant="info-light" radius="full" size="sm">
                          Bu oturum
                        </Badge>
                      )}
                    </div>
                    <span className="text-muted-foreground truncate text-xs">{n.sub}</span>
                  </div>
                </div>
                <dl className="text-muted-foreground grid grid-cols-3 gap-4 text-xs sm:w-[420px]">
                  <div>
                    <dt className="font-medium">Açıldı</dt>
                    <dd className="tabular">{moment(s.createdAt)}</dd>
                  </div>
                  <div>
                    <dt className="font-medium">Son kullanım</dt>
                    <dd className="tabular">{since(s.lastSeenAt)}</dd>
                  </div>
                  <div>
                    <dt className="font-medium">En geç bitiş</dt>
                    <dd className="tabular">{moment(s.expiresAt)}</dd>
                  </div>
                </dl>
                <div className="sm:w-28 sm:text-right">
                  {!s.current && (
                    <Button variant="ghost" size="sm" onClick={() => setEnding(s)}>
                      <LogOut /> Kapat
                    </Button>
                  )}
                </div>
              </li>
            );
          })}
        </ul>
      )}
      {ending && <EndSession s={ending} onClose={() => setEnding(null)} />}
    </Section>
  );
}
