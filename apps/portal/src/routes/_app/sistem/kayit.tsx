// The platform's audit record (docs/adr/9000 §3): every change to organisations, accounts and professionals'
// registrations, and the files the scan turned back. The record is never deleted.
import { useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { eventsQuery } from '@/api/queries';
import { Page, PageHeader, Section } from '@/components/page';
import { EventList } from '@/features/admin/events';

export const Route = createFileRoute('/_app/sistem/kayit')({
  loader: ({ context }) => context.queryClient.ensureQueryData(eventsQuery(300)),
  staticData: { crumb: 'Denetim kaydı' },
  component: Audit,
});

function Audit() {
  const events = useSuspenseQuery(eventsQuery(300)).data;
  return (
    <Page className="max-w-5xl">
      <PageHeader
        title="Denetim kaydı"
        description="Kurumların, hesapların ve meslek mensubu kayıtlarının her değişikliği ve taramanın geri çevirdiği dosyalar: kim, ne zaman, ne yaptı. Kayıt silinmez."
      />
      <Section title="Son işlemler" description={`Son ${events.length} kayıt, en yeni önce`}>
        <EventList events={events} />
      </Section>
    </Page>
  );
}
