// Signing in (docs/adr/9000 §12): the login and the password; afterwards the page asked for, else the first place the
// person works in. The server's sentence says why it refused (a wrong password, a locked or closed account).
import { useQueryClient } from '@tanstack/react-query';
import { Link, createFileRoute, redirect, useRouter } from '@tanstack/react-router';
import { CircleAlert, LogIn } from 'lucide-react';
import { useState } from 'react';
import { z } from 'zod';
import { meQuery } from '@/api/queries';
import { portal } from '@/api/portal';
import { AuthLayout } from '@/components/auth-layout';
import { useAppForm } from '@/components/form';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { FieldGroup } from '@/components/ui/field';
import { contextsOf, homePath } from '@/lib/contexts';
import { messageOf } from '@/lib/errors';

const search = z.object({ sonra: z.string().optional() });

export const Route = createFileRoute('/giris')({
  validateSearch: search,
  beforeLoad: async ({ context, search }) => {
    // Already signed in: on to where they were going.
    const me = await context.queryClient.fetchQuery(meQuery).catch(() => null);
    if (me) {
      const first = contextsOf(me)[0];
      throw redirect({ href: safeNext(search.sonra) ?? (first ? homePath(first) : '/') });
    }
  },
  component: LoginPage,
});

/** A page of the portal's own to go to, never another site. */
function safeNext(next: string | undefined): string | null {
  return next && next.startsWith('/') && !next.startsWith('//') && !next.startsWith('/giris') ? next : null;
}

function LoginPage() {
  const { sonra } = Route.useSearch();
  const router = useRouter();
  const client = useQueryClient();
  const [failure, setFailure] = useState<string | null>(null);

  const form = useAppForm({
    defaultValues: { login: '', password: '' },
    validators: {
      onSubmit: z.object({
        login: z.string().trim().min(1, 'Giriş adınızı yazın.'),
        password: z.string().min(1, 'Parolanızı yazın.'),
      }),
    },
    onSubmit: async ({ value }) => {
      setFailure(null);
      try {
        await portal.login(value.login.trim(), value.password);
        const me = await client.fetchQuery({ ...meQuery, staleTime: 0 });
        const first = contextsOf(me)[0];
        router.history.push(safeNext(sonra) ?? (first ? homePath(first) : '/'));
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });

  return (
    <AuthLayout>
      <form
        className="flex flex-col gap-6"
        noValidate
        onSubmit={(e) => {
          e.preventDefault();
          void form.handleSubmit();
        }}
      >
        <div className="flex flex-col gap-1.5">
          <h1 className="text-2xl font-semibold tracking-tight">Oturum açın</h1>
          <p className="text-muted-foreground text-sm text-balance">
            Belediyeler, mimarlar, harita ve inşaat mühendisleri dosyalarını burada karşılıklı yürütür.
          </p>
        </div>
        {failure && (
          <Alert variant="destructive">
            <CircleAlert />
            <AlertTitle>Oturum açılamadı</AlertTitle>
            <AlertDescription>{failure}</AlertDescription>
          </Alert>
        )}
        <FieldGroup>
          <form.AppField name="login">
            {(f) => <f.TextField label="Giriş adı" autoComplete="username" autoFocus required />}
          </form.AppField>
          <form.AppField name="password">
            {(f) => <f.TextField label="Parola" type="password" autoComplete="current-password" required />}
          </form.AppField>
        </FieldGroup>
        <form.AppForm>
          <form.SubmitButton className="w-full">
            <LogIn /> Oturum aç
          </form.SubmitButton>
        </form.AppForm>
        <p className="text-muted-foreground text-center text-sm">
          Meslek mensubu musunuz?{' '}
          <Link to="/kayit" className="text-foreground font-medium underline underline-offset-4">
            Hesap açın
          </Link>
        </p>
      </form>
    </AuthLayout>
  );
}
