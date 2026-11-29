// Trying a tariff (docs/adr/9003): what the tariff as it stands on the page makes of a kind's inputs, asked of the
// server as they are typed; nothing is saved.
import { CircleAlert, TriangleAlert } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { fees as api } from '@/api/portal';
import type { FeeDefinition, FeePreview } from '@/api/types';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Field, FieldLabel } from '@/components/ui/field';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Skeleton } from '@/components/ui/skeleton';
import { useCatalog } from '@/hooks/use-session';
import { kindsOf } from '@/lib/catalog';
import { messageOf } from '@/lib/errors';
import { InputControl, type Value } from './input-control';
import { LinesTable } from './lines-table';

/** A building permit's usual inputs, so the first trial shows lines. */
const SAMPLE: Record<string, Value> = { yapi_turu: 'konut', insaat_alani: 152.5, bolge: 'konut' };

export function TryPanel({ tenant, def }: { tenant: string; def: FeeDefinition }) {
  const catalog = useCatalog();
  const kinds = kindsOf(catalog, 'application');
  const [kind, setKind] = useState(kinds.find((k) => k.code === 'building_permit')?.code ?? kinds[0]?.code ?? '');
  const [given, setGiven] = useState<Record<string, Value>>(SAMPLE);
  const [result, setResult] = useState<{ preview?: FeePreview; error?: string } | null>(null);
  const seq = useRef(0);

  useEffect(() => {
    const mine = ++seq.current;
    const t = window.setTimeout(async () => {
      const inputs: Record<string, Value> = {};
      for (const p of def.parameters) {
        const v = given[p.key];
        if (v === undefined || v === '') continue;
        if (p.kind === 'number' && typeof v !== 'number') continue;
        inputs[p.key] = v;
      }
      try {
        const preview = await api.tryOut(tenant, { definition: def, kind, inputs });
        if (mine === seq.current) setResult({ preview });
      } catch (e) {
        if (mine === seq.current) setResult({ error: messageOf(e) });
      }
    }, 300);
    return () => window.clearTimeout(t);
  }, [tenant, def, kind, given]);

  return (
    <div className="grid gap-6 p-5 lg:grid-cols-[minmax(0,340px)_minmax(0,1fr)]">
      <div className="flex flex-col gap-4">
        <Field>
          <FieldLabel htmlFor="try-kind">Dosya türü</FieldLabel>
          <Select value={kind} onValueChange={setKind}>
            <SelectTrigger id="try-kind" className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {kinds.map((k) => (
                <SelectItem key={k.code} value={k.code}>
                  {k.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </Field>
        {def.parameters.map((p) => (
          <InputControl
            key={p.key}
            p={p}
            idPrefix="try"
            initial={given[p.key]}
            onValue={(v) =>
              setGiven((g) => {
                const next = { ...g };
                if (v === null) delete next[p.key];
                else next[p.key] = v;
                return next;
              })
            }
          />
        ))}
        <p className="text-muted-foreground text-xs">Sayfadaki hâliyle hesaplanır; kaydedilmez.</p>
      </div>
      <div className="flex min-w-0 flex-col gap-3">
        {!result ? (
          <Skeleton className="h-40 w-full" />
        ) : result.error ? (
          <Alert className="border-warning/30 bg-warning/5">
            <TriangleAlert className="text-warning-foreground" />
            <AlertTitle>Tarife bu hâliyle uygulanamıyor.</AlertTitle>
            <AlertDescription>{result.error}</AlertDescription>
          </Alert>
        ) : (
          result.preview && (
            <>
              <LinesTable lines={result.preview.lines} total={result.preview.total} />
              {Object.values(result.preview.missing).map((m) => (
                <p key={m} className="text-muted-foreground flex items-center gap-1.5 text-sm">
                  <CircleAlert className="size-4" /> {m}
                </p>
              ))}
            </>
          )
        )}
      </div>
    </div>
  );
}
