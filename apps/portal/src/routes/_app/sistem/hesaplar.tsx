// Accounts as the platform administrators manage them (docs/adr/9000 §3): every account on the platform, opened,
// closed (its sessions end), given a new password.
import { keepPreviousData, useQuery, useQueryClient } from '@tanstack/react-query';
import { createFileRoute, useNavigate } from '@tanstack/react-router';
import { KeyRound, Lock, LockOpen, Plus, Search, Users } from 'lucide-react';
import { useEffect, useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { usersQuery } from '@/api/queries';
import { platform } from '@/api/portal';
import type { PlatformUser } from '@/api/types';
import { type Column, DataTable } from '@/components/data-table';
import { FormFailure, useAppForm } from '@/components/form';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { useCatalog, useMe } from '@/hooks/use-session';
import { professionLabel, professionalStatus } from '@/lib/catalog';
import { messageOf } from '@/lib/errors';
import { day, initials } from '@/lib/format';

export const Route = createFileRoute('/_app/sistem/hesaplar')({
  validateSearch: z.object({ ara: z.string().optional().catch(undefined) }),
  staticData: { crumb: 'Hesaplar' },
  component: Accounts,
});

function useUsersChanged() {
  const qc = useQueryClient();
  return () => qc.invalidateQueries({ queryKey: ['platform'] });
}

function NewAccountDialog({ onClose }: { onClose: () => void }) {
  const changed = useUsersChanged();
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { displayName: '', email: '', login: '', password: '' },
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
      }),
    },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        await platform.createUser({ login: v.login.trim(), password: v.password, displayName: v.displayName.trim(), email: v.email.trim() || null });
        toast.success('Hesap açıldı.');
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
            <DialogTitle>Yeni hesap</DialogTitle>
            <DialogDescription>Hesap bir kuruma üye olmadan açılır; kurumun sahibi ya da yöneticisi onu üye yapar.</DialogDescription>
          </DialogHeader>
          <FieldGroup className="grid gap-4 sm:grid-cols-2">
            <form.AppField name="displayName">{(f) => <f.TextField label="Ad soyad" required autoComplete="off" />}</form.AppField>
            <form.AppField name="email">{(f) => <f.TextField label="E-posta" type="email" autoComplete="off" />}</form.AppField>
            <form.AppField name="login">{(f) => <f.TextField label="Giriş adı" required autoComplete="off" />}</form.AppField>
            <form.AppField name="password">
              {(f) => <f.TextField label="İlk parola" type="password" required autoComplete="new-password" description="En az 10 karakter." />}
            </form.AppField>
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
                <Plus /> Hesabı aç
              </form.SubmitButton>
            </form.AppForm>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function PasswordDialog({ u, onClose }: { u: PlatformUser; onClose: () => void }) {
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { password: '' },
    validators: { onSubmit: z.object({ password: z.string().min(10, 'Parola en az 10 karakter olmalı.') }) },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        await platform.editUser(u.id, { password: v.password });
        toast.success('Yeni parola verildi.');
        onClose();
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-md">
        <form
          noValidate
          className="flex flex-col gap-5"
          onSubmit={(e) => {
            e.preventDefault();
            void form.handleSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>{u.displayName}: yeni parola</DialogTitle>
            <DialogDescription>Hesabın açık oturumları kapanır. Yeni parolayı kişiye ayrıca iletin.</DialogDescription>
          </DialogHeader>
          <form.AppField name="password">
            {(f) => <f.TextField label="Yeni parola" type="password" required autoComplete="new-password" description="En az 10 karakter." />}
          </form.AppField>
          <FormFailure message={failure} />
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Vazgeç
              </Button>
            </DialogClose>
            <form.AppForm>
              <form.SubmitButton>Parolayı ver</form.SubmitButton>
            </form.AppForm>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function Kind({ u }: { u: PlatformUser }) {
  const catalog = useCatalog();
  if (u.platformAdmin) return <StatusBadge tone="info" dot={false}>Sistem yöneticisi</StatusBadge>;
  if (u.profession)
    return (
      <StatusBadge tone={u.professionalStatus ? professionalStatus(catalog, u.professionalStatus).tone : 'neutral'} dot={false}>
        {professionLabel(catalog, u.profession)}
      </StatusBadge>
    );
  return (
    <StatusBadge tone="neutral" dot={false}>
      {u.organizations ? `${u.organizations} kurum üyesi` : 'Hesap'}
    </StatusBadge>
  );
}

function Accounts() {
  const me = useMe();
  const search = Route.useSearch();
  const navigate = useNavigate();
  const changed = useUsersChanged();
  const [text, setText] = useState(search.ara ?? '');
  const [making, setMaking] = useState(false);
  const [password, setPassword] = useState<PlatformUser | null>(null);
  const users = useQuery({ ...usersQuery(search.ara), placeholderData: keepPreviousData });

  useEffect(() => {
    const t = window.setTimeout(() => {
      const q = text.trim() || undefined;
      if (q !== (search.ara || undefined)) void navigate({ to: '.', search: { ara: q }, replace: true });
    }, 300);
    return () => window.clearTimeout(t);
  }, [text, search.ara, navigate]);

  const toggle = async (u: PlatformUser) => {
    try {
      await platform.editUser(u.id, { status: u.status === 'active' ? 'disabled' : 'active' });
      toast.success(u.status === 'active' ? 'Hesap kapatıldı.' : 'Hesap açıldı.');
      await changed();
    } catch (e) {
      toast.error(messageOf(e));
    }
  };

  const columns: Column<PlatformUser>[] = [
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
    {
      id: 'login',
      header: 'Giriş adı',
      size: 160,
      cell: ({ row }) => (row.original.login ? <span className="font-mono text-xs">{row.original.login}</span> : <span className="text-muted-foreground">Kurum girişi</span>),
    },
    { id: 'kind', header: 'Tür', size: 180, cell: ({ row }) => <Kind u={row.original} /> },
    {
      id: 'status',
      header: 'Durum',
      size: 110,
      cell: ({ row }) => (row.original.status === 'active' ? <StatusBadge tone="success">Etkin</StatusBadge> : <StatusBadge tone="neutral">Kapalı</StatusBadge>),
    },
    { id: 'created', header: 'Açılış', size: 110, cell: ({ row }) => <span className="text-muted-foreground tabular">{day(row.original.createdAt)}</span> },
    {
      id: 'act',
      header: '',
      size: 200,
      cell: ({ row }) => {
        const u = row.original;
        if (u.id === me.user.id) return <span className="text-muted-foreground text-xs">Sizin hesabınız</span>;
        return (
          <div className="flex justify-end gap-1">
            {u.login && (
              <Button variant="ghost" size="sm" onClick={() => setPassword(u)}>
                <KeyRound /> Parola
              </Button>
            )}
            <Button variant={u.status === 'active' ? 'ghost' : 'outline'} size="sm" onClick={() => void toggle(u)}>
              {u.status === 'active' ? <Lock /> : <LockOpen />} {u.status === 'active' ? 'Kapat' : 'Aç'}
            </Button>
          </div>
        );
      },
    },
  ];

  return (
    <Page>
      <PageHeader
        title="Hesaplar"
        description="Platformdaki bütün hesaplar. Kapatılan hesap oturum açamaz, açık oturumları da kapanır."
        actions={
          <Button onClick={() => setMaking(true)}>
            <Plus /> Yeni hesap
          </Button>
        }
      />
      <Card className="gap-0 overflow-hidden py-0">
        <div className="flex flex-col gap-3 border-b p-3 sm:flex-row sm:items-center">
          <InputGroup className="h-9 w-full sm:w-80">
            <InputGroupAddon>
              <Search />
            </InputGroupAddon>
            <InputGroupInput type="search" value={text} onChange={(e) => setText(e.target.value)} placeholder="Ad, e-posta ya da giriş adı…" aria-label="Hesap ara" />
          </InputGroup>
          <span className="text-muted-foreground text-sm sm:ml-auto">{users.data ? `${users.data.length} hesap` : ''}</span>
        </div>
        <DataTable
          columns={columns}
          data={users.data}
          isLoading={users.isPending}
          getRowId={(u) => u.id}
          emptyMessage={<ListEmpty icon={Users} title="Hesap bulunamadı" description="Aramanızı değiştirin." />}
        />
      </Card>
      {making && <NewAccountDialog onClose={() => setMaking(false)} />}
      {password && <PasswordDialog u={password} onClose={() => setPassword(null)} />}
    </Page>
  );
}
