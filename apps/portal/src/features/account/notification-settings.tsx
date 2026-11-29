// How the account's notifications also reach it (docs/adr/9000 §13): e-mail, SMS with a number, as the platform offers
// them; and what reached it lately, with the reason a delivery failed.
import { useQueryClient, useSuspenseQuery } from '@tanstack/react-query';
import { Mail, MessageSquare } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { notificationSettingsQuery } from '@/api/queries';
import { account } from '@/api/portal';
import type { NotificationSettings as Settings } from '@/api/types';
import { FormFailure, useAppForm } from '@/components/form';
import { FormSection, Section } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { FieldGroup } from '@/components/ui/field';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { messageOf } from '@/lib/errors';
import { since } from '@/lib/format';

const DELIVERY: Record<string, { tone: 'success' | 'info' | 'danger'; label: string }> = {
  sent: { tone: 'success', label: 'Gönderildi' },
  pending: { tone: 'info', label: 'Bekliyor' },
  failed: { tone: 'danger', label: 'Gönderilemedi' },
};

function emailText(n: Settings): string {
  if (!n.emailOffered) return 'Sistem yöneticisi e-posta bildirimini açmamış.';
  if (!n.emailAddress) return 'Hesabınızda e-posta adresi yok.';
  return n.emailVerified ? `${n.emailAddress} adresine.` : `${n.emailAddress} henüz doğrulanmadı; doğrulanana kadar e-posta gitmez.`;
}

function SettingsForm({ n }: { n: Settings }) {
  const qc = useQueryClient();
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { email: n.email, sms: n.sms, phone: n.phone ?? '' },
    validators: {
      onSubmit: z
        .object({ email: z.boolean(), sms: z.boolean(), phone: z.string() })
        .refine((v) => !v.sms || v.phone.trim().length > 0, { message: 'SMS için cep telefonu numaranızı yazın.', path: ['phone'] }),
    },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        const saved = await account.setNotificationSettings({ email: v.email, sms: v.sms, phone: v.phone.trim() || null });
        qc.setQueryData(notificationSettingsQuery.queryKey, saved);
        toast.success('Bildirim tercihleriniz kaydedildi.');
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  const offered = n.emailOffered || n.smsOffered;
  return (
    <form
      noValidate
      onSubmit={(e) => {
        e.preventDefault();
        void form.handleSubmit();
      }}
    >
      <FormSection title="Bildirim tercihleri" description={offered ? 'Portaldaki bildirimler her zaman gelir; e-posta ve SMS isteğe bağlı.' : 'Bildirimler yalnız portalda görünür.'}>
        <div className="flex max-w-xl flex-col gap-5">
          <FieldGroup>
            <form.AppField name="email">
              {(f) => <f.SwitchField label="Bildirimler e-posta ile de gelsin" description={emailText(n)} disabled={!n.emailOffered} />}
            </form.AppField>
            <form.AppField name="sms">
              {(f) => (
                <f.SwitchField
                  label="Bildirimler SMS ile de gelsin"
                  description={n.smsOffered ? 'Kısa bir ileti ve dosyanın bağlantısı.' : 'Sistem yöneticisi SMS bildirimini açmamış.'}
                  disabled={!n.smsOffered}
                />
              )}
            </form.AppField>
            <form.AppField name="phone">
              {(f) => <f.TextField label="Cep telefonu" type="tel" placeholder="0532 123 45 67" autoComplete="tel" description="SMS için gerekir." />}
            </form.AppField>
          </FieldGroup>
          <FormFailure message={failure} />
          <div>
            <form.AppForm>
              <form.SubmitButton>Kaydet</form.SubmitButton>
            </form.AppForm>
          </div>
        </div>
      </FormSection>
    </form>
  );
}

export function NotificationPreferences() {
  const n = useSuspenseQuery(notificationSettingsQuery).data;
  return (
    <div className="flex flex-col gap-6">
      <SettingsForm n={n} />
      {n.recent.length > 0 && (
        <Section title="Son gönderilenler" description="E-posta ve SMS ile size giden son bildirimler.">
          <ul className="divide-y">
            {n.recent.slice(0, 8).map((d, i) => {
              const st = DELIVERY[d.state] ?? { tone: 'info' as const, label: d.state };
              const Icon = d.channel === 'sms' ? MessageSquare : Mail;
              const badge = <StatusBadge tone={st.tone}>{st.label}</StatusBadge>;
              return (
                <li key={`${d.createdAt}-${i}`} className="flex items-center gap-3 px-5 py-3">
                  <Icon className="text-muted-foreground size-4 shrink-0" />
                  <span className="min-w-0 flex-1 truncate text-sm">{d.title}</span>
                  <span className="text-muted-foreground tabular shrink-0 text-xs">{since(d.sentAt ?? d.createdAt)}</span>
                  {d.lastError ? (
                    <Tooltip>
                      <TooltipTrigger asChild>
                        <span>{badge}</span>
                      </TooltipTrigger>
                      <TooltipContent className="max-w-xs">{d.lastError}</TooltipContent>
                    </Tooltip>
                  ) : (
                    badge
                  )}
                </li>
              );
            })}
          </ul>
        </Section>
      )}
    </div>
  );
}
