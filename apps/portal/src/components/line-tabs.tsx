// A page's tabs as a line under their names (a dossier's parts, a tariff's): on a narrow screen they slide sideways
// instead of pushing the page wider. The underline sits two pixels under the list, inside the strip's padding.
import type { ReactNode } from 'react';
import { TabsList } from '@/components/ui/tabs';
import { cn } from '@/lib/utils';

export function LineTabsList({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <div className="overflow-x-auto overflow-y-hidden pb-0.5 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden">
      <TabsList variant="line" className={cn('w-max min-w-full justify-start border-b', className)}>
        {children}
      </TabsList>
    </div>
  );
}
