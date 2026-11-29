// The cloud projects of a place (docs/adr/9000 §15): an organisation's or a professional's own, each with the caller's
// role in it; each row opens the project's page.
import { useRouter } from '@tanstack/react-router';
import { Box, Database } from 'lucide-react';
import type { ReactNode } from 'react';
import type { ProjectSummary } from '@/api/types';
import { type Column, DataTable } from '@/components/data-table';
import { Badge } from '@/components/reui/badge';
import { moment } from '@/lib/format';
import { roleName } from './access';

export function projectPath(p: ProjectSummary): string {
  return `/proje/${p.tenantId}/${p.id}`;
}

const columns: Column<ProjectSummary>[] = [
  {
    id: 'name',
    header: 'Proje',
    cell: ({ row }) => {
      const p = row.original;
      const Icon = p.storage === 'file' ? Box : Database;
      return (
        <div className="flex items-center gap-3">
          <span className="bg-primary/10 text-primary flex size-9 shrink-0 items-center justify-center rounded-lg">
            <Icon className="size-4" />
          </span>
          <div className="grid min-w-0 leading-tight">
            <span className="truncate font-medium">{p.name}</span>
            <span className="text-muted-foreground truncate text-xs">{p.description || (p.storage === 'file' ? 'Dosya projesi' : 'Veritabanı projesi')}</span>
          </div>
        </div>
      );
    },
  },
  { id: 'tenant', header: 'Çalışma alanı', size: 200, cell: ({ row }) => (row.original.tenantKind === 'personal' ? 'Kişisel alan' : row.original.tenantName) },
  {
    id: 'storage',
    header: 'Saklama',
    size: 130,
    cell: ({ row }) => (
      <Badge variant="outline" radius="full">
        {row.original.storage === 'file' ? 'Dosya' : 'Veritabanı'}
      </Badge>
    ),
  },
  { id: 'role', header: 'Rolünüz', size: 140, cell: ({ row }) => roleName(row.original.access.role) },
  {
    id: 'updated',
    header: 'Son değişiklik',
    size: 150,
    cell: ({ row }) => <span className="text-muted-foreground tabular whitespace-nowrap">{moment(row.original.updatedAt)}</span>,
  },
];

export function ProjectsTable({ projects, isLoading, empty }: { projects: ProjectSummary[] | undefined; isLoading?: boolean; empty: ReactNode }) {
  const router = useRouter();
  return (
    <DataTable
      columns={columns}
      data={projects}
      isLoading={isLoading}
      getRowId={(p) => p.id}
      onRowClick={(p) => router.history.push(projectPath(p))}
      emptyMessage={empty}
    />
  );
}
