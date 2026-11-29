// A professional's new application (docs/adr/9000 §5): the municipality (those taking applications first), the kind it
// takes with the documents it usually needs and its legal deadline, the matter and the place; opened as a draft whose
// page takes the package.
import { useStore } from '@tanstack/react-form';
import { useSuspenseQuery } from '@tanstack/react-query';
import { Link, createFileRoute, useNavigate } from '@tanstack/react-router';
import { Building2, Info, Mail, MapPin, Phone } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { municipalitiesQuery } from '@/api/queries';
import { professional } from '@/api/portal';
import type { MunicipalityCard } from '@/api/types';
import { FormFailure, useAppForm } from '@/components/form';
import { ListEmpty } from '@/components/list-empty';
import { FormSection, Page, PageHeader } from '@/components/page';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldTitle } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { KindChoices, KindGuide } from '@/features/dossiers/kind-guide';
import { ChamberCheck } from '@/features/pro/chamber-check';
import { useCatalog, useMe } from '@/hooks/use-session';
import { kindsOf } from '@/lib/catalog';
import { myOffices } from '@/lib/contexts';
import { fieldOf, messageOf } from '@/lib/errors';

export const Route = createFileRoute('/_app/mesleki/basvurular/yeni')({
  staticData: { crumb: 'Yeni başvuru' },
  // `belediye`: the municipality a link chose (its tenant id).
  validateSearch: z.object({ belediye: z.string().optional().catch(undefined) }),
  loader: ({ context }) => context.queryClient.ensureQueryData(municipalitiesQuery),
  component: NewApplication,
});

const blank = (s: string) => (s.trim() ? s.trim() : null);

function placeOf(m: MunicipalityCard | undefined): string {
  return [m?.district, m?.province].filter(Boolean).join(', ');
}

function MunicipalityChoices({
  municipalities,
  value,
  onChange,
  invalid,
}: {
  municipalities: MunicipalityCard[];
  value: string;
  onChange: (id: string) => void;
  invalid?: boolean;
}) {
  return (
    <RadioGroup value={value} onValueChange={onChange} name="tenantId" aria-invalid={invalid} className="grid gap-3 sm:grid-cols-2">
      {municipalities.map((m) => (
        <FieldLabel key={m.tenantId} htmlFor={`tenant-${m.tenantId}`} className={m.acceptsApplications ? undefined : 'opacity-60'}>
          <Field orientation="horizontal" className="items-start" data-disabled={!m.acceptsApplications || undefined}>
            <div className="bg-primary/10 text-primary flex size-9 shrink-0 items-center justify-center rounded-md">
              <Building2 className="size-4" />
            </div>
            <FieldContent>
              <FieldTitle>{m.name}</FieldTitle>
              <FieldDescription>{placeOf(m) || 'Yeri belirtilmemiş'}</FieldDescription>
              <span className="text-muted-foreground mt-1 text-xs font-medium">
                {m.acceptsApplications
                  ? m.applicationKinds.length
                    ? `${m.applicationKinds.length} türde başvuru alıyor`
                    : 'Her türde başvuru alıyor'
                  : 'Şu an portaldan başvuru almıyor'}
              </span>
            </FieldContent>
            <RadioGroupItem value={m.tenantId} id={`tenant-${m.tenantId}`} disabled={!m.acceptsApplications} />
          </Field>
        </FieldLabel>
      ))}
    </RadioGroup>
  );
}

/** The chosen municipality's contact details, for the professional's questions before they apply. */
function MunicipalityContact({ m }: { m: MunicipalityCard | undefined }) {
  if (!m || !(m.contactEmail || m.contactPhone || m.address)) return null;
  return (
    <Card className="gap-3">
      <CardHeader>
        <CardDescription>Belediyeyle iletişim</CardDescription>
        <CardTitle className="text-base">{m.name}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-2 text-sm">
        {m.contactPhone && (
          <a href={`tel:${m.contactPhone}`} className="hover:text-primary inline-flex items-center gap-2">
            <Phone className="text-muted-foreground size-4" /> {m.contactPhone}
          </a>
        )}
        {m.contactEmail && (
          <a href={`mailto:${m.contactEmail}`} className="hover:text-primary inline-flex items-center gap-2 break-all">
            <Mail className="text-muted-foreground size-4" /> {m.contactEmail}
          </a>
        )}
        {m.address && (
          <span className="inline-flex items-start gap-2">
            <MapPin className="text-muted-foreground mt-0.5 size-4 shrink-0" /> {m.address}
          </span>
        )}
      </CardContent>
    </Card>
  );
}


function NewApplication() {
  const me = useMe();
  const catalog = useCatalog();
  const navigate = useNavigate();
  const { belediye } = Route.useSearch();
  const municipalities = useSuspenseQuery(municipalitiesQuery).data;
  const offices = myOffices(me);
  const open = municipalities.filter((m) => m.acceptsApplications);
  const first = open.find((m) => m.tenantId === belediye) ?? open[0];
  const [failure, setFailure] = useState<string | null>(null);

  const takenBy = (tenantId: string) => {
    const m = municipalities.find((x) => x.tenantId === tenantId);
    return kindsOf(catalog, 'application').filter((k) => !m || m.applicationKinds.length === 0 || m.applicationKinds.includes(k.code));
  };

  const form = useAppForm({
    defaultValues: {
      tenantId: first?.tenantId ?? '',
      kind: (first ? takenBy(first.tenantId)[0]?.code : undefined) ?? '',
      title: '',
      description: '',
      ownerName: '',
      officeId: '',
      province: first?.province ?? '',
      district: first?.district ?? '',
      neighbourhood: '',
      block: '',
      parcel: '',
      address: '',
    },
    validators: {
      onSubmit: z.object({
        tenantId: z.string().min(1, 'Başvuracağınız belediyeyi seçin.'),
        kind: z.string().min(1, 'Başvurunun türünü seçin.'),
        title: z.string().trim().min(3, 'Başvuruya en az 3 harflik bir başlık verin.'),
        description: z.string(),
        ownerName: z.string(),
        officeId: z.string(),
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
        const made = await professional.apply({
          tenantId: v.tenantId,
          kind: v.kind,
          title: v.title.trim(),
          description: v.description,
          ownerName: blank(v.ownerName),
          officeId: blank(v.officeId),
          site: {
            province: blank(v.province),
            district: blank(v.district),
            neighbourhood: blank(v.neighbourhood),
            block: blank(v.block),
            parcel: blank(v.parcel),
            address: blank(v.address),
          },
        });
        toast.success('Başvuru taslağı açıldı. Şimdi projeyi ve belgeleri ekleyin.');
        await navigate({ to: '/mesleki/dosya/$id', params: { id: made.id } });
      } catch (e) {
        const field = fieldOf(e);
        if (field && field in v) formApi.setFieldMeta(field as keyof typeof v, (m) => ({ ...m, isTouched: true, errorMap: { ...m.errorMap, onServer: messageOf(e) } }));
        else setFailure(messageOf(e));
      }
    },
  });

  const tenantId = useStore(form.store, (s) => s.values.tenantId);
  const kindCode = useStore(form.store, (s) => s.values.kind);
  const chosen = municipalities.find((m) => m.tenantId === tenantId);
  const kinds = takenBy(tenantId);
  const kind = kinds.find((k) => k.code === kindCode);
  const verified = me.professional?.status === 'verified';

  const header = (
    <PageHeader
      title="Yeni başvuru"
      description="Belediyeyi ve başvurunun türünü seçin. Başvuru taslak olarak açılır; projeyi ve belgeleri sonraki sayfada eklersiniz."
    />
  );

  if (!verified) {
    return (
      <Page className="max-w-5xl">
        {header}
        <ChamberCheck />
      </Page>
    );
  }
  if (!open.length) {
    return (
      <Page className="max-w-5xl">
        {header}
        <Card>
          <ListEmpty icon={Building2} title="Başvuru alan belediye yok" description="Şu an portaldan başvuru alan bir belediye bulunmuyor. Belediyeler başvuru almaya başlayınca burada görünür." />
        </Card>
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
          <FormSection title="Belediye" description="Başvuruyu alacak belediye. Portaldan başvuru almayanlar seçilemez.">
            <form.Field
              name="tenantId"
              listeners={{
                onChange: ({ value }) => {
                  const m = municipalities.find((x) => x.tenantId === value);
                  const taken = takenBy(value);
                  if (!taken.some((k) => k.code === form.getFieldValue('kind'))) form.setFieldValue('kind', taken[0]?.code ?? '');
                  form.setFieldValue('province', m?.province ?? '');
                  form.setFieldValue('district', m?.district ?? '');
                },
              }}
            >
              {(f) => (
                <Field data-invalid={f.state.meta.errors.length > 0}>
                  <MunicipalityChoices municipalities={municipalities} value={f.state.value} onChange={f.handleChange} invalid={f.state.meta.errors.length > 0} />
                  <FieldError errors={f.state.meta.errors.map((e) => ({ message: typeof e === 'string' ? e : (e?.message ?? '') }))} />
                </Field>
              )}
            </form.Field>
          </FormSection>

          <FormSection title="Başvuru türü" description="Türe göre belediyenin genellikle istediği belgeler ve varsa yasal cevap süresi yanda görünür.">
            <form.Field name="kind">
              {(f) => (
                <Field data-invalid={f.state.meta.errors.length > 0}>
                  <KindChoices kinds={kinds} value={f.state.value} onChange={f.handleChange} name="kind" invalid={f.state.meta.errors.length > 0} />
                  <FieldError errors={f.state.meta.errors.map((e) => ({ message: typeof e === 'string' ? e : (e?.message ?? '') }))} />
                </Field>
              )}
            </form.Field>
            <KindGuide kind={kind} className="mt-5 lg:hidden" />
          </FormSection>

          <FormSection title="Başvuru">
            <FieldGroup className="grid gap-5 sm:grid-cols-2">
              <form.AppField name="title">
                {(f) => <f.TextField label="Başlık" required placeholder="Örnek: 412 ada 7 parsel konut yapı ruhsatı" className="sm:col-span-2" />}
              </form.AppField>
              <form.AppField name="description">
                {(f) => (
                  <f.TextareaField label="Açıklama" rows={4} placeholder="Yapının niteliği, kat adedi, belediyenin bilmesi gerekenler…" className="sm:col-span-2" />
                )}
              </form.AppField>
              <form.AppField name="ownerName">
                {(f) => <f.TextField label="Yapı sahibi" description="Yalnız ad soyad yazın; kimlik numarası yazmayın." autoComplete="off" />}
              </form.AppField>
              {offices.length > 0 && (
                <form.AppField name="officeId">
                  {(f) => (
                    <f.SelectField
                      label="Kimin adına"
                      placeholder="Kendi adıma"
                      options={[{ value: ' ', label: 'Kendi adıma' }, ...offices.map((o) => ({ value: o.tenantId, label: `${o.tenantName} adına` }))]}
                      description="Büro adına açılan başvuruda büronun meslektaşları da çalışır; sorumlu meslek mensubu yine sizsiniz."
                    />
                  )}
                </form.AppField>
              )}
            </FieldGroup>
          </FormSection>

          <FormSection title="Yer" description="İl ve ilçe seçilen belediyeden gelir; ada, parsel ve mahalleyi yazın.">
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
            <AlertTitle>Başvuru önce taslak olarak açılır.</AlertTitle>
            <AlertDescription>Sonraki sayfada projeyi ve belgeleri ekler, belge listesine bakar ve gönderirsiniz. Belediye başvuruyu siz gönderince görür.</AlertDescription>
          </Alert>
          <FormFailure message={failure} />
          <div className="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
            <Button variant="outline" asChild>
              <Link to="/mesleki/basvurular">Vazgeç</Link>
            </Button>
            <form.AppForm>
              <form.SubmitButton>Taslağı oluştur</form.SubmitButton>
            </form.AppForm>
          </div>
        </div>
        <aside className="hidden flex-col gap-4 lg:sticky lg:top-20 lg:flex">
          <KindGuide kind={kind} />
          <MunicipalityContact m={chosen} />
        </aside>
      </form>
    </Page>
  );
}
