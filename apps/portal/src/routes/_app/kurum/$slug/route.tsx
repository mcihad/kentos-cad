// An organisation's pages (docs/adr/9000 §6, §18): a municipality's or an office's, for its members whose membership
// can be used now (active, with a seat, in an active organisation).
import { Outlet, createFileRoute } from '@tanstack/react-router';
import { AccessError } from '@/lib/errors';

export const Route = createFileRoute('/_app/kurum/$slug')({
  beforeLoad: ({ context, params }) => {
    const org = context.me.organizations.find((o) => o.tenantSlug === params.slug);
    if (!org) throw new AccessError('Kurum bulunamadı', 'Bu kurumun üyesi değilsiniz ya da böyle bir kurum yok.');
    if (!org.usable) {
      throw new AccessError(
        'Üyelik kullanılamıyor',
        `“${org.tenantName}” kurumundaki üyeliğiniz şu an kullanılamıyor (koltuk ya da üyelik kapalı); kurum yöneticinize başvurun.`,
      );
    }
    return { org };
  },
  loader: ({ context }) => ({ crumb: context.org.tenantName }),
  component: Outlet,
});
