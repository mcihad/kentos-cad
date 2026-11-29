// A municipality transfers work to a professional (docs/adr/9000 §5): it picks a verified professional from its
// directory, says what the work is, where and by when, and opens the transfer as a draft; on the draft's page it adds
// the project and the documents and sends it.
import { useStore } from '@tanstack/react-form';
import { Link, createFileRoute, useNavigate } from '@tanstack/react-router';
import { Info, ShieldAlert } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { organization } from '@/api/portal';
import { FormFailure, useAppForm } from '@/components/form';
import { FormSection, Page, PageHeader } from '@/components/page';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Field, FieldError, FieldGroup } from '@/components/ui/field';
import { KindChoices, KindGuide } from '@/features/dossiers/kind-guide';
import { ProfessionalPicker } from '@/features/org/professional-picker';
import { useCatalog } from '@/hooks/use-session';
import { kindsOf } from '@/lib/catalog';
import { isOrgManager } from '@/lib/contexts';
import { fieldOf, messageOf } from '@/lib/errors';

export const Route = createFileRoute('/_app/kurum/$slug/aktarimlar/yeni')({
  staticData: { crumb: 'Yeni aktarım' },
  // `meslek-mensubu`: the professional a link chose (their user id), from the directory.
  validateSearch: z.object({ 'meslek-mensubu': z.string().optional().catch(undefined) }),
  component: NewTransfer,
});

const blank = (s: string) => (s.trim() ? s.trim() : null);


const messages = (errors: unknown[]) => errors.map((e) => ({ message: typeof e === 'string' ? e : ((e as { message?: string } | undefined)?.message ?? '') }));

function NewTransfer() {
  const { org } = Route.useRouteContext();
  const preset = Route.useSearch()['meslek-mensubu'];
  const catalog = useCatalog();
  const navigate = useNavigate();
  const kinds = kindsOf(catalog, 'transfer');
  const [failure, setFailure] = useState<string | null>(null);

  const form = useAppForm({
    defaultValues: {
      professionalId: preset ?? '',
      kind: kinds[0]?.code ?? '',
      title: '',
      description: '',
      dueOn: '',
      province: org.province ?? '',
      district: org.district ?? '',
      neighbourhood: '',
      block: '',
      parcel: '',
      address: '',
    },
    validators: {
      onSubmit: z.object({
        professionalId: z.string().min(1, 'İşi aktaracağınız meslek mensubunu seçin.'),
        kind: z.string().min(1, 'İşin türünü seçin.'),
        title: z.string().trim().min(3, 'İşe en az 3 harflik bir başlık verin.'),
        description: z.string(),
        dueOn: z.string(),
        province: z.string(),
        district: z.string(),
        neighbourhood: z.string(),
        block: z.string(),
        parcel: z.string(),
        address: z.string(),
      }),
    },
    onSubmit: async ({ value: v, formApi }) => {
      setFailure(null);
      try {
        const made = await organization.transfer(org.tenantId, {
          professionalId: v.professionalId,
          kind: v.kind,
          title: v.title.trim(),
          description: v.description,
          dueOn: blank(v.dueOn),
          site: {
            province: blank(v.province),
            district: blank(v.district),
            neighbourhood: blank(v.neighbourhood),
            block: blank(v.block),
            parcel: blank(v.parcel),
            address: blank(v.address),
          },
        });
        toast.success('Aktarım taslağı açıldı. Şimdi projeyi ve belgeleri ekleyin.');
        await navigate({ to: '/kurum/$slug/dosya/$id', params: { slug: org.tenantSlug, id: made.id } });
      } catch (e) {
        const field = fieldOf(e);
        if (field && field in v) formApi.setFieldMeta(field as keyof typeof v, (m) => ({ ...m, isTouched: true, errorMap: { ...m.errorMap, onServer: messageOf(e) } }));
        else setFailure(messageOf(e));
      }
    },
  });
  const kindCode = useStore(form.store, (s) => s.values.kind);
  const kind = kinds.find((k) => k.code === kindCode);

  const header = <PageHeader title="Yeni proje aktarımı" description="Bir meslek mensubuna proje ya da iş aktarın: işi üstlenir, hazırlar ve teslim eder." />;

  if (!isOrgManager(org)) {
    return (
      <Page className="max-w-5xl">
        {header}
        <Alert>
          <ShieldAlert />
          <AlertTitle>Proje aktarımını proje yöneticileri yapar.</AlertTitle>
          <AlertDescription>Kurumunuzda proje yöneticisi ya da yönetici olan biri aktarımı açabilir.</AlertDescription>
        </Alert>
      </Page>
    );
  }

  return (
    <Page className="max-w-6xl">
      {header}
      <form
        noValidate
        onSubmit={(e) => {
          e.preventDefault();
          void form.handleSubmit();
        }}
        className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_320px]"
      >
        <div className="flex min-w-0 flex-col gap-6">
          <FormSection title="Kime" description="İşi üstlenecek meslek mensubu. Yalnız odası doğrulanmış meslek mensupları iş alabilir.">
            <form.Field name="professionalId">
              {(f) => (
                <Field data-invalid={f.state.meta.errors.length > 0}>
                  <ProfessionalPicker tenant={org.tenantId} value={f.state.value} onChange={f.handleChange} invalid={f.state.meta.errors.length > 0} />
                  <FieldError errors={messages(f.state.meta.errors)} />
                </Field>
              )}
            </form.Field>
          </FormSection>

          <FormSection title="İşin türü">
            <form.Field name="kind">
              {(f) => (
                <Field data-invalid={f.state.meta.errors.length > 0}>
                  <KindChoices kinds={kinds} value={f.state.value} onChange={f.handleChange} name="kind" invalid={f.state.meta.errors.length > 0} />
                  <FieldError errors={messages(f.state.meta.errors)} />
                </Field>
              )}
            </form.Field>
            <KindGuide kind={kind} className="mt-5 lg:hidden" />
          </FormSection>

          <FormSection title="İş">
            <FieldGroup className="grid gap-5 sm:grid-cols-2">
              <form.AppField name="title">
                {(f) => <f.TextField label="Başlık" required placeholder="Örnek: 501 ada 1–4 parseller zemin aplikasyonu" className="sm:col-span-2" />}
              </form.AppField>
              <form.AppField name="description">
                {(f) => <f.TextareaField label="Açıklama" rows={4} placeholder="İstenen iş, uyulacak esaslar, teslim biçimi…" className="sm:col-span-2" />}
              </form.AppField>
              <form.AppField name="dueOn">
                {(f) => <f.DateField label="İstenen teslim günü" description="Meslek mensubu bu güne göre çalışır; yasal bir süre değildir." />}
              </form.AppField>
            </FieldGroup>
          </FormSection>

          <FormSection title="Yer" description="İl ve ilçe belediyenizden gelir; ada, parsel ve mahalleyi yazın.">
            <FieldGroup className="grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
              <form.AppField name="province">{(f) => <f.TextField label="İl" />}</form.AppField>
              <form.AppField name="district">{(f) => <f.TextField label="İlçe" />}</form.AppField>
              <form.AppField name="neighbourhood">{(f) => <f.TextField label="Mahalle" />}</form.AppField>
              <form.AppField name="block">{(f) => <f.TextField label="Ada" inputMode="numeric" />}</form.AppField>
              <form.AppField name="parcel">{(f) => <f.TextField label="Parsel" inputMode="numeric" />}</form.AppField>
              <form.AppField name="address">{(f) => <f.TextField label="Adres" />}</form.AppField>
            </FieldGroup>
          </FormSection>

          <Alert>
            <Info />
            <AlertTitle>Aktarım önce taslak olarak açılır.</AlertTitle>
            <AlertDescription>Sonraki sayfada aktaracağınız projeyi ve belgeleri ekleyip işi gönderirsiniz. Meslek mensubu işi siz gönderince görür.</AlertDescription>
          </Alert>
          <FormFailure message={failure} />
          <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
            <Button variant="outline" asChild>
              <Link to="/kurum/$slug/aktarimlar" params={{ slug: org.tenantSlug }}>
                Vazgeç
              </Link>
            </Button>
            <form.AppForm>
              <form.SubmitButton>Taslağı oluştur</form.SubmitButton>
            </form.AppForm>
          </div>
        </div>
        <aside className="hidden flex-col gap-4 lg:sticky lg:top-20 lg:flex">
          <KindGuide kind={kind} />
        </aside>
      </form>
    </Page>
  );
}
