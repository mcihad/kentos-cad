// A professional opening their account (docs/adr/9000 §5, §20): their profession, chamber number and office, then the
// account itself. The form's ticket and a field people do not see keep machines out; the platform's administrators
// check the chamber number before the account may send applications.
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { Link, createFileRoute, useRouter } from '@tanstack/react-router';
import { CircleAlert, DoorClosed, UserPlus } from 'lucide-react';
import { useState } from 'react';
import { z } from 'zod';
import { ApiError } from '@/api/client';
import { catalogQuery, meQuery, signupInfoQuery } from '@/api/queries';
import { portal } from '@/api/portal';
import type { Profession } from '@/api/types';
import { AuthLayout } from '@/components/auth-layout';
import { useAppForm } from '@/components/form';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { FieldGroup, FieldLegend, FieldSeparator, FieldSet } from '@/components/ui/field';
import { chamberOf } from '@/lib/catalog';
import { messageOf } from '@/lib/errors';

export const Route = createFileRoute('/kayit')({
  loader: ({ context }) =>
    Promise.all([context.queryClient.ensureQueryData(signupInfoQuery), context.queryClient.prefetchQuery(catalogQuery)]),
  component: SignupPage,
});

const LOGIN = /^[a-z0-9._@-]{3,64}$/;

const schema = z
  .object({
    profession: z.string().min(1, 'Mesleğinizi seçin.'),
    chamberNo: z.string().trim().min(1, 'Oda sicil numaranızı yazın.'),
    officeName: z.string(),
    province: z.string(),
    displayName: z.string().trim().min(3, 'Adınızı ve soyadınızı yazın.'),
    email: z.string().trim().email('Geçerli bir e-posta adresi yazın.'),
    phone: z.string(),
    login: z.string().trim().regex(LOGIN, 'Küçük harf, rakam ve . _ - @ ile en az 3 karakter.'),
    password: z.string().min(10, 'Parola en az 10 karakter olmalı.'),
    password2: z.string(),
    website: z.string(),
  })
  .refine((v) => v.password === v.password2, { message: 'Parolalar aynı değil.', path: ['password2'] });

function SignupPage() {
  const router = useRouter();
  const client = useQueryClient();
  const info = useQuery(signupInfoQuery).data;
  const catalog = useQuery(catalogQuery).data;
  const [ticket, setTicket] = useState<string | null>(info?.ticket ?? null);
  const [failure, setFailure] = useState<string | null>(null);

  const form = useAppForm({
    defaultValues: {
      profession: '',
      chamberNo: '',
      officeName: '',
      province: '',
      displayName: '',
      email: '',
      phone: '',
      login: '',
      password: '',
      password2: '',
      website: '',
    },
    validators: { onSubmit: schema },
    onSubmit: async ({ value }) => {
      setFailure(null);
      const blank = (s: string) => (s.trim() ? s.trim() : null);
      try {
        const me = await portal.signUp({
          login: value.login.trim(),
          password: value.password,
          displayName: value.displayName.trim(),
          email: value.email.trim(),
          profession: value.profession as Profession,
          chamberNo: value.chamberNo.trim(),
          officeName: blank(value.officeName),
          phone: blank(value.phone),
          province: blank(value.province),
          ticket,
          website: blank(value.website),
        });
        client.setQueryData(meQuery.queryKey, me);
        router.history.push('/mesleki');
      } catch (e) {
        // A used or old ticket: the next try takes a new one.
        if (e instanceof ApiError && e.path === 'ticket') {
          const fresh = await portal.signupInfo().catch(() => null);
          setTicket(fresh?.ticket ?? ticket);
        }
        setFailure(messageOf(e));
      }
    },
  });

  if (info && !info.open) {
    return (
      <AuthLayout>
        <Empty className="border">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <DoorClosed />
            </EmptyMedia>
            <EmptyTitle>Kayıt şu an kapalı</EmptyTitle>
            <EmptyDescription>Platform yöneticileri yeni hesap açılmasını geçici olarak durdurdu. Daha sonra yeniden deneyin.</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <Button variant="outline" asChild>
              <Link to="/giris">Oturum açma sayfasına dön</Link>
            </Button>
          </EmptyContent>
        </Empty>
      </AuthLayout>
    );
  }

  const professions = (catalog?.professions ?? []).map((p) => ({ value: p.code, label: p.label }));

  return (
    <AuthLayout wide>
      <form
        className="flex flex-col gap-6"
        noValidate
        onSubmit={(e) => {
          e.preventDefault();
          void form.handleSubmit();
        }}
      >
        <div className="flex flex-col gap-1.5">
          <h1 className="text-2xl font-semibold tracking-tight">Meslek mensubu hesabı açın</h1>
          <p className="text-muted-foreground text-sm">
            Belediyelere başvuru göndermek ve size aktarılan işleri almak için. Oda kaydınız doğrulandıktan sonra başvuru
            gönderebilirsiniz.
          </p>
        </div>
        {failure && (
          <Alert variant="destructive">
            <CircleAlert />
            <AlertTitle>Hesap açılamadı</AlertTitle>
            <AlertDescription>{failure}</AlertDescription>
          </Alert>
        )}
        <FieldSet>
          <FieldLegend>Mesleğiniz</FieldLegend>
          <FieldGroup className="grid gap-5 md:grid-cols-2">
            <form.Subscribe selector={(s) => s.values.profession}>
              {(profession) => (
                <form.AppField name="profession">
                  {(f) => (
                    <f.SelectField
                      label="Meslek"
                      required
                      options={professions}
                      description={profession ? `Oda: ${chamberOf(catalog, profession as Profession)}` : 'Odanız mesleğinize göre yazılır.'}
                    />
                  )}
                </form.AppField>
              )}
            </form.Subscribe>
            <form.AppField name="chamberNo">
              {(f) => <f.TextField label="Oda sicil numarası" required description="Odanın kayıtlarıyla karşılaştırılır." />}
            </form.AppField>
            <form.AppField name="officeName">{(f) => <f.TextField label="Büro ya da şirket adı" />}</form.AppField>
            <form.AppField name="province">{(f) => <f.TextField label="İl" autoComplete="address-level1" />}</form.AppField>
          </FieldGroup>
        </FieldSet>
        <FieldSeparator />
        <FieldSet>
          <FieldLegend>Hesabınız</FieldLegend>
          <FieldGroup className="grid gap-5 md:grid-cols-2">
            <form.AppField name="displayName">
              {(f) => <f.TextField label="Ad soyad" autoComplete="name" required />}
            </form.AppField>
            <form.AppField name="email">
              {(f) => <f.TextField label="E-posta" type="email" autoComplete="email" required />}
            </form.AppField>
            <form.AppField name="phone">
              {(f) => <f.TextField label="Telefon" type="tel" autoComplete="tel" placeholder="05xx xxx xx xx" />}
            </form.AppField>
            <form.AppField name="login">
              {(f) => <f.TextField label="Giriş adı" autoComplete="username" required description="Küçük harf, rakam, . _ - @" />}
            </form.AppField>
            <form.AppField name="password">
              {(f) => <f.TextField label="Parola" type="password" autoComplete="new-password" required description="En az 10 karakter." />}
            </form.AppField>
            <form.AppField name="password2">
              {(f) => <f.TextField label="Parola (yeniden)" type="password" autoComplete="new-password" required />}
            </form.AppField>
          </FieldGroup>
        </FieldSet>
        {/* People do not see this field; a machine that fills it is refused (docs/adr/9000 §20). */}
        <div aria-hidden="true" className="absolute -left-[9999px] h-0 w-0 overflow-hidden">
          <form.Field name="website">
            {(f) => (
              <label>
                Web sitesi
                <input tabIndex={-1} autoComplete="off" value={f.state.value} onChange={(e) => f.handleChange(e.target.value)} />
              </label>
            )}
          </form.Field>
        </div>
        <div className="flex flex-col-reverse items-center gap-3 sm:flex-row sm:justify-between">
          <p className="text-muted-foreground text-sm">
            Hesabınız var mı?{' '}
            <Link to="/giris" className="text-foreground font-medium underline underline-offset-4">
              Oturum açın
            </Link>
          </p>
          <form.AppForm>
            <form.SubmitButton className="w-full sm:w-auto">
              <UserPlus /> Hesabı aç
            </form.SubmitButton>
          </form.AppForm>
        </div>
      </form>
    </AuthLayout>
  );
}
