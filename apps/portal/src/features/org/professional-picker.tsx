// Choosing a professional from a municipality's directory (docs/adr/9000 §5): only verified ones take work; a search
// over names, chamber numbers and offices.
import { useQuery } from '@tanstack/react-query';
import { BadgeCheck, Search } from 'lucide-react';
import { useEffect, useState } from 'react';
import { directoryQuery } from '@/api/queries';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { FieldLabel } from '@/components/ui/field';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { Skeleton } from '@/components/ui/skeleton';
import { useCatalog } from '@/hooks/use-session';
import { professionLabel } from '@/lib/catalog';
import { initials } from '@/lib/format';

export function ProfessionalPicker({ tenant, value, onChange, invalid }: { tenant: string; value: string; onChange: (id: string) => void; invalid?: boolean }) {
  const catalog = useCatalog();
  const [text, setText] = useState('');
  const [q, setQ] = useState('');
  useEffect(() => {
    const t = window.setTimeout(() => setQ(text.trim()), 250);
    return () => window.clearTimeout(t);
  }, [text]);
  const people = useQuery(directoryQuery(tenant, q || undefined));
  const usable = (people.data ?? []).filter((p) => p.status === 'verified');
  return (
    <div className="flex flex-col gap-3">
      <InputGroup>
        <InputGroupAddon>
          <Search />
        </InputGroupAddon>
        <InputGroupInput type="search" value={text} onChange={(e) => setText(e.target.value)} placeholder="Ad, sicil no ya da büro adıyla arayın…" aria-label="Meslek mensubu ara" />
      </InputGroup>
      <div className="max-h-80 overflow-y-auto rounded-lg border aria-invalid:border-destructive" aria-invalid={invalid}>
        {people.isPending ? (
          <div className="flex flex-col gap-2 p-3">
            {[0, 1, 2, 3].map((i) => (
              <Skeleton key={i} className="h-14 w-full" />
            ))}
          </div>
        ) : usable.length === 0 ? (
          <div className="text-muted-foreground flex h-40 flex-col items-center justify-center gap-1 p-6 text-center text-sm">
            <BadgeCheck className="mb-1 size-5" />
            {q ? `“${q}” ile eşleşen doğrulanmış meslek mensubu yok.` : 'Dizinde doğrulanmış meslek mensubu yok.'}
          </div>
        ) : (
          <RadioGroup value={value} onValueChange={onChange} name="professionalId" className="gap-0 divide-y">
            {usable.map((p) => (
              <FieldLabel
                key={p.userId}
                htmlFor={`pro-${p.userId}`}
                className="has-data-[state=checked]:bg-primary/5 flex w-full cursor-pointer items-center gap-3 rounded-none border-0 px-3 py-2.5 font-normal"
              >
                <Avatar className="size-9">
                  <AvatarFallback className="text-xs">{initials(p.displayName)}</AvatarFallback>
                </Avatar>
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="truncate text-sm font-medium">{p.displayName}</span>
                  <span className="text-muted-foreground truncate text-xs">
                    {[professionLabel(catalog, p.profession), `Sicil no ${p.chamberNo}`, p.officeName, p.province].filter(Boolean).join(' · ')}
                  </span>
                </span>
                {p.dossiers > 0 && <span className="text-muted-foreground tabular shrink-0 text-xs">{p.dossiers} dosya</span>}
                <RadioGroupItem value={p.userId} id={`pro-${p.userId}`} />
              </FieldLabel>
            ))}
          </RadioGroup>
        )}
      </div>
    </div>
  );
}
