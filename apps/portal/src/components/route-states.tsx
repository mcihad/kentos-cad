// What a page shows while it loads, when it fails and when its address names nothing (docs/adr/9005).
import { Link, type ErrorComponentProps, useRouter } from '@tanstack/react-router';
import { CircleAlert, Compass, Lock, RotateCcw } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Skeleton } from '@/components/ui/skeleton';
import { AccessError, messageOf } from '@/lib/errors';

/** A page loading: the shape of a header and its cards, not a spinner in the middle. */
export function PagePending() {
  return (
    <div className="flex flex-col gap-6 p-4 md:p-6" aria-busy="true" aria-label="Yükleniyor">
      <div className="flex flex-col gap-2">
        <Skeleton className="h-7 w-64" />
        <Skeleton className="h-4 w-96 max-w-full" />
      </div>
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        {Array.from({ length: 4 }, (_, i) => (
          <Skeleton key={i} className="h-28 rounded-xl" />
        ))}
      </div>
      <Skeleton className="h-80 rounded-xl" />
    </div>
  );
}

export function PageError({ error, reset }: ErrorComponentProps) {
  const router = useRouter();
  const access = error instanceof AccessError;
  return (
    <div className="flex flex-1 items-center justify-center p-6">
      <Empty className="max-w-lg border">
        <EmptyHeader>
          <EmptyMedia variant="icon">{access ? <Lock /> : <CircleAlert />}</EmptyMedia>
          <EmptyTitle>{access ? error.title : 'Sayfa açılamadı'}</EmptyTitle>
          <EmptyDescription>{messageOf(error)}</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <div className="flex gap-2">
            {!access && (
              <Button
                onClick={() => {
                  reset();
                  void router.invalidate();
                }}
              >
                <RotateCcw /> Yeniden dene
              </Button>
            )}
            <Button variant="outline" asChild>
              <Link to="/">Ana sayfaya dön</Link>
            </Button>
          </div>
        </EmptyContent>
      </Empty>
    </div>
  );
}

export function NotFound() {
  return (
    <div className="flex flex-1 items-center justify-center p-6">
      <Empty className="max-w-lg border">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Compass />
          </EmptyMedia>
          <EmptyTitle>Bu adreste bir sayfa yok</EmptyTitle>
          <EmptyDescription>Bağlantı eskimiş ya da adres yanlış yazılmış olabilir.</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <Button variant="outline" asChild>
            <Link to="/">Ana sayfaya dön</Link>
          </Button>
        </EmptyContent>
      </Empty>
    </div>
  );
}
