// An organisation's settings as its owners and admins keep them (docs/adr/9000 §3): whether a municipality takes
// applications through the portal and of which kinds, and how professionals reach it. Its name, category and seats are
// the platform's to change.
import { useQueryClient, useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { Building2 } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { orgPortalQuery } from '@/api/queries';
import { organization } from '@/api/portal';
import type { OrganizationPortal } from '@/api/types';
import { FormFailure, useAppForm } from '@/components/form';
import { Fact, FormSection, Page, PageHeader } from '@/components/page';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { useCatalog } from '@/hooks/use-session';
import { categoryLabel, kindsOf, roleLabel } from '@/lib/catalog';
import { isOrgAdmin } from '@/lib/contexts';
import { AccessError, messageOf } from '@/lib/errors';

export const Route = createFileRoute('/_app/kurum/$slug/ayarlar')({
  beforeLoad: ({ context }) => {
    if (!isOrgAdmin(context.org)) throw new AccessError('Yetkiniz yok', 'Kurum ayarlarını kurumun sahipleri ve yöneticileri değiştirir.');
  },
  staticData: { crumb: 'Kurum ayarları' },
  loader: ({ context }) => context.queryClient.ensureQueryData(orgPortalQuery(context.org.tenantId)),
  component: Settings,
});

function Settings() {
  const { org } = Route.useRouteContext();
  const p = useSuspenseQuery(orgPortalQuery(org.tenantId)).data;
  return (
    <Page className="max-w-6xl">
      <PageHeader title="Kurum ayarları" description="Kurumun adını, türünü ve koltuklarını sistem yönetimi değiştirir; buradakileri siz." />
      <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_320px]">
        <SettingsForm p={p} />
        <Card className="gap-3 lg:sticky lg:top-20">
          <CardHeader className="flex flex-row items-center gap-3">
            <span className="bg-primary/10 text-primary flex size-10 items-center justify-center rounded-lg">
              <Building2 className="size-5" />
            </span>
            <div className="grid">
              <CardTitle className="text-base">{p.name}</CardTitle>
              <span className="text-muted-foreground text-sm">{categoryLabel(p.category)}</span>
            </div>
          </CardHeader>
          <CardContent>
            <dl className="divide-y">
              <Fact label="Kısa ad">
                <span className="font-mono text-xs">{p.slug}</span>
              </Fact>
              <Fact label="Yer">{[p.district, p.province].filter(Boolean).join(', ') || null}</Fact>
              <Fact label="Koltuk">
                <span className="tabular">
                  {p.seatsUsed} / {p.seatLimit}
                </span>
              </Fact>
              <Fact label="Rolünüz">{roleLabel(p.role)}</Fact>
            </dl>
          </CardContent>
        </Card>
      </div>
    </Page>
  );
}

function SettingsForm({ p }: { p: OrganizationPortal }) {
  const catalog = useCatalog();
  const qc = useQueryClient();
  const [failure, setFailure] = useState<string | null>(null);
  const municipality = p.category === 'municipality';
  const kinds = kindsOf(catalog, 'application');
  const all = kinds.map((k) => k.code);
  const form = useAppForm({
    defaultValues: {
      acceptsApplications: p.acceptsApplications,
      // None listed means every kind.
      applicationKinds: p.applicationKinds.length ? p.applicationKinds : all,
      contactEmail: p.contactEmail ?? '',
      contactPhone: p.contactPhone ?? '',
      address: p.address ?? '',
    },
    validators: {
      onSubmit: z.object({
        acceptsApplications: z.boolean(),
        applicationKinds: z.array(z.string()),
        contactEmail: z.union([z.literal(''), z.email('Geçerli bir e-posta yazın.')]),
        contactPhone: z.string(),
        address: z.string(),
      }),
    },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      if (municipality && v.acceptsApplications && v.applicationKinds.length === 0) {
        setFailure('Başvuru alınacaksa en az bir tür seçin.');
        return;
      }
      try {
        const saved = await organization.setPortal(p.tenantId, {
          acceptsApplications: v.acceptsApplications,
          applicationKinds: v.applicationKinds.length === all.length ? [] : v.applicationKinds,
          contactEmail: v.contactEmail.trim() || null,
          contactPhone: v.contactPhone.trim() || null,
          address: v.address.trim() || null,
        });
        qc.setQueryData(orgPortalQuery(p.tenantId).queryKey, saved);
        toast.success('Kurum ayarları kaydedildi.');
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <form
      noValidate
      className="flex min-w-0 flex-col gap-6"
      onSubmit={(e) => {
        e.preventDefault();
        void form.handleSubmit();
      }}
    >
      {municipality && (
        <FormSection title="Başvuru alımı" description="Kapalıyken meslek mensupları belediyenizi listede görür ama başvuru gönderemez.">
          <FieldGroup>
            <form.AppField name="acceptsApplications">
              {(f) => <f.SwitchField label="Portaldan başvuru alınsın" description="Açıkken meslek mensupları seçtiğiniz türlerde başvuru gönderebilir." />}
            </form.AppField>
            <form.Subscribe selector={(s) => s.values.acceptsApplications}>
              {(accepts) => (
                <form.Field name="applicationKinds">
                  {(f) => (
                    <FieldSet disabled={!accepts} className={accepts ? undefined : 'opacity-60'}>
                      <FieldLegend variant="label">Alınan başvuru türleri</FieldLegend>
                      <FieldDescription>Hepsi seçiliyse her tür alınır; sonradan eklenen türler de.</FieldDescription>
                      <div className="grid gap-3 sm:grid-cols-2">
                        {kinds.map((k) => {
                          const on = f.state.value.includes(k.code);
                          return (
                            <Field key={k.code} orientation="horizontal" className="items-start">
                              <Checkbox
                                id={`kind-${k.code}`}
                                checked={on}
                                onCheckedChange={(v) => f.handleChange(v === true ? [...f.state.value, k.code] : f.state.value.filter((c) => c !== k.code))}
                              />
                              <FieldContent>
                                <FieldLabel htmlFor={`kind-${k.code}`} className="font-normal">
                                  {k.label}
                                </FieldLabel>
                                {k.deadline && <FieldDescription className="text-xs">Yasal süreli</FieldDescription>}
                              </FieldContent>
                            </Field>
                          );
                        })}
                      </div>
                    </FieldSet>
                  )}
                </form.Field>
              )}
            </form.Subscribe>
          </FieldGroup>
        </FormSection>
      )}
      <FormSection title="İletişim" description="Meslek mensupları başvurudan önce size bu bilgilerle ulaşır.">
        <FieldGroup className="grid gap-5 sm:grid-cols-2">
          <form.AppField name="contactEmail">{(f) => <f.TextField label="E-posta" type="email" />}</form.AppField>
          <form.AppField name="contactPhone">{(f) => <f.TextField label="Telefon" type="tel" />}</form.AppField>
          <form.AppField name="address">{(f) => <f.TextareaField label="Adres" rows={3} className="sm:col-span-2" />}</form.AppField>
        </FieldGroup>
      </FormSection>
      <FormFailure message={failure} />
      <div className="flex justify-end">
        <form.AppForm>
          <form.SubmitButton>Değişiklikleri kaydet</form.SubmitButton>
        </form.AppForm>
      </div>
    </form>
  );
}
