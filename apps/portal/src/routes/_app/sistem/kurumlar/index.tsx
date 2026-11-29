// Organisations as the platform administrators manage them (docs/adr/9000 §3): every municipality and office with its
// seats, members, projects and dossiers; a new one opened with its first owner.
import { useQueryClient, useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute, useNavigate, useRouter } from '@tanstack/react-router';
import { Building2, Plus } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { tenantsQuery } from '@/api/queries';
import { platform, type Created } from '@/api/portal';
import type { PlatformTenant } from '@/api/types';
import { type Column, DataTable } from '@/components/data-table';
import { FormFailure, useAppForm } from '@/components/form';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { FieldGroup, FieldLegend, FieldSet } from '@/components/ui/field';
import { CATEGORY_OPTIONS, categoryLabel } from '@/lib/catalog';
import { messageOf } from '@/lib/errors';
import { day, slugOf } from '@/lib/format';

export const Route = createFileRoute('/_app/sistem/kurumlar/')({
  validateSearch: z.object({ yeni: z.boolean().optional().catch(undefined) }),
  loader: ({ context }) => context.queryClient.ensureQueryData(tenantsQuery),
  component: Tenants,
});


const num = (n: number) => <span className="tabular">{n}</span>;
const right = { headerClassName: 'text-right whitespace-nowrap', cellClassName: 'text-right' };

const columns: Column<PlatformTenant>[] = [
  {
    id: 'name',
    header: 'Kurum',
    cell: ({ row }) => (
      <div className="flex items-center gap-3">
        <span className="bg-primary/10 text-primary flex size-9 shrink-0 items-center justify-center rounded-lg">
          <Building2 className="size-4" />
        </span>
        <div className="grid min-w-0 leading-tight">
          <span className="truncate font-medium">{row.original.name}</span>
          <span className="text-muted-foreground truncate font-mono text-xs">{row.original.slug}</span>
        </div>
      </div>
    ),
  },
  { id: 'category', header: 'Tür', size: 110, cell: ({ row }) => categoryLabel(row.original.category) },
  { id: 'place', header: 'Yer', size: 160, cell: ({ row }) => [row.original.district, row.original.province].filter(Boolean).join(', ') || <span className="text-muted-foreground">—</span> },
  {
    id: 'status',
    header: 'Durum',
    size: 110,
    cell: ({ row }) => (row.original.status === 'active' ? <StatusBadge tone="success">Etkin</StatusBadge> : <StatusBadge tone="danger">Askıda</StatusBadge>),
  },
  {
    id: 'seats',
    header: 'Koltuk',
    size: 90,
    meta: right,
    cell: ({ row }) => (
      <span className="tabular">
        {row.original.seatsUsed} / {row.original.seatLimit}
      </span>
    ),
  },
  { id: 'members', header: 'Üye', size: 70, meta: right, cell: ({ row }) => num(row.original.members) },
  { id: 'projects', header: 'Proje', size: 70, meta: right, cell: ({ row }) => num(row.original.projects) },
  { id: 'dossiers', header: 'Dosya', size: 70, meta: right, cell: ({ row }) => num(row.original.dossiers) },
  {
    id: 'apps',
    header: 'Başvuru',
    size: 100,
    cell: ({ row }) =>
      row.original.category === 'municipality' ? (row.original.acceptsApplications ? 'Alıyor' : 'Almıyor') : <span className="text-muted-foreground">—</span>,
  },
  { id: 'created', header: 'Açılış', size: 120, cell: ({ row }) => <span className="text-muted-foreground tabular">{day(row.original.createdAt)}</span> },
];

function NewTenantDialog({ onClose }: { onClose: () => void }) {
  const qc = useQueryClient();
  const navigate = useNavigate();
  const [failure, setFailure] = useState<string | null>(null);
  const [slugTouched, setSlugTouched] = useState(false);
  const form = useAppForm({
    defaultValues: {
      name: '',
      slug: '',
      category: 'municipality',
      seats: '10',
      province: '',
      district: '',
      ownerName: '',
      ownerEmail: '',
      ownerLogin: '',
      ownerPassword: '',
    },
    validators: {
      onSubmit: z.object({
        name: z.string().trim().min(3, 'Kurumun adını yazın.'),
        slug: z
          .string()
          .trim()
          .regex(/^[a-z0-9]+(-[a-z0-9]+)*$/, 'Küçük harf, rakam ve tire kullanın.'),
        category: z.string(),
        seats: z.string().regex(/^\d+$/, 'Koltuk sayısını yazın.'),
        province: z.string(),
        district: z.string(),
        ownerName: z.string().trim().min(2, 'Sahibin adını yazın.'),
        ownerEmail: z.union([z.literal(''), z.email('Geçerli bir e-posta yazın.')]),
        ownerLogin: z
          .string()
          .trim()
          .min(3, 'Giriş adı en az 3 karakter olmalı.')
          .regex(/^[a-z0-9._@-]+$/, 'Küçük harf, rakam ve . _ - @ kullanın.'),
        ownerPassword: z.string().min(10, 'Parola en az 10 karakter olmalı.'),
      }),
    },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        const made: Created = await platform.createTenant({
          slug: v.slug.trim(),
          name: v.name.trim(),
          category: v.category,
          province: v.province.trim() || null,
          district: v.district.trim() || null,
          seats: Number(v.seats || 0),
          owner: { userId: null, login: v.ownerLogin.trim(), password: v.ownerPassword, displayName: v.ownerName.trim(), email: v.ownerEmail.trim() || null },
        });
        toast.success('Kurum açıldı.');
        onClose();
        await qc.invalidateQueries({ queryKey: ['platform'] });
        await navigate({ to: '/sistem/kurumlar/$id', params: { id: made.id } });
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="max-h-[90vh] overflow-y-auto sm:max-w-2xl">
        <form
          noValidate
          className="flex flex-col gap-6"
          onSubmit={(e) => {
            e.preventDefault();
            void form.handleSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>Yeni kurum</DialogTitle>
            <DialogDescription>Kurum, ilk sahibinin hesabıyla birlikte açılır. Sahip üyeleri ekler ve kurumun ayarlarını yönetir.</DialogDescription>
          </DialogHeader>
          <FieldSet>
            <FieldLegend>Kurum</FieldLegend>
            <FieldGroup className="grid gap-4 sm:grid-cols-2">
              <form.AppField
                name="name"
                listeners={{
                  onChange: ({ value }) => {
                    if (!slugTouched) form.setFieldValue('slug', slugOf(value));
                  },
                }}
              >
                {(f) => <f.TextField label="Kurum adı" required placeholder="Örnek Belediyesi" />}
              </form.AppField>
              <form.AppField name="slug" listeners={{ onChange: () => setSlugTouched(true) }}>
                {(f) => <f.TextField label="Kısa ad" required inputClassName="font-mono" description="Adreslerde görünür: küçük harf, rakam ve tire." />}
              </form.AppField>
              <form.AppField name="category">{(f) => <f.SelectField label="Tür" options={CATEGORY_OPTIONS} />}</form.AppField>
              <form.AppField name="seats">
                {(f) => <f.TextField label="Koltuk" inputMode="numeric" inputClassName="tabular" description="Aynı anda çalışabilecek üye sayısı." />}
              </form.AppField>
              <form.AppField name="province">{(f) => <f.TextField label="İl" />}</form.AppField>
              <form.AppField name="district">{(f) => <f.TextField label="İlçe" />}</form.AppField>
            </FieldGroup>
          </FieldSet>
          <FieldSet>
            <FieldLegend>İlk sahip</FieldLegend>
            <FieldGroup className="grid gap-4 sm:grid-cols-2">
              <form.AppField name="ownerName">{(f) => <f.TextField label="Ad soyad" required autoComplete="off" />}</form.AppField>
              <form.AppField name="ownerEmail">{(f) => <f.TextField label="E-posta" type="email" autoComplete="off" />}</form.AppField>
              <form.AppField name="ownerLogin">{(f) => <f.TextField label="Giriş adı" required autoComplete="off" />}</form.AppField>
              <form.AppField name="ownerPassword">
                {(f) => <f.TextField label="İlk parola" type="password" required autoComplete="new-password" description="En az 10 karakter; kişiye ayrıca iletin." />}
              </form.AppField>
            </FieldGroup>
          </FieldSet>
          <FormFailure message={failure} />
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Vazgeç
              </Button>
            </DialogClose>
            <form.AppForm>
              <form.SubmitButton>
                <Plus /> Kurumu aç
              </form.SubmitButton>
            </form.AppForm>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function Tenants() {
  const tenants = useSuspenseQuery(tenantsQuery).data;
  const { yeni } = Route.useSearch();
  const navigate = useNavigate();
  const router = useRouter();
  const [making, setMaking] = useState(Boolean(yeni));
  const close = () => {
    setMaking(false);
    if (yeni) void navigate({ to: '.', search: {}, replace: true });
  };
  return (
    <Page>
      <PageHeader
        title="Kurumlar"
        description="Belediyeler ve bürolar; koltukları, üyeleri, projeleri ve dosyalarıyla."
        actions={
          <Button onClick={() => setMaking(true)}>
            <Plus /> Yeni kurum
          </Button>
        }
      />
      <Card className="gap-0 overflow-hidden py-0">
        <DataTable
          columns={columns}
          data={tenants}
          getRowId={(t) => t.id}
          onRowClick={(t) => router.history.push(`/sistem/kurumlar/${t.id}`)}
          emptyMessage={<ListEmpty icon={Building2} title="Kurum yok" description="İlk belediyeyi “Yeni kurum” ile açın." />}
        />
      </Card>
      {making && <NewTenantDialog onClose={close} />}
    </Page>
  );
}
