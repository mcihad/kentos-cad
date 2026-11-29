// A professional's own page (docs/adr/9000 §2): their registration as an administrator checked it, and what they keep
// up to date themselves (office, phone, province, whether municipalities find them in their directory).
import { useQueryClient } from '@tanstack/react-query';
import { Link, createFileRoute } from '@tanstack/react-router';
import { KeyRound } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { meQuery } from '@/api/queries';
import { portal } from '@/api/portal';
import type { ProfessionalView } from '@/api/types';
import { FormFailure, useAppForm } from '@/components/form';
import { Fact, FormSection, Page, PageHeader } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { FieldGroup } from '@/components/ui/field';
import { ChamberCheck } from '@/features/pro/chamber-check';
import { useCatalog, useMe } from '@/hooks/use-session';
import { chamberOf, professionLabel, professionalStatus } from '@/lib/catalog';
import { messageOf } from '@/lib/errors';
import { initials, moment } from '@/lib/format';

export const Route = createFileRoute('/_app/mesleki/profil')({
  staticData: { crumb: 'Profil' },
  component: Profile,
});

function ContactForm({ p }: { p: ProfessionalView }) {
  const qc = useQueryClient();
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { officeName: p.officeName ?? '', phone: p.phone ?? '', province: p.province ?? '', listed: p.listed },
    validators: {
      onSubmit: z.object({ officeName: z.string(), phone: z.string(), province: z.string(), listed: z.boolean() }),
    },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        const me = await portal.editProfessional({
          officeName: v.officeName.trim() || null,
          phone: v.phone.trim() || null,
          province: v.province.trim() || null,
          listed: v.listed,
        });
        qc.setQueryData(meQuery.queryKey, me);
        toast.success('Profil kaydedildi.');
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <form
      noValidate
      onSubmit={(e) => {
        e.preventDefault();
        void form.handleSubmit();
      }}
    >
      <FormSection title="İletişim ve görünürlük" description="Belediyeler sizi bu bilgilerle tanır ve size ulaşır.">
        <div className="flex flex-col gap-6">
          <FieldGroup className="grid gap-5 sm:grid-cols-2">
            <form.AppField name="officeName">{(f) => <f.TextField label="Büro ya da şirket adı" className="sm:col-span-2" />}</form.AppField>
            <form.AppField name="phone">{(f) => <f.TextField label="Telefon" type="tel" />}</form.AppField>
            <form.AppField name="province">{(f) => <f.TextField label="İl" />}</form.AppField>
          </FieldGroup>
          <form.AppField name="listed">
            {(f) => (
              <f.SwitchField
                label="Belediyelerin meslek mensupları dizininde görüneyim"
                description="Kapalıyken belediyeler sizi yalnız aranızdaki dosyalardan görür; size iş aktarmak için bulamaz."
                className="bg-muted/30 rounded-lg border p-4"
              />
            )}
          </form.AppField>
          <FormFailure message={failure} />
          <div className="flex justify-end">
            <form.AppForm>
              <form.SubmitButton>Kaydet</form.SubmitButton>
            </form.AppForm>
          </div>
        </div>
      </FormSection>
    </form>
  );
}

function Profile() {
  const me = useMe();
  const catalog = useCatalog();
  const p = me.professional;
  if (!p) return null;
  const st = professionalStatus(catalog, p.status);
  return (
    <Page className="max-w-6xl">
      <PageHeader title="Profil" description="Meslek ve oda bilgileriniz platform yöneticisinin doğruladığı biçimde kalır; değiştirmek için yöneticiye başvurun." />
      <ChamberCheck />
      <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_360px]">
        <div className="flex min-w-0 flex-col gap-6">
          <ContactForm p={p} />
          <Card className="gap-4">
            <CardHeader>
              <CardTitle className="text-base">Parola ve oturumlar</CardTitle>
              <CardDescription>Parolanızı, açık oturumlarınızı, erişim anahtarlarınızı ve bildirim tercihlerinizi Hesabım sayfasından yönetirsiniz.</CardDescription>
            </CardHeader>
            <CardContent>
              <Button variant="outline" asChild>
                <Link to="/hesabim">
                  <KeyRound /> Hesabım
                </Link>
              </Button>
            </CardContent>
          </Card>
        </div>
        <Card className="gap-4">
          <CardHeader className="flex flex-row items-center gap-3">
            <Avatar className="size-12">
              <AvatarFallback>{initials(me.user.displayName)}</AvatarFallback>
            </Avatar>
            <div className="grid min-w-0 gap-1">
              <CardTitle className="truncate text-base">{me.user.displayName}</CardTitle>
              <span className="text-muted-foreground truncate text-sm">{me.user.email ?? p.email ?? ''}</span>
            </div>
          </CardHeader>
          <CardContent className="flex flex-col gap-3">
            <div>
              <StatusBadge tone={st.tone}>{st.label}</StatusBadge>
            </div>
            <dl className="divide-y">
              <Fact label="Meslek">{professionLabel(catalog, p.profession)}</Fact>
              <Fact label="Oda">{chamberOf(catalog, p.profession) || null}</Fact>
              <Fact label="Sicil no">
                <span className="tabular">{p.chamberNo}</span>
              </Fact>
              <Fact label="Giriş adı">{me.login}</Fact>
              <Fact label="Kayıt">{moment(p.createdAt)}</Fact>
              <Fact label="Doğrulama">{p.reviewedAt ? moment(p.reviewedAt) : 'Bekliyor'}</Fact>
            </dl>
            {p.statusNote && <p className="text-muted-foreground text-xs">Yönetici notu: {p.statusNote}</p>}
          </CardContent>
        </Card>
      </div>
    </Page>
  );
}
