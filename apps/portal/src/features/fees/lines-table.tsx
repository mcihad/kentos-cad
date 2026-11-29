// An assessment's lines (docs/adr/9003): each item, its legal basis and how it was counted, its VAT and amount, and
// the total.
import type { FeeLine } from '@/api/types';
import { Badge } from '@/components/reui/badge';
import { Table, TableBody, TableCell, TableFooter, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { money } from '@/lib/format';

type Line = Pick<FeeLine, 'label' | 'legalBasis' | 'basis' | 'amount' | 'vat' | 'beforeDecision'>;

export function LinesTable({ lines, total }: { lines: Line[]; total: number }) {
  const vat = lines.some((l) => l.vat > 0);
  return (
    <div className="overflow-hidden rounded-lg border">
      <Table>
        <TableHeader className="bg-muted/50">
          <TableRow>
            <TableHead>Kalem</TableHead>
            <TableHead>Hesap</TableHead>
            {vat && <TableHead className="text-right">KDV</TableHead>}
            <TableHead className="text-right">Tutar</TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {lines.map((l, i) => (
            <TableRow key={`${l.label}-${i}`}>
              <TableCell className="align-top whitespace-normal">
                <div className="flex flex-wrap items-center gap-1.5 font-medium">
                  {l.label}
                  {l.beforeDecision && (
                    <Badge variant="warning-light" size="sm">
                      karardan önce
                    </Badge>
                  )}
                </div>
                <div className="text-muted-foreground text-xs">{l.legalBasis}</div>
              </TableCell>
              <TableCell className="text-muted-foreground align-top text-sm whitespace-normal">{l.basis}</TableCell>
              {vat && <TableCell className="tabular text-right align-top">{l.vat ? money(l.vat) : '—'}</TableCell>}
              <TableCell className="tabular text-right align-top font-medium">{money(l.amount)}</TableCell>
            </TableRow>
          ))}
          {!lines.length && (
            <TableRow>
              <TableCell colSpan={vat ? 4 : 3} className="text-muted-foreground text-center">
                Bu girdilerle uygulanan kalem yok.
              </TableCell>
            </TableRow>
          )}
        </TableBody>
        <TableFooter>
          <TableRow>
            <TableCell colSpan={vat ? 3 : 2} className="font-semibold">
              Toplam
            </TableCell>
            <TableCell className="tabular text-right text-base font-semibold">{money(total)}</TableCell>
          </TableRow>
        </TableFooter>
      </Table>
    </div>
  );
}
