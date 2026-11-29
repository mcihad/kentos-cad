// What the pages read, as TanStack Query's queries (docs/adr/9005): one key per endpoint and its arguments, so a
// change invalidates exactly what shows it. The functions themselves are portal.ts's, typed by the contracts.
import { queryOptions } from '@tanstack/react-query';
import {
  account,
  cloud,
  dossier,
  fees,
  holidays,
  organization,
  platform,
  portal,
  professional,
  signing,
  statistics,
  type ListAsk,
} from './portal';
import type { ProfessionalStatus } from './types';

export const meQuery = queryOptions({ queryKey: ['me'], queryFn: portal.me, staleTime: 60_000 });

/** The catalog changes with a release only. */
export const catalogQuery = queryOptions({ queryKey: ['catalog'], queryFn: portal.catalog, staleTime: Infinity, retry: 1 });

export const signupInfoQuery = queryOptions({ queryKey: ['signup'], queryFn: portal.signupInfo, staleTime: 0, gcTime: 0 });

export const notificationsQuery = (unread = false) =>
  queryOptions({ queryKey: ['notifications', { unread }], queryFn: () => portal.notifications(unread) });

export const municipalitiesQuery = queryOptions({ queryKey: ['municipalities'], queryFn: portal.municipalities, staleTime: 300_000 });

export const projectsQuery = (view: 'mine' | 'organization', tenant?: string) =>
  queryOptions({ queryKey: ['projects', view, tenant ?? null], queryFn: () => portal.projects(view, tenant) });

// The platform's administration.
export const platformSummaryQuery = queryOptions({ queryKey: ['platform', 'summary'], queryFn: platform.summary });
export const tenantsQuery = queryOptions({ queryKey: ['platform', 'tenants'], queryFn: platform.tenants });
export const tenantQuery = (id: string) => queryOptions({ queryKey: ['platform', 'tenants', id], queryFn: () => platform.tenant(id) });
export const usersQuery = (q?: string) => queryOptions({ queryKey: ['platform', 'users', q ?? ''], queryFn: () => platform.users(q) });
export const professionalsQuery = (status?: ProfessionalStatus) =>
  queryOptions({ queryKey: ['platform', 'professionals', status ?? null], queryFn: () => platform.professionals(status) });
export const eventsQuery = (limit = 200) => queryOptions({ queryKey: ['platform', 'events', limit], queryFn: () => platform.events(limit) });
export const platformSettingsQuery = queryOptions({ queryKey: ['platform', 'settings'], queryFn: platform.settings });
export const retentionQuery = queryOptions({ queryKey: ['platform', 'retention'], queryFn: platform.retention });
export const holidaysQuery = (year: number) => queryOptions({ queryKey: ['holidays', year], queryFn: () => holidays.list(year) });

// An organisation's.
export const orgSummaryQuery = (tenant: string) =>
  queryOptions({ queryKey: ['org', tenant, 'summary'], queryFn: () => organization.summary(tenant) });
export const orgPortalQuery = (tenant: string) =>
  queryOptions({ queryKey: ['org', tenant, 'portal'], queryFn: () => organization.portal(tenant) });
export const orgDossiersQuery = (tenant: string, ask: ListAsk) =>
  queryOptions({ queryKey: ['org', tenant, 'dossiers', ask], queryFn: () => organization.dossiers(tenant, ask) });
export const directoryQuery = (tenant: string, q?: string, profession?: string) =>
  queryOptions({
    queryKey: ['org', tenant, 'directory', q ?? '', profession ?? ''],
    queryFn: () => organization.directory(tenant, q, profession),
  });
export const membersQuery = (tenant: string) =>
  queryOptions({ queryKey: ['org', tenant, 'members'], queryFn: () => organization.members(tenant) });
export const statisticsQuery = (tenant: string, from: string, to: string) =>
  queryOptions({ queryKey: ['org', tenant, 'statistics', from, to], queryFn: () => statistics.page(tenant, from, to) });
export const feeSchedulesQuery = (tenant: string) =>
  queryOptions({ queryKey: ['org', tenant, 'fees'], queryFn: () => fees.schedules(tenant) });
export const feeScheduleQuery = (tenant: string, id: string) =>
  queryOptions({ queryKey: ['org', tenant, 'fees', id], queryFn: () => fees.schedule(tenant, id) });
export const feeTemplateQuery = (tenant: string) =>
  queryOptions({ queryKey: ['org', tenant, 'fees', 'template'], queryFn: () => fees.template(tenant), staleTime: Infinity });

// A professional's.
export const proSummaryQuery = queryOptions({ queryKey: ['pro', 'summary'], queryFn: professional.summary });
export const proDossiersQuery = (ask: ListAsk) =>
  queryOptions({ queryKey: ['pro', 'dossiers', ask], queryFn: () => professional.dossiers(ask) });

// A dossier's.
export const dossierQuery = (id: string) => queryOptions({ queryKey: ['dossier', id], queryFn: () => dossier.get(id) });
export const dossierFeesQuery = (id: string) => queryOptions({ queryKey: ['dossier', id, 'fees'], queryFn: () => fees.ofDossier(id) });
export const dossierSignaturesQuery = (id: string) =>
  queryOptions({ queryKey: ['dossier', id, 'signatures'], queryFn: () => signing.signatures(id) });
export const signingTrustQuery = queryOptions({ queryKey: ['signing', 'trust'], queryFn: signing.trust, staleTime: 300_000 });

// The account's.
export const sessionsQuery = queryOptions({ queryKey: ['account', 'sessions'], queryFn: account.sessions });
export const tokensQuery = queryOptions({ queryKey: ['account', 'tokens'], queryFn: account.tokens });
export const notificationSettingsQuery = queryOptions({
  queryKey: ['account', 'notification-settings'],
  queryFn: account.notificationSettings,
});

// A cloud project's.
export const projectDetailsQuery = (tenant: string, project: string) =>
  queryOptions({ queryKey: ['project', tenant, project], queryFn: () => cloud.details(tenant, project) });
export const revisionsQuery = (tenant: string, project: string) =>
  queryOptions({ queryKey: ['project', tenant, project, 'revisions'], queryFn: () => cloud.revisions(tenant, project) });
export const attachmentsQuery = (tenant: string, project: string) =>
  queryOptions({ queryKey: ['project', tenant, project, 'attachments'], queryFn: () => cloud.attachments(tenant, project) });
export const recordsQuery = (tenant: string, project: string, limit: number) =>
  queryOptions({ queryKey: ['project', tenant, project, 'records', limit], queryFn: () => cloud.records(tenant, project, limit) });
