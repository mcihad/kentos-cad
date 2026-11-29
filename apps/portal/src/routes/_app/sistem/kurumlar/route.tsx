// The organisations on the platform: the list and one organisation.
import { Outlet, createFileRoute } from '@tanstack/react-router';

export const Route = createFileRoute('/_app/sistem/kurumlar')({
  staticData: { crumb: 'Kurumlar' },
  component: Outlet,
});
