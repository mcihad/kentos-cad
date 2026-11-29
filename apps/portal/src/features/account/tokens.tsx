// Personal access tokens (docs/adr/9000 §12): for scripts and AI agents to reach the API in the person's name. A token
// is shown once, when it is made; "Yalnız okur" changes nothing; a token makes no token and changes no password.
import { useQueryClient, useSuspenseQuery } from '@tanstack/react-query';
import { Check, Copy, KeyRound, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { tokensQuery } from '@/api/queries';
import { account } from '@/api/portal';
import type { ApiTokenCreated, ApiTokenView, TokenScope } from '@/api/types';
import { FormFailure, useAppForm } from '@/components/form';
import { ListEmpty } from '@/components/list-empty';
import { Section } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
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
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { messageOf } from '@/lib/errors';
import { moment, since } from '@/lib/format';

const SCOPE: Record<TokenScope, { tone: 'info' | 'warning'; label: string }> = {
  read: { tone: 'info', label: 'Yalnız okur' },
  write: { tone: 'warning', label: 'Okur ve yazar' },
};

/** The new token, shown this once, with what to do with it. */
function Reveal({ made, onClose }: { made: ApiTokenCreated; onClose: () => void }) {
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(made.token);
      setCopied(true);
      toast.success('Anahtar panoya kopyalandı.');
    } catch {
      toast.error('Pano kullanılamıyor; anahtarı seçip kopyalayın.');
    }
  };
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>Anahtarınız hazır</DialogTitle>
          <DialogDescription>Bu anahtar bir daha gösterilmeyecek. Şimdi kopyalayıp programın ya da ajanın ayarına koyun.</DialogDescription>
        </DialogHeader>
        <div className="flex flex-col gap-4">
          <div className="bg-muted/50 flex items-center gap-2 rounded-lg border p-2 pl-3">
            <code className="min-w-0 flex-1 font-mono text-xs break-all select-all">{made.token}</code>
            <Button variant="outline" size="sm" onClick={copy}>
              {copied ? <Check /> : <Copy />} {copied ? 'Kopyalandı' : 'Kopyala'}
            </Button>
          </div>
          <p className="text-muted-foreground text-sm">
            Her istekte <code className="bg-muted rounded px-1 font-mono text-xs">Authorization: Bearer &lt;anahtar&gt;</code> başlığıyla gönderilir. API’nin
            açıklaması{' '}
            <a href="/v1/openapi.json" target="_blank" rel="noopener" className="text-primary underline-offset-4 hover:underline">
              /v1/openapi.json
            </a>
            , yapay zekâ ajanları için kısa yol{' '}
            <a href="/v1/llms.txt" target="_blank" rel="noopener" className="text-primary underline-offset-4 hover:underline">
              /v1/llms.txt
            </a>
            .
          </p>
          <pre className="bg-muted overflow-x-auto rounded-lg p-3 font-mono text-xs">{`curl -H "Authorization: Bearer ${made.view.prefix}…" ${location.origin}/v1/me`}</pre>
        </div>
        <DialogFooter>
          <Button onClick={onClose}>Kopyaladım, kapat</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function Revoke({ t, onClose }: { t: ApiTokenView; onClose: () => void }) {
  const qc = useQueryClient();
  const [busy, setBusy] = useState(false);
  return (
    <AlertDialog open onOpenChange={(o) => !o && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>“{t.name}” geri alınsın mı?</AlertDialogTitle>
          <AlertDialogDescription>Bu anahtarı kullanan program ya da ajan hemen bağlanamaz olur.</AlertDialogDescription>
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
                await account.revokeToken(t.id);
                toast.success('Anahtar geri alındı.');
                onClose();
                await qc.invalidateQueries({ queryKey: tokensQuery.queryKey });
              } catch (err) {
                toast.error(messageOf(err));
                setBusy(false);
              }
            }}
          >
            Anahtarı geri al
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

function NewToken({ onMade }: { onMade: (t: ApiTokenCreated) => void }) {
  const qc = useQueryClient();
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { name: '', scope: 'read' as string, days: '30' },
    validators: { onSubmit: z.object({ name: z.string().trim().min(1, 'Anahtara bir ad verin.').max(80), scope: z.string(), days: z.string() }) },
    onSubmit: async ({ value: v, formApi }) => {
      setFailure(null);
      try {
        const made = await account.createToken(v.name.trim(), v.scope as TokenScope, Number(v.days));
        formApi.reset();
        await qc.invalidateQueries({ queryKey: tokensQuery.queryKey });
        onMade(made);
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <form
      noValidate
      className="bg-muted/20 flex flex-col gap-4 border-t px-5 py-5"
      onSubmit={(e) => {
        e.preventDefault();
        void form.handleSubmit();
      }}
    >
      <div className="text-sm font-medium">Yeni anahtar</div>
      <FieldGroup className="grid gap-4 sm:grid-cols-[minmax(0,1fr)_180px_150px]">
        <form.AppField name="name">{(f) => <f.TextField label="Adı" placeholder="Rapor ajanı, yedekleme betiği…" maxLength={80} />}</form.AppField>
        <form.AppField name="scope">
          {(f) => (
            <f.SelectField
              label="Yetkisi"
              options={[
                { value: 'read', label: 'Yalnız okur' },
                { value: 'write', label: 'Okur ve yazar' },
              ]}
            />
          )}
        </form.AppField>
        <form.AppField name="days">
          {(f) => (
            <f.SelectField
              label="Geçerlilik"
              options={[
                { value: '7', label: '7 gün' },
                { value: '30', label: '30 gün' },
                { value: '90', label: '90 gün' },
                { value: '365', label: '1 yıl' },
              ]}
            />
          )}
        </form.AppField>
      </FieldGroup>
      <FormFailure message={failure} />
      <div>
        <form.AppForm>
          <form.SubmitButton>
            <KeyRound /> Anahtar oluştur
          </form.SubmitButton>
        </form.AppForm>
      </div>
    </form>
  );
}

export function Tokens() {
  const list = useSuspenseQuery(tokensQuery).data;
  const [made, setMade] = useState<ApiTokenCreated | null>(null);
  const [revoking, setRevoking] = useState<ApiTokenView | null>(null);
  return (
    <Section
      title="Erişim anahtarları"
      description="Betiklerin ve yapay zekâ ajanlarının sizin adınıza API’ye bağlanması için. “Yalnız okur” anahtarı hiçbir şeyi değiştiremez; anahtar yeni anahtar üretemez, parolanızı değiştiremez. En çok 20 anahtar."
    >
      {list.length === 0 ? (
        <ListEmpty icon={KeyRound} title="Anahtarınız yok" description="Bir betiğe ya da yapay zekâ ajanına API erişimi vermek için aşağıdan oluşturun." />
      ) : (
        <ul className="divide-y">
          {list.map((t) => (
            <li key={t.id} className="flex flex-col gap-3 px-5 py-4 sm:flex-row sm:items-center">
              <div className="flex min-w-0 flex-1 items-center gap-3">
                <span className="bg-muted text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg">
                  <KeyRound className="size-4" />
                </span>
                <div className="grid min-w-0 gap-0.5">
                  <span className="truncate text-sm font-medium">{t.name}</span>
                  <span className="text-muted-foreground font-mono text-xs">{t.prefix}…</span>
                </div>
              </div>
              <StatusBadge tone={SCOPE[t.scope].tone} dot={false}>
                {SCOPE[t.scope].label}
              </StatusBadge>
              <dl className="text-muted-foreground grid grid-cols-2 gap-4 text-xs sm:w-64">
                <div>
                  <dt className="font-medium">Son kullanım</dt>
                  <dd className="tabular">{t.lastUsedAt ? since(t.lastUsedAt) : 'Hiç'}</dd>
                </div>
                <div>
                  <dt className="font-medium">Bitiş</dt>
                  <dd className="tabular">{moment(t.expiresAt)}</dd>
                </div>
              </dl>
              <Button variant="ghost" size="sm" onClick={() => setRevoking(t)}>
                <Trash2 /> Geri al
              </Button>
            </li>
          ))}
        </ul>
      )}
      <NewToken onMade={setMade} />
      {made && <Reveal made={made} onClose={() => setMade(null)} />}
      {revoking && <Revoke t={revoking} onClose={() => setRevoking(null)} />}
    </Section>
  );
}
