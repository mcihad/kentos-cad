// A tariff's rate tables (docs/adr/9003): the year's unit amounts by a choice (the building's use) and by a quantity's
// bracket (its floor area), each row with its rate and, where the law sets them, a least and a most.
import { Grid3x3, Plus, Trash2 } from 'lucide-react';
import type { FeeDefinition, FeeTable, FeeTableRow } from '@/api/types';
import { ListEmpty } from '@/components/list-empty';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { decimal } from '@/lib/format';
import { DecimalInput, bracket } from './schedule';

type Change = (fn: (d: FeeDefinition) => void) => void;

function RateTable({ def, t, at, editable, change }: { def: FeeDefinition; t: FeeTable; at: number; editable: boolean; change: Change }) {
  const by = def.parameters.find((p) => p.key === t.by);
  const qty = def.parameters.find((p) => p.key === t.quantity);
  const unit = qty?.unit ?? '';
  const choiceLabel = (v: string | null) => (v == null ? 'Hepsi' : (by?.choices.find((c) => c.value === v)?.label ?? v));
  const row = (i: number, fn: (r: FeeTableRow) => void) => change((d) => fn(d.tables[at].rows[i]));
  return (
    <div className="overflow-hidden rounded-lg border">
      <div className="bg-muted/30 flex flex-wrap items-center gap-x-3 gap-y-1 border-b px-4 py-2.5">
        <span className="text-sm font-semibold">{t.label}</span>
        <code className="bg-background rounded border px-1.5 font-mono text-xs">@{t.key}</code>
        <span className="text-muted-foreground text-xs">
          {by || qty ? `Satırlar: ${[by?.label, qty ? `${qty.label} dilimi` : null].filter(Boolean).join(' ve ')}` : 'Tek tutar'}
        </span>
        {editable && (
          <div className="ml-auto flex gap-1">
            <Button
              variant="ghost"
              size="sm"
              onClick={() => change((d) => d.tables[at].rows.push({ when: d.tables[at].rows.at(-1)?.when ?? null, from: null, to: null, rate: 0, minRate: null, maxRate: null }))}
            >
              <Plus /> Satır ekle
            </Button>
            <Button variant="ghost" size="sm" onClick={() => change((d) => d.tables.splice(at, 1))}>
              <Trash2 /> Tabloyu kaldır
            </Button>
          </div>
        )}
      </div>
      <Table>
        <TableHeader>
          <TableRow>
            {by && <TableHead>{by.label}</TableHead>}
            {qty && <TableHead>{qty.label} dilimi</TableHead>}
            <TableHead className="text-right">{unit ? `Birim tutar (TL / ${unit})` : 'Birim tutar (TL)'}</TableHead>
            <TableHead className="text-right">En az – en çok (TL)</TableHead>
            {editable && <TableHead className="w-12" />}
          </TableRow>
        </TableHeader>
        <TableBody>
          {t.rows.map((r, i) => (
            <TableRow key={i}>
              {by && (
                <TableCell>
                  {editable ? (
                    <Select value={r.when ?? undefined} onValueChange={(v) => row(i, (x) => (x.when = v))}>
                      <SelectTrigger className="h-8 w-44" aria-label={by.label}>
                        <SelectValue placeholder="Seçin" />
                      </SelectTrigger>
                      <SelectContent>
                        {by.choices.map((c) => (
                          <SelectItem key={c.value} value={c.value}>
                            {c.label}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  ) : (
                    choiceLabel(r.when)
                  )}
                </TableCell>
              )}
              {qty && (
                <TableCell>
                  {editable ? (
                    <div className="flex items-center gap-1.5">
                      <DecimalInput value={r.from} onChange={(v) => row(i, (x) => (x.from = v))} label="Dilimin başı" className="w-24" />
                      <span className="text-muted-foreground">–</span>
                      <DecimalInput value={r.to} onChange={(v) => row(i, (x) => (x.to = v))} label="Dilimin sonu" className="w-24" />
                      {unit && <span className="text-muted-foreground text-xs">{unit}</span>}
                    </div>
                  ) : (
                    <span className="tabular">{bracket(r, unit)}</span>
                  )}
                </TableCell>
              )}
              <TableCell className="text-right">
                {editable ? (
                  <DecimalInput value={r.rate} onChange={(v) => row(i, (x) => (x.rate = v ?? 0))} label="Birim tutar" className="ml-auto w-32" />
                ) : (
                  <span className="tabular font-medium">{decimal(r.rate)}</span>
                )}
              </TableCell>
              <TableCell className="text-right">
                {editable ? (
                  <div className="flex items-center justify-end gap-1.5">
                    <DecimalInput value={r.minRate} onChange={(v) => row(i, (x) => (x.minRate = v))} label="En az" className="w-24" />
                    <span className="text-muted-foreground">–</span>
                    <DecimalInput value={r.maxRate} onChange={(v) => row(i, (x) => (x.maxRate = v))} label="En çok" className="w-24" />
                  </div>
                ) : r.minRate != null || r.maxRate != null ? (
                  <span className="tabular">
                    {r.minRate != null ? decimal(r.minRate) : '…'} – {r.maxRate != null ? decimal(r.maxRate) : '…'}
                  </span>
                ) : (
                  <span className="text-muted-foreground">—</span>
                )}
              </TableCell>
              {editable && (
                <TableCell>
                  <Button variant="ghost" size="icon-sm" aria-label="Satırı kaldır" onClick={() => change((d) => d.tables[at].rows.splice(i, 1))}>
                    <Trash2 />
                  </Button>
                </TableCell>
              )}
            </TableRow>
          ))}
        </TableBody>
      </Table>
    </div>
  );
}

export function RateTables({ def, editable, change }: { def: FeeDefinition; editable: boolean; change: Change }) {
  if (!def.tables.length) {
    return <ListEmpty icon={Grid3x3} title="Tablo yok" description="Dilimli ya da seçeneğe göre değişen birim tutarlar tablolarda durur." />;
  }
  return (
    <div className="flex flex-col gap-4 p-5">
      {def.tables.map((t, i) => (
        <RateTable key={`${t.key}-${i}`} def={def} t={t} at={i} editable={editable} change={change} />
      ))}
    </div>
  );
}
