// The portal's first page: the first place the person works in; a person with none is told so.
import { Link, createFileRoute, redirect } from '@tanstack/react-router';
import { Lock } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { contextsOf, homePath } from '@/lib/contexts';

export const Route = createFileRoute('/_app/')({
  beforeLoad: ({ context }) => {
    const first = contextsOf(context.me)[0];
    if (first) throw redirect({ href: homePath(first) });
  },
  component: NoPlace,
});

function NoPlace() {
  return (
    <div className="flex flex-1 items-center justify-center p-6">
      <Empty className="max-w-lg border">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Lock />
          </EmptyMedia>
          <EmptyTitle>Çalışma yeri yok</EmptyTitle>
          <EmptyDescription>
            Hesabınız henüz bir kuruma üye değil ve meslek mensubu kaydı da yok. Sistem yöneticisine başvurun.
          </EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <Button variant="outline" asChild>
            <Link to="/hesabim">Hesabıma git</Link>
          </Button>
        </EmptyContent>
      </Empty>
    </div>
  );
}
