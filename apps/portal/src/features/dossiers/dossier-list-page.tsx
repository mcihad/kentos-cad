// A list of dossiers (docs/adr/9000 §5): what waits for the reader, what is open or closed, all of them, the
// archive; a search over titles, numbers, people and parcels; for a municipality, what is assigned to the reader.
// The list, the search and the page are in the address, so a list is a link.
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { useNavigate, useRouter } from '@tanstack/react-router';
import { ChevronLeft, ChevronRight, Search, UserRoundCheck } from 'lucide-react';
import { type ReactNode, useEffect, useState } from 'react';
import type { ListAsk } from '@/api/portal';
import type { DossierDirection, DossierList, DossierSummary } from '@/api/types';
import { DataTable } from '@/components/data-table';
import { Page, PageHeader } from '@/components/page';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Toggle } from '@/components/ui/toggle';
import { DossierItems } from './dossier-items';
import { askOf, type ListKey, type ListSearch } from './list-search';
import { dossierColumns, type Reader } from './shared';

type Tab = { key: ListKey; label: string; count?: number };

export function DossierListPage({
  title,
  description,
  actions,
  reader,
  direction,
  search,
  fallback,
  tabs,
  queryKey,
  fetch,
  linkOf,
  mineToggle = false,
  searchPlaceholder,
  empty,
}: {
  title: string;
  description: string;
  actions?: ReactNode;
  reader: Reader;
  direction: DossierDirection;
  search: ListSearch;
  fallback: ListKey;
  tabs: Tab[];
  queryKey: readonly unknown[];
  fetch: (ask: ListAsk) => Promise<DossierList>;
  linkOf: (d: DossierSummary) => string;
  mineToggle?: boolean;
  searchPlaceholder: string;
  empty: ReactNode;
}) {
  const navigate = useNavigate();
  const router = useRouter();
  const ask = askOf(direction, search, fallback, reader === 'professional');
  const list = useQuery({ queryKey: [...queryKey, ask], queryFn: () => fetch(ask), placeholderData: keepPreviousData });
  const [text, setText] = useState(search.ara ?? '');
  const current = search.liste ?? fallback;
  const size = search.boyut ?? 25;
  const page = search.sayfa ?? 1;
  const turn = (to: number) => void navigate({ to: '.', search: (s: ListSearch) => ({ ...s, sayfa: to > 1 ? to : undefined }) });

  // The search goes into the address after the typing stops.
  useEffect(() => {
    const t = window.setTimeout(() => {
      const q = text.trim() || undefined;
      if (q !== (search.ara || undefined)) void navigate({ to: '.', search: (s: ListSearch) => ({ ...s, ara: q, sayfa: undefined }), replace: true });
    }, 300);
    return () => window.clearTimeout(t);
  }, [text, search.ara, navigate]);

  return (
    <Page>
      <PageHeader title={title} description={description} actions={actions} />
      <Card className="gap-0 overflow-hidden py-0">
        <div className="flex flex-col gap-3 border-b p-3 lg:flex-row lg:items-center lg:justify-between">
          <Tabs
            className="-mx-3 overflow-x-auto px-3 [scrollbar-width:none] lg:mx-0 lg:px-0"
            value={current}
            onValueChange={(v) =>
              void navigate({ to: '.', search: (s: ListSearch) => ({ ...s, liste: v === fallback ? undefined : (v as ListKey), sayfa: undefined }) })
            }
          >
            <TabsList className="h-9 w-max">
              {tabs.map((t) => (
                <TabsTrigger key={t.key} value={t.key} className="gap-1.5 px-3">
                  {t.label}
                  {t.count !== undefined && t.count > 0 && (
                    <span className="bg-primary/10 text-primary tabular rounded-full px-1.5 text-[11px] leading-4 font-semibold">{t.count}</span>
                  )}
                </TabsTrigger>
              ))}
            </TabsList>
          </Tabs>
          <div className="flex items-center gap-2">
            {mineToggle && (
              <Toggle
                variant="outline"
                size="sm"
                pressed={Boolean(search.bana)}
                onPressedChange={(on) => void navigate({ to: '.', search: (s: ListSearch) => ({ ...s, bana: on || undefined, sayfa: undefined }) })}
                className="h-9 gap-1.5"
              >
                <UserRoundCheck /> Bana atananlar
              </Toggle>
            )}
            <InputGroup className="h-9 w-full lg:w-80">
              <InputGroupAddon>
                <Search />
              </InputGroupAddon>
              <InputGroupInput type="search" value={text} onChange={(e) => setText(e.target.value)} placeholder={searchPlaceholder} aria-label={searchPlaceholder} />
            </InputGroup>
          </div>
        </div>
        {/* A phone reads the list as cards: a table's columns do not fit its width. */}
        <div className="md:hidden">
          {list.isPending ? (
            <div className="flex flex-col gap-2 p-3">
              {[0, 1, 2].map((i) => (
                <Skeleton key={i} className="h-16 w-full" />
              ))}
            </div>
          ) : (
            <>
              <DossierItems
                items={list.data?.items ?? []}
                hrefOf={linkOf}
                counterpart={(d) => (reader === 'municipality' ? d.professionalName : d.tenantName)}
                empty={empty}
              />
              {(list.data?.total ?? 0) > size && (
                <div className="flex items-center justify-between gap-2 border-t px-3 py-2.5 text-sm">
                  <Button variant="outline" size="sm" disabled={page <= 1} onClick={() => turn(page - 1)}>
                    <ChevronLeft /> Önceki
                  </Button>
                  <span className="text-muted-foreground tabular text-xs">
                    {(page - 1) * size + 1}–{Math.min(page * size, list.data?.total ?? 0)} / {list.data?.total}
                  </span>
                  <Button variant="outline" size="sm" disabled={page * size >= (list.data?.total ?? 0)} onClick={() => turn(page + 1)}>
                    Sonraki <ChevronRight />
                  </Button>
                </div>
              )}
            </>
          )}
        </div>
        <div className="hidden md:block">
        <DataTable
          columns={dossierColumns(reader, direction)}
          data={list.data?.items}
          total={list.data?.total ?? 0}
          isLoading={list.isPending}
          getRowId={(d) => d.id}
          pagination={{ pageIndex: (search.sayfa ?? 1) - 1, pageSize: size }}
          onPaginationChange={(p) =>
            void navigate({
              to: '.',
              search: (s: ListSearch) => ({ ...s, sayfa: p.pageIndex > 0 ? p.pageIndex + 1 : undefined, boyut: p.pageSize === 25 ? undefined : p.pageSize }),
            })
          }
          onRowClick={(d) => router.history.push(linkOf(d))}
          emptyMessage={empty}
        />
        </div>
      </Card>
    </Page>
  );
}
