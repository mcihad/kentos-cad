// An organisation's members as its owners and admins manage them (docs/adr/9000 §3): roles, seats, closing a
// membership, and new accounts within the seats the platform gave it.
import { useQueryClient, useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { Check, Pencil, Plus, TriangleAlert, Users } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { membersQuery, orgPortalQuery } from '@/api/queries';
import { organization } from '@/api/portal';
import type { MemberView, PortalMembership, TenantRole } from '@/api/types';
import { type Column, DataTable } from '@/components/data-table';
import { FormFailure, useAppForm } from '@/components/form';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { Progress } from '@/components/ui/progress';
import { roleLabel } from '@/lib/catalog';
import { isOrgAdmin } from '@/lib/contexts';
import { AccessError, messageOf } from '@/lib/errors';
import { initials } from '@/lib/format';

export const Route = createFileRoute('/_app/kurum/$slug/uyeler')({
  beforeLoad: ({ context }) => {
    if (!isOrgAdmin(context.org)) throw new AccessError('Yetkiniz yok', 'Üyeleri kurumun sahipleri ve yöneticileri yönetir.');
  },
  staticData: { crumb: 'Üyeler' },
  loader: ({ context }) =>
    Promise.all([
      context.queryClient.ensureQueryData(membersQuery(context.org.tenantId)),
      context.queryClient.ensureQueryData(orgPortalQuery(context.org.tenantId)),
    ]),
  component: Members,
});

const ROLES: TenantRole[] = ['owner', 'admin', 'project_manager', 'editor', 'viewer'];

/** The roles the reader may give: only an owner makes owners. */
function roleOptions(mine: TenantRole) {
  return ROLES.filter((r) => mine === 'owner' || r !== 'owner').map((r) => ({ value: r, label: roleLabel(r) }));
}

const ROLE_TEXT = 'Düzenleyici dosyalara bakar, belge ve yazışma ekler; proje yöneticisi karar verir ve iş aktarır; yönetici üyeleri ve ayarları yönetir.';

function useMembersChanged(tenant: string) {
  const qc = useQueryClient();
  return () => Promise.all([qc.invalidateQueries({ queryKey: ['org', tenant, 'members'] }), qc.invalidateQueries({ queryKey: ['org', tenant, 'portal'] })]);
}

function AddMemberDialog({ org, onClose }: { org: PortalMembership; onClose: () => void }) {
  const changed = useMembersChanged(org.tenantId);
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { displayName: '', email: '', login: '', password: '', role: 'editor' as string },
    validators: {
      onSubmit: z.object({
        displayName: z.string().trim().min(2, 'Ad soyad yazın.'),
        email: z.union([z.literal(''), z.email('Geçerli bir e-posta yazın.')]),
        login: z
          .string()
          .trim()
          .min(3, 'Giriş adı en az 3 karakter olmalı.')
          .regex(/^[a-z0-9._@-]+$/, 'Küçük harf, rakam ve . _ - @ kullanın.'),
        password: z.string().min(10, 'Parola en az 10 karakter olmalı.'),
        role: z.string().min(1, 'Rol seçin.'),
      }),
    },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        await organization.addMember(org.tenantId, {
          displayName: v.displayName.trim(),
          email: v.email.trim() || null,
          login: v.login.trim(),
          password: v.password,
          role: v.role as TenantRole,
        });
        toast.success(`${v.displayName.trim()} kuruma eklendi.`);
        onClose();
        await changed();
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-xl">
        <form
          noValidate
          className="flex flex-col gap-5"
          onSubmit={(e) => {
            e.preventDefault();
            void form.handleSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>Üye ekle</DialogTitle>
            <DialogDescription>Yeni bir hesap açılır ve kuruma bir koltukla eklenir. Giriş bilgilerini kişiye ayrıca iletin.</DialogDescription>
          </DialogHeader>
          <FieldGroup className="grid gap-4 sm:grid-cols-2">
            <form.AppField name="displayName">{(f) => <f.TextField label="Ad soyad" required autoComplete="off" />}</form.AppField>
            <form.AppField name="email">{(f) => <f.TextField label="E-posta" type="email" autoComplete="off" />}</form.AppField>
            <form.AppField name="login">
              {(f) => <f.TextField label="Giriş adı" required autoComplete="off" description="Küçük harf, rakam ve . _ - @" />}
            </form.AppField>
            <form.AppField name="password">
              {(f) => <f.TextField label="İlk parola" type="password" required autoComplete="new-password" description="En az 10 karakter." />}
            </form.AppField>
            <form.AppField name="role">{(f) => <f.SelectField label="Rol" required options={roleOptions(org.role)} description={ROLE_TEXT} className="sm:col-span-2" />}</form.AppField>
          </FieldGroup>
          <FormFailure message={failure} />
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Vazgeç
              </Button>
            </DialogClose>
            <form.AppForm>
              <form.SubmitButton>
                <Plus /> Ekle
              </form.SubmitButton>
            </form.AppForm>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function EditMemberDialog({ org, member, onClose }: { org: PortalMembership; member: MemberView; onClose: () => void }) {
  const changed = useMembersChanged(org.tenantId);
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { role: member.role as string, seat: member.seat, active: member.status === 'active' },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        await organization.updateMember(org.tenantId, member.userId, { role: v.role as TenantRole, seat: v.seat, status: v.active ? 'active' : 'disabled' });
        toast.success('Üyelik kaydedildi.');
        onClose();
        await changed();
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-lg">
        <form
          noValidate
          className="flex flex-col gap-5"
          onSubmit={(e) => {
            e.preventDefault();
            void form.handleSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>{member.displayName}</DialogTitle>
            <DialogDescription>Rolü, koltuğu ve üyeliği.</DialogDescription>
          </DialogHeader>
          <FieldGroup>
            <form.AppField name="role">{(f) => <f.SelectField label="Rol" options={roleOptions(org.role)} description={ROLE_TEXT} />}</form.AppField>
            <form.AppField name="seat">{(f) => <f.SwitchField label="Koltuk" description="Koltuğu olmayan üye kurumun sayfalarını açamaz." />}</form.AppField>
            <form.AppField name="active">{(f) => <f.SwitchField label="Üyelik etkin" description="Kapatılan üyelik kurumda hiçbir şey göremez." />}</form.AppField>
          </FieldGroup>
          <FormFailure message={failure} />
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Vazgeç
              </Button>
            </DialogClose>
            <form.AppForm>
              <form.SubmitButton>Kaydet</form.SubmitButton>
            </form.AppForm>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function Members() {
  const { org } = Route.useRouteContext();
  const members = useSuspenseQuery(membersQuery(org.tenantId)).data;
  const portal = useSuspenseQuery(orgPortalQuery(org.tenantId)).data;
  const [adding, setAdding] = useState(false);
  const [editing, setEditing] = useState<MemberView | null>(null);
  const full = portal.seatsUsed >= portal.seatLimit;
  const used = portal.seatLimit ? Math.min(100, Math.round((portal.seatsUsed / portal.seatLimit) * 100)) : 100;

  const columns: Column<MemberView>[] = [
    {
      id: 'name',
      header: 'Ad',
      cell: ({ row }) => (
        <div className="flex items-center gap-3">
          <Avatar className="size-8">
            <AvatarFallback className="text-xs">{initials(row.original.displayName)}</AvatarFallback>
          </Avatar>
          <div className="grid leading-tight">
            <span className="truncate font-medium">{row.original.displayName}</span>
            <span className="text-muted-foreground truncate text-xs">{row.original.email ?? 'E-postası yok'}</span>
          </div>
        </div>
      ),
    },
    { id: 'role', header: 'Rol', size: 170, cell: ({ row }) => roleLabel(row.original.role) },
    {
      id: 'seat',
      header: 'Koltuk',
      size: 110,
      cell: ({ row }) =>
        row.original.seat ? (
          <span className="inline-flex items-center gap-1.5">
            <Check className="text-success-foreground size-4" /> Var
          </span>
        ) : (
          <span className="text-muted-foreground">Yok</span>
        ),
    },
    {
      id: 'status',
      header: 'Durum',
      size: 120,
      cell: ({ row }) => (row.original.status === 'active' ? <StatusBadge tone="success">Etkin</StatusBadge> : <StatusBadge tone="neutral">Kapalı</StatusBadge>),
    },
    {
      id: 'act',
      header: '',
      size: 110,
      cell: ({ row }) => (
        <Button
          variant="ghost"
          size="sm"
          onClick={(e) => {
            e.stopPropagation();
            setEditing(row.original);
          }}
        >
          <Pencil /> Düzenle
        </Button>
      ),
    },
  ];

  return (
    <Page>
      <PageHeader
        title="Üyeler"
        description="Kurumunuzun hesapları: kim ne yapabilir, kimin koltuğu var."
        actions={
          <Button onClick={() => setAdding(true)} disabled={full}>
            <Plus /> Üye ekle
          </Button>
        }
      />
      <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
        <Card className="order-2 gap-0 overflow-hidden py-0 lg:order-1">
          <DataTable
            columns={columns}
            data={members}
            getRowId={(m) => m.userId}
            onRowClick={(m) => setEditing(m)}
            emptyMessage={<ListEmpty icon={Users} title="Üye yok" description="Kuruma ilk üyeyi “Üye ekle” ile ekleyin." />}
          />
        </Card>
        <div className="order-1 flex flex-col gap-4 lg:order-2">
          <Card className="gap-4">
            <CardHeader>
              <CardDescription>Koltuklar</CardDescription>
              <CardTitle className="tabular text-2xl">
                {portal.seatsUsed} <span className="text-muted-foreground text-base font-normal">/ {portal.seatLimit}</span>
              </CardTitle>
            </CardHeader>
            <CardContent className="flex flex-col gap-2">
              <Progress value={used} aria-label="Kullanılan koltuk" />
              <p className="text-muted-foreground text-xs">Koltuk sayısını sistem yönetimi belirler. Koltuğu olmayan üye kurumun sayfalarını açamaz.</p>
            </CardContent>
          </Card>
          {full && (
            <Alert className="border-warning/30 bg-warning/5">
              <TriangleAlert className="text-warning-foreground" />
              <AlertTitle>Koltuklar dolu</AlertTitle>
              <AlertDescription>Yeni üye için bir üyenin koltuğunu boşaltın ya da sistem yönetiminden koltuk isteyin.</AlertDescription>
            </Alert>
          )}
        </div>
      </div>
      {adding && <AddMemberDialog org={org} onClose={() => setAdding(false)} />}
      {editing && <EditMemberDialog org={org} member={editing} onClose={() => setEditing(null)} />}
    </Page>
  );
}
