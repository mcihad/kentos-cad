// A professional's applications: the list and a new one.
import { Outlet, createFileRoute } from '@tanstack/react-router';

export const Route = createFileRoute('/_app/mesleki/basvurular')({
  staticData: { crumb: 'Başvurularım' },
  component: Outlet,
});
