// The kinds a dossier may be opened as, as cards to choose from, and what the chosen one asks for (docs/adr/9000 §5):
// the documents it is usually sent with and on what basis, and its legal deadline.
import { Clock3, FileText } from 'lucide-react';
import type { KindOption } from '@/api/types';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldContent, FieldDescription, FieldLabel, FieldTitle } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { cn } from '@/lib/utils';

export function KindChoices({
  kinds,
  value,
  onChange,
  name,
  invalid,
}: {
  kinds: KindOption[];
  value: string;
  onChange: (code: string) => void;
  name: string;
  invalid?: boolean;
}) {
  return (
    <RadioGroup value={value} onValueChange={onChange} name={name} aria-invalid={invalid} className="grid gap-3 sm:grid-cols-2">
      {kinds.map((k) => {
        const meta = [k.documents.length ? `${k.documents.length} belge` : null, k.deadline ? 'Yasal süreli' : null].filter(Boolean).join(' · ');
        return (
          <FieldLabel key={k.code} htmlFor={`${name}-${k.code}`}>
            <Field orientation="horizontal" className="items-start">
              <FieldContent>
                <FieldTitle>{k.label}</FieldTitle>
                <FieldDescription className="line-clamp-2">{k.description}</FieldDescription>
                {meta && <span className="text-muted-foreground mt-1 text-xs font-medium">{meta}</span>}
              </FieldContent>
              <RadioGroupItem value={k.code} id={`${name}-${k.code}`} />
            </Field>
          </FieldLabel>
        );
      })}
    </RadioGroup>
  );
}

/** The chosen kind's documents and deadline, beside the form. */
export function KindGuide({ kind, className }: { kind: KindOption | undefined; className?: string }) {
  if (!kind) return null;
  return (
    <Card className={cn('gap-4', className)}>
      <CardHeader>
        <CardDescription>Seçilen tür</CardDescription>
        <CardTitle className="text-base">{kind.label}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-4 text-sm">
        {kind.deadline && (
          <div className="bg-info/5 border-info/20 flex gap-2.5 rounded-lg border p-3">
            <Clock3 className="text-info-foreground mt-0.5 size-4 shrink-0" />
            <div>
              <div className="font-medium">Yasal süre</div>
              <div className="text-muted-foreground">{kind.deadline}</div>
            </div>
          </div>
        )}
        <div className="flex flex-col gap-2">
          <div className="font-medium">Genellikle istenen belgeler</div>
          {kind.documents.length ? (
            <>
              <ul className="flex flex-col gap-1.5">
                {kind.documents.map((d) => (
                  <li key={d.code} className="flex items-start gap-2">
                    <FileText className="text-muted-foreground mt-0.5 size-4 shrink-0" />
                    <span>{d.label}</span>
                  </li>
                ))}
              </ul>
              {kind.documentsBasis && <p className="text-muted-foreground text-xs">{kind.documentsBasis}</p>}
            </>
          ) : (
            <p className="text-muted-foreground">Bu tür için belge listesi tanımlı değil; belediye gerekeni bildirir.</p>
          )}
        </div>
      </CardContent>
    </Card>
  );
}
