// One organisation as the platform administrators manage it (docs/adr/9000 §3): its particulars, its seats, its
// suspension, and its members (whom its own owners and admins manage).
import { useQueryClient, useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { Building2, Users } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { tenantQuery } from '@/api/queries';
import { platform } from '@/api/portal';
import type { MemberView, OrganizationCategory, PlatformTenant } from '@/api/types';
import { type Column, DataTable } from '@/components/data-table';
import { FormFailure, useAppForm } from '@/components/form';
import { ListEmpty } from '@/components/list-empty';
import { Fact, FormSection, Page, PageHeader, Section } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { FieldGroup } from '@/components/ui/field';
import { CATEGORY_OPTIONS, categoryLabel, roleLabel } from '@/lib/catalog';
import { messageOf } from '@/lib/errors';
import { day, initials } from '@/lib/format';

export const Route = createFileRoute('/_app/sistem/kurumlar/$id')({
  loader: async ({ context, params }) => {
    const d = await context.queryClient.ensureQueryData(tenantQuery(params.id));
    return { crumb: d.tenant.name };
  },
  component: TenantPage,
});

const memberColumns: Column<MemberView>[] = [
  {
    id: 'name',
    header: 'Ad',
    cell: ({ row }) => (
      <div className="flex items-center gap-3">
        <Avatar className="size-8">
          <AvatarFallback className="text-xs">{initials(row.original.displayName)}</AvatarFallback>
        </Avatar>
        <div className="grid min-w-0 leading-tight">
          <span className="truncate font-medium">{row.original.displayName}</span>
          <span className="text-muted-foreground truncate text-xs">{row.original.email ?? 'E-postası yok'}</span>
        </div>
      </div>
    ),
  },
  { id: 'role', header: 'Rol', size: 160, cell: ({ row }) => roleLabel(row.original.role) },
  { id: 'seat', header: 'Koltuk', size: 90, cell: ({ row }) => (row.original.seat ? 'Var' : <span className="text-muted-foreground">Yok</span>) },
  {
    id: 'status',
    header: 'Durum',
    size: 110,
    cell: ({ row }) => (row.original.status === 'active' ? <StatusBadge tone="success">Etkin</StatusBadge> : <StatusBadge tone="neutral">Kapalı</StatusBadge>),
  },
];

function TenantForm({ t }: { t: PlatformTenant }) {
  const qc = useQueryClient();
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: {
      name: t.name,
      category: t.category as string,
      province: t.province ?? '',
      district: t.district ?? '',
      seats: String(t.seatLimit),
      suspended: t.status === 'suspended',
    },
    validators: {
      onSubmit: z.object({
        name: z.string().trim().min(3, 'Kurumun adını yazın.'),
        category: z.string(),
        province: z.string(),
        district: z.string(),
        seats: z
          .string()
          .regex(/^\d+$/, 'Koltuk sayısını yazın.')
          .refine((x) => Number(x) >= t.seatsUsed, `${t.seatsUsed} koltuk kullanılıyor; bundan aza inmez.`),
        suspended: z.boolean(),
      }),
    },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        await platform.updateTenant(t.id, {
          name: v.name.trim(),
          category: v.category as OrganizationCategory,
          province: v.province.trim() || null,
          district: v.district.trim() || null,
          seats: Number(v.seats || 0),
          status: v.suspended ? 'suspended' : 'active',
        });
        toast.success('Kurum kaydedildi.');
        await qc.invalidateQueries({ queryKey: ['platform'] });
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
      <FormSection title="Bilgiler" description="Kurumun adı, türü, yeri ve koltukları.">
        <div className="flex flex-col gap-6">
          <FieldGroup className="grid gap-5 sm:grid-cols-2">
            <form.AppField name="name">{(f) => <f.TextField label="Kurum adı" required className="sm:col-span-2" />}</form.AppField>
            <form.AppField name="category">{(f) => <f.SelectField label="Tür" options={CATEGORY_OPTIONS} />}</form.AppField>
            <form.AppField name="seats">
              {(f) => <f.TextField label="Koltuk" inputMode="numeric" inputClassName="tabular" description={`${t.seatsUsed} koltuk kullanılıyor; bundan aza inmez.`} />}
            </form.AppField>
            <form.AppField name="province">{(f) => <f.TextField label="İl" />}</form.AppField>
            <form.AppField name="district">{(f) => <f.TextField label="İlçe" />}</form.AppField>
          </FieldGroup>
          <form.AppField name="suspended">
            {(f) => (
              <f.SwitchField
                label="Kurum askıda"
                description="Askıdaki kurumun üyeleri kurumun sayfalarını ve projelerini açamaz; veriler silinmez."
                className="border-destructive/20 bg-destructive/5 rounded-lg border p-4"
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

function TenantPage() {
  const { id } = Route.useParams();
  const { tenant: t, members } = useSuspenseQuery(tenantQuery(id)).data;
  return (
    <Page className="max-w-6xl">
      <PageHeader title={t.name} description={`${categoryLabel(t.category)}, kısa adı ${t.slug}. ${day(t.createdAt)} açıldı.`}>
        <div className="mt-1">{t.status === 'active' ? <StatusBadge tone="success">Etkin</StatusBadge> : <StatusBadge tone="danger">Askıda</StatusBadge>}</div>
      </PageHeader>
      <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_320px]">
        <div className="flex min-w-0 flex-col gap-6">
          {/* A fresh form for each version read. */}
          <TenantForm key={`${t.id}-${t.name}-${t.seatLimit}-${t.status}-${t.category}`} t={t} />
          <Section title="Üyeler" description="Üyeleri kurumun sahibi ve yöneticileri yönetir.">
            <DataTable
              columns={memberColumns}
              data={members}
              paged={false}
              getRowId={(m) => m.userId}
              emptyMessage={<ListEmpty icon={Users} title="Üye yok" description="Kurumun sahibi üyeleri kurumun Üyeler sayfasından ekler." />}
            />
          </Section>
        </div>
        <Section title="Kullanım" contentClassName="px-5 py-2">
          <div className="flex items-center gap-3 border-b py-3">
            <span className="bg-primary/10 text-primary flex size-10 items-center justify-center rounded-lg">
              <Building2 className="size-5" />
            </span>
            <div className="grid">
              <span className="text-sm font-medium">{t.name}</span>
              <span className="text-muted-foreground text-xs">{[t.district, t.province].filter(Boolean).join(', ') || 'Yeri yazılmamış'}</span>
            </div>
          </div>
          <dl className="divide-y">
            <Fact label="Koltuk">
              <span className="tabular">
                {t.seatsUsed} / {t.seatLimit}
              </span>
            </Fact>
            <Fact label="Üye">
              <span className="tabular">{t.members}</span>
            </Fact>
            <Fact label="Bulut projesi">
              <span className="tabular">{t.projects}</span>
            </Fact>
            <Fact label="Dosya">
              <span className="tabular">{t.dossiers}</span>
            </Fact>
            <Fact label="Başvuru alımı">{t.category === 'municipality' ? (t.acceptsApplications ? 'Açık' : 'Kapalı') : 'Belediye değil'}</Fact>
          </dl>
        </Section>
      </div>
    </Page>
  );
}
