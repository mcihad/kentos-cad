// The platform's settings (docs/adr/9000 §3, §13, §19, §21): whether professionals may sign up, the notification
// channels, the holidays the legal deadlines are counted over, and the retention of personal data. Every change goes
// into the audit record.
import { useQueryClient, useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { Info } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { platformSettingsQuery } from '@/api/queries';
import { platform } from '@/api/portal';
import type { PlatformSettings } from '@/api/types';
import { FormFailure, useAppForm } from '@/components/form';
import { FormSection, Page, PageHeader } from '@/components/page';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { FieldDescription, FieldGroup } from '@/components/ui/field';
import { Holidays } from '@/features/admin/holidays';
import { Retention } from '@/features/admin/retention';
import { messageOf } from '@/lib/errors';

export const Route = createFileRoute('/_app/sistem/ayarlar')({
  loader: ({ context }) => context.queryClient.ensureQueryData(platformSettingsQuery),
  staticData: { crumb: 'Platform ayarları' },
  component: PlatformSettingsPage,
});

const WAY: Record<string, string> = {
  sendmail: 'sunucunun e-posta programıyla (sendmail)',
  webhook: 'kurumun ağ geçidine imzalı istekle',
  folder: 'klasöre dosya olarak',
};

function channel(way: string | null | undefined, mail: boolean): string {
  if (way) return `Bu sunucu ${mail ? 'e-postayı' : 'SMS’i'} ${WAY[way] ?? way} gönderir.`;
  return `Bu sunucuda ${mail ? 'e-posta' : 'SMS'} gönderimi kurulmamış (KENTOS_${mail ? 'MAIL' : 'SMS'}_TRANSPORT): açılsa da ileti gitmez.`;
}

function SettingsForms({ s }: { s: PlatformSettings }) {
  const qc = useQueryClient();
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { signupOpen: s.signupOpen, emailNotifications: s.emailNotifications, smsNotifications: s.smsNotifications },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        const saved = await platform.setSettings(v);
        qc.setQueryData(platformSettingsQuery.queryKey, saved);
        await qc.invalidateQueries({ queryKey: ['platform', 'summary'] });
        toast.success('Platform ayarları kaydedildi.');
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <form
      noValidate
      className="flex flex-col gap-6"
      onSubmit={(e) => {
        e.preventDefault();
        void form.handleSubmit();
      }}
    >
      <FormSection title="Meslek mensubu kaydı">
        <form.AppField name="signupOpen">
          {(f) => (
            <f.SwitchField
              label="Meslek mensupları kendi hesaplarını açabilsin"
              description="Açıkken giriş sayfasında “Meslek mensubu olarak kayıt olun” görünür. Açılan hesap doğrulanana kadar başvuru gönderemez, iş alamaz; e-postası da doğrulanmış sayılmaz."
            />
          )}
        </form.AppField>
      </FormSection>
      <FormSection title="Bildirim kanalları" description="Kişiler kendi tercihlerini Hesabım sayfasından seçer: e-posta yalnız doğrulanmış adrese, SMS yalnız numarasını verip açana gider.">
        <FieldGroup>
          <form.AppField name="emailNotifications">{(f) => <f.SwitchField label="Bildirimler e-posta ile de gitsin" description={channel(s.emailTransport, true)} />}</form.AppField>
          <form.AppField name="smsNotifications">{(f) => <f.SwitchField label="Bildirimler SMS ile de gitsin" description={channel(s.smsTransport, false)} />}</form.AppField>
        </FieldGroup>
      </FormSection>
      <FormFailure message={failure} />
      <div className="flex justify-end">
        <form.AppForm>
          <form.SubmitButton>Ayarları kaydet</form.SubmitButton>
        </form.AppForm>
      </div>
    </form>
  );
}

function PlatformSettingsPage() {
  const s = useSuspenseQuery(platformSettingsQuery).data;
  return (
    <Page className="max-w-6xl">
      <PageHeader title="Platform ayarları" description="Bütün kurumlar için geçerli ayarlar. Her değişiklik denetim kaydına geçer." />
      <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_340px]">
        <SettingsForms key={JSON.stringify(s)} s={s} />
        <Alert>
          <Info />
          <AlertTitle>Giriş</AlertTitle>
          <AlertDescription>
            <p>Şimdilik yerel hesaplarla giriş yapılıyor (giriş adı ve parola).</p>
            <FieldDescription className="mt-1">Kurumun kendi kimlik sunucusuyla giriş (OpenID Connect) sunucuda hazır; portala sonraki adımda eklenecek.</FieldDescription>
          </AlertDescription>
        </Alert>
      </div>
      <div className="grid items-start gap-6 xl:grid-cols-2">
        <Holidays />
        <Retention />
      </div>
    </Page>
  );
}
