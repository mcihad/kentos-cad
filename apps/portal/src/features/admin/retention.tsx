// Kişisel verilerin saklanması (docs/adr/9000 §21): the periods, the runs of the periodic destruction and a run by
// hand. What is destroyed and what is only archived is the server's rule.
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { Play } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { retentionQuery } from '@/api/queries';
import { platform } from '@/api/portal';
import type { RetentionPage } from '@/api/types';
import { FormFailure, useAppForm } from '@/components/form';
import { Section } from '@/components/page';
import { Badge } from '@/components/reui/badge';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { messageOf } from '@/lib/errors';
import { moment } from '@/lib/format';

const days = z.string().regex(/^\d+$/, 'Gün sayısını yazın.');

function RetentionForm({ page }: { page: RetentionPage }) {
  const qc = useQueryClient();
  const [failure, setFailure] = useState<string | null>(null);
  const [running, setRunning] = useState(false);
  const s = page.settings;
  const form = useAppForm({
    defaultValues: {
      archiveAfterDays: String(s.archiveAfterDays),
      draftKeepDays: String(s.draftKeepDays),
      notificationKeepDays: String(s.notificationKeepDays),
      technicalKeepDays: String(s.technicalKeepDays),
    },
    validators: { onSubmit: z.object({ archiveAfterDays: days, draftKeepDays: days, notificationKeepDays: days, technicalKeepDays: days }) },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        const saved = await platform.setRetention({
          archiveAfterDays: Number(v.archiveAfterDays),
          draftKeepDays: Number(v.draftKeepDays),
          notificationKeepDays: Number(v.notificationKeepDays),
          technicalKeepDays: Number(v.technicalKeepDays),
        });
        qc.setQueryData(retentionQuery.queryKey, saved);
        toast.success('Saklama süreleri kaydedildi.');
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  const run = async () => {
    setRunning(true);
    try {
      const r = await platform.runRetention();
      toast.success(`Periyodik imha çalıştı: ${r.archived} arşiv, ${r.draftsDeleted} taslak, ${r.notificationsDeleted} bildirim.`);
      await qc.invalidateQueries({ queryKey: retentionQuery.queryKey });
    } catch (e) {
      toast.error(messageOf(e));
    } finally {
      setRunning(false);
    }
  };
  const field = (name: 'archiveAfterDays' | 'draftKeepDays' | 'notificationKeepDays' | 'technicalKeepDays', label: string, description: string) => (
    <form.AppField name={name}>{(f) => <f.TextField label={label} inputMode="numeric" inputClassName="tabular" description={description} />}</form.AppField>
  );
  return (
    <form
      noValidate
      className="flex flex-col gap-5"
      onSubmit={(e) => {
        e.preventDefault();
        void form.handleSubmit();
      }}
    >
      <FieldGroup className="grid gap-5 sm:grid-cols-2">
        {field('archiveAfterDays', 'Kapanan dosya arşive (gün)', 'Bu kadar gün sonra geçer; silinmez, idari kayıttır.')}
        {field('draftKeepDays', 'Gönderilmemiş taslak (gün)', 'Bu kadar gün dokunulmazsa belgeleriyle imha edilir.')}
        {field('notificationKeepDays', 'Bildirimler (gün)', 'Bundan eskisi imha edilir.')}
        {field('technicalKeepDays', 'Teknik kayıtlar (gün)', 'Giden e-posta / SMS kayıtları, imza bırakmamış imza istekleri.')}
      </FieldGroup>
      <FormFailure message={failure} />
      <div className="flex flex-wrap gap-2">
        <form.AppForm>
          <form.SubmitButton>Kaydet</form.SubmitButton>
        </form.AppForm>
        <Button type="button" variant="outline" onClick={() => void run()} disabled={running}>
          {running ? <Spinner /> : <Play />} Şimdi çalıştır
        </Button>
      </div>
    </form>
  );
}

export function Retention() {
  const page = useQuery(retentionQuery);
  return (
    <Section
      title="Kişisel verilerin saklanması"
      description="Sunucu periyodik imhayı her gün çalıştırır (KVKK Yönetmeliği m.11: iki periyodik imha arası en çok 6 ay). Her çalışma aşağıdaki kayda geçer; kayıtlar saklanır."
    >
      <div className="flex flex-col gap-5 p-5">
        {page.isPending ? (
          <Skeleton className="h-48 w-full" />
        ) : page.isError ? (
          <p className="text-muted-foreground text-sm">{messageOf(page.error)}</p>
        ) : (
          <>
            <RetentionForm key={JSON.stringify(page.data.settings)} page={page.data} />
            <div className="flex flex-col gap-2">
              <div className="text-sm font-medium">Son çalışmalar</div>
              {page.data.runs.length === 0 ? (
                <p className="text-muted-foreground text-sm">Henüz çalışmadı; sunucu açıldıktan bir saat sonra ilk kez çalışır.</p>
              ) : (
                <ul className="divide-y rounded-lg border">
                  {page.data.runs.slice(0, 8).map((r) => (
                    <li key={r.id} className="flex flex-col gap-1 px-4 py-2.5 sm:flex-row sm:items-center sm:gap-3">
                      <span className="tabular w-36 shrink-0 text-sm">{moment(r.at)}</span>
                      {r.trigger === 'schedule' ? (
                        <Badge variant="secondary" radius="full">
                          Günlük
                        </Badge>
                      ) : (
                        <Badge variant="info-light" radius="full">
                          {r.actorName ?? 'Elle'}
                        </Badge>
                      )}
                      <span className="text-muted-foreground text-xs sm:ml-auto">
                        {r.archived} arşiv · {r.draftsDeleted} taslak ({r.filesDeleted} belge) · {r.notificationsDeleted} bildirim · {r.deliveriesDeleted + r.signingRequestsDeleted} teknik
                      </span>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          </>
        )}
      </div>
    </Section>
  );
}
