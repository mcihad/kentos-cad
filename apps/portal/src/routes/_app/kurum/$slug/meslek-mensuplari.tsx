// A municipality's directory of professionals (docs/adr/9000 §4): verified architects, surveyors and engineers who
// chose to be listed, and those it has dossiers with; a transfer starts from here.
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { Link, createFileRoute, useNavigate } from '@tanstack/react-router';
import { BadgeCheck, Search, Send } from 'lucide-react';
import { useEffect, useState } from 'react';
import { z } from 'zod';
import { directoryQuery } from '@/api/queries';
import type { ProfessionalCard } from '@/api/types';
import { type Column, DataTable } from '@/components/data-table';
import { ListEmpty } from '@/components/list-empty';
import { Page, PageHeader } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useCatalog } from '@/hooks/use-session';
import { chamberOf, professionLabel, professionalStatus } from '@/lib/catalog';
import { isOrgManager } from '@/lib/contexts';
import { AccessError } from '@/lib/errors';
import { initials } from '@/lib/format';

export const Route = createFileRoute('/_app/kurum/$slug/meslek-mensuplari')({
  validateSearch: z.object({ ara: z.string().optional().catch(undefined), meslek: z.string().optional().catch(undefined) }),
  beforeLoad: ({ context }) => {
    if (context.org.category !== 'municipality') throw new AccessError('Sayfa bulunamadı', 'Meslek mensubu dizini belediyeler içindir.');
  },
  staticData: { crumb: 'Meslek mensupları' },
  component: Directory,
});

function Directory() {
  const { org } = Route.useRouteContext();
  const search = Route.useSearch();
  const navigate = useNavigate();
  const catalog = useCatalog();
  const [text, setText] = useState(search.ara ?? '');
  const people = useQuery({ ...directoryQuery(org.tenantId, search.ara, search.meslek), placeholderData: keepPreviousData });
  const manager = isOrgManager(org);

  useEffect(() => {
    const t = window.setTimeout(() => {
      const q = text.trim() || undefined;
      if (q !== (search.ara || undefined)) void navigate({ to: '.', search: (s: typeof search) => ({ ...s, ara: q }), replace: true });
    }, 300);
    return () => window.clearTimeout(t);
  }, [text, search.ara, navigate]);

  const columns: Column<ProfessionalCard>[] = [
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
            <span className="text-muted-foreground truncate text-xs">{row.original.officeName ?? 'Bürosu belirtilmemiş'}</span>
          </div>
        </div>
      ),
    },
    {
      id: 'profession',
      header: 'Meslek',
      size: 220,
      cell: ({ row }) => (
        <div className="grid leading-tight">
          <span className="truncate">{professionLabel(catalog, row.original.profession)}</span>
          <span className="text-muted-foreground truncate text-xs">{chamberOf(catalog, row.original.profession)}</span>
        </div>
      ),
    },
    { id: 'chamberNo', header: 'Sicil no', size: 110, cell: ({ row }) => <span className="tabular">{row.original.chamberNo}</span> },
    { id: 'province', header: 'İl', size: 110, cell: ({ row }) => row.original.province ?? <span className="text-muted-foreground">—</span> },
    {
      id: 'dossiers',
      header: 'Dosyalarımız',
      size: 120,
      meta: { headerClassName: 'text-right whitespace-nowrap', cellClassName: 'text-right' },
      cell: ({ row }) => <span className="tabular">{row.original.dossiers}</span>,
    },
    {
      id: 'status',
      header: 'Kayıt',
      size: 140,
      cell: ({ row }) => {
        const st = professionalStatus(catalog, row.original.status);
        return <StatusBadge tone={st.tone}>{st.label}</StatusBadge>;
      },
    },
    ...(manager
      ? [
          {
            id: 'act',
            header: '',
            size: 120,
            cell: ({ row }) =>
              row.original.status === 'verified' ? (
                <Button variant="ghost" size="sm" asChild onClick={(e) => e.stopPropagation()}>
                  <Link to="/kurum/$slug/aktarimlar/yeni" params={{ slug: org.tenantSlug }} search={{ 'meslek-mensubu': row.original.userId }}>
                    <Send /> İş aktar
                  </Link>
                </Button>
              ) : null,
          } satisfies Column<ProfessionalCard>,
        ]
      : []),
  ];

  return (
    <Page>
      <PageHeader
        title="Meslek mensupları"
        description="Doğrulanmış mimarlar, harita ve inşaat mühendisleri; kurumunuzla dosyası olanlar da burada. Bir işi buradan aktarabilirsiniz."
      />
      <Card className="gap-0 overflow-hidden py-0">
        <div className="flex flex-col gap-3 border-b p-3 sm:flex-row sm:items-center">
          <InputGroup className="h-9 w-full sm:w-80">
            <InputGroupAddon>
              <Search />
            </InputGroupAddon>
            <InputGroupInput type="search" value={text} onChange={(e) => setText(e.target.value)} placeholder="Ad, sicil no ya da büro adı…" aria-label="Meslek mensubu ara" />
          </InputGroup>
          <Select
            value={search.meslek ?? 'all'}
            onValueChange={(v) => void navigate({ to: '.', search: (s: typeof search) => ({ ...s, meslek: v === 'all' ? undefined : v }) })}
          >
            <SelectTrigger className="h-9 w-full sm:w-60" aria-label="Meslek">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">Bütün meslekler</SelectItem>
              {(catalog?.professions ?? []).map((p) => (
                <SelectItem key={p.code} value={p.code}>
                  {p.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <span className="text-muted-foreground text-sm sm:ml-auto">{people.data ? `${people.data.length} kişi` : ''}</span>
        </div>
        <DataTable
          columns={columns}
          data={people.data}
          isLoading={people.isPending}
          getRowId={(p) => p.userId}
          emptyMessage={
            <ListEmpty
              icon={BadgeCheck}
              title="Meslek mensubu bulunamadı"
              description="Aramanızı değiştirin. Yalnız doğrulanmış ve dizinde görünmeyi seçmiş meslek mensupları ile dosyanız olanlar listelenir."
            />
          }
        />
      </Card>
    </Page>
  );
}
