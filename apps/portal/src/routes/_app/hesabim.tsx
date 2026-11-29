// The account itself (docs/adr/9000 §12), the same for everyone on the portal: the sessions open on browsers and
// devices, the password, how notifications also reach the person, the access tokens a script or an AI agent signs in
// with, e-signing, the API. One part at a time, the part in the address (`bolum`).
import { Link, createFileRoute } from '@tanstack/react-router';
import { Bell, FileJson, FileSignature, KeyRound, LockKeyhole, MonitorSmartphone, Terminal } from 'lucide-react';
import { z } from 'zod';
import { notificationSettingsQuery, sessionsQuery, tokensQuery } from '@/api/queries';
import { Page, PageHeader, Section } from '@/components/page';
import { ESign } from '@/features/account/esign';
import { NotificationPreferences } from '@/features/account/notification-settings';
import { PasswordForm } from '@/features/account/password';
import { Sessions } from '@/features/account/sessions';
import { Tokens } from '@/features/account/tokens';
import { useMe } from '@/hooks/use-session';
import { cn } from '@/lib/utils';

const PARTS = ['oturumlar', 'parola', 'bildirim', 'anahtarlar', 'e-imza', 'api'] as const;
type Part = (typeof PARTS)[number];

export const Route = createFileRoute('/_app/hesabim')({
  validateSearch: z.object({ bolum: z.enum(PARTS).optional().catch(undefined) }),
  loaderDeps: ({ search }) => ({ part: search.bolum ?? 'oturumlar' }),
  loader: ({ context, deps }) => {
    const q = context.queryClient;
    if (deps.part === 'oturumlar') return q.ensureQueryData(sessionsQuery);
    if (deps.part === 'bildirim') return q.ensureQueryData(notificationSettingsQuery);
    if (deps.part === 'anahtarlar') return q.ensureQueryData(tokensQuery);
    return undefined;
  },
  staticData: { crumb: 'Hesabım' },
  component: AccountPage,
});

const NAV: { part: Part; label: string; icon: typeof Bell }[] = [
  { part: 'oturumlar', label: 'Oturumlar', icon: MonitorSmartphone },
  { part: 'parola', label: 'Parola', icon: LockKeyhole },
  { part: 'bildirim', label: 'Bildirimler', icon: Bell },
  { part: 'anahtarlar', label: 'Erişim anahtarları', icon: KeyRound },
  { part: 'e-imza', label: 'E-imza', icon: FileSignature },
  { part: 'api', label: 'API', icon: Terminal },
];

function Api() {
  return (
    <Section title="API" description="Masaüstü, mobil uygulama ve ajanlar aynı API’yi kullanır. Uçların tamamı, gövdeleri ve hataları makinenin okuyacağı biçimde:">
      <ul className="divide-y">
        <li>
          <a href="/v1/openapi.json" target="_blank" rel="noopener" className="hover:bg-muted/50 flex items-center gap-3 px-5 py-4 transition-colors">
            <span className="bg-muted text-muted-foreground flex size-10 items-center justify-center rounded-lg">
              <FileJson className="size-4" />
            </span>
            <span className="grid">
              <span className="text-sm font-medium">OpenAPI 3.1 açıklaması</span>
              <span className="text-muted-foreground font-mono text-xs">/v1/openapi.json</span>
            </span>
          </a>
        </li>
        <li>
          <a href="/v1/llms.txt" target="_blank" rel="noopener" className="hover:bg-muted/50 flex items-center gap-3 px-5 py-4 transition-colors">
            <span className="bg-muted text-muted-foreground flex size-10 items-center justify-center rounded-lg">
              <Terminal className="size-4" />
            </span>
            <span className="grid">
              <span className="text-sm font-medium">Yapay zekâ ajanları için kısa yol</span>
              <span className="text-muted-foreground font-mono text-xs">/v1/llms.txt</span>
            </span>
          </a>
        </li>
      </ul>
    </Section>
  );
}

function AccountPage() {
  const me = useMe();
  const part = Route.useSearch().bolum ?? 'oturumlar';
  return (
    <Page className="max-w-6xl">
      <PageHeader
        title="Hesabım"
        description={`${me.user.displayName}${me.login ? ` (${me.login})` : ''}: parolanız, giriş yaptığınız tarayıcı ve cihazlar, programların ve yapay zekâ ajanlarının anahtarları, e-imza.`}
      />
      <div className="grid items-start gap-6 md:grid-cols-[220px_minmax(0,1fr)]">
        <nav aria-label="Hesap bölümleri" className="-mx-4 overflow-x-auto px-4 md:sticky md:top-20 md:mx-0 md:px-0">
          <ul className="flex gap-1 md:flex-col">
            {NAV.map((n) => (
              <li key={n.part}>
                <Link
                  to="/hesabim"
                  search={{ bolum: n.part === 'oturumlar' ? undefined : n.part }}
                  className={cn(
                    'flex items-center gap-2.5 rounded-md px-3 py-2 text-sm whitespace-nowrap transition-colors',
                    part === n.part ? 'bg-muted text-foreground font-medium' : 'text-muted-foreground hover:bg-muted/60 hover:text-foreground',
                  )}
                  aria-current={part === n.part ? 'page' : undefined}
                >
                  <n.icon className="size-4" />
                  {n.label}
                </Link>
              </li>
            ))}
          </ul>
        </nav>
        <div className="min-w-0">
          {part === 'oturumlar' && <Sessions />}
          {part === 'parola' && <PasswordForm />}
          {part === 'bildirim' && <NotificationPreferences />}
          {part === 'anahtarlar' && <Tokens />}
          {part === 'e-imza' && <ESign />}
          {part === 'api' && <Api />}
        </div>
      </div>
    </Page>
  );
}
