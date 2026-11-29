// The windows a fee tariff is written in (docs/adr/9003): an input, an item, a rate table; a new tariff from the law's
// structure, and next year's copied and revalued.
import { useStore } from '@tanstack/react-form';
import { useNavigate } from '@tanstack/react-router';
import { Check, ChevronRight, Copy, Info, Plus } from 'lucide-react';
import { type ReactNode, useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { fees as api } from '@/api/portal';
import type { FeeDefinition, FeeItem, FeeParameter, FeeParameterKind, FeeRule, FeeSchedule, FeeTable } from '@/api/types';
import { FormFailure, useAppForm } from '@/components/form';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { useCatalog } from '@/hooks/use-session';
import { kindsOf } from '@/lib/catalog';
import { messageOf } from '@/lib/errors';
import { decimal, parseDecimal } from '@/lib/format';
import { KIND_LABEL } from './schedule';

const KEY = /^[a-z][a-z0-9_]*$/;
const keyText = z.string().trim().regex(KEY, 'Küçük harfle başlayın; küçük harf, rakam ve _ kullanın.');
/** A Turkish decimal typed into a box, or nothing. */
const decimalText = z.string().refine((t) => !t.trim() || parseDecimal(t) != null, 'Bir sayı yazın (örnek: 1.250,50).');
const num = (t: string) => (t.trim() ? parseDecimal(t) : null);

function Shell({
  title,
  description,
  wide,
  onClose,
  onSubmit,
  submit,
  failure,
  children,
}: {
  title: string;
  description?: string;
  wide?: boolean;
  onClose: () => void;
  onSubmit: () => void;
  submit: ReactNode;
  failure?: string | null;
  children: ReactNode;
}) {
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className={wide ? 'max-h-[90vh] overflow-y-auto sm:max-w-3xl' : 'sm:max-w-xl'}>
        <form
          noValidate
          className="flex flex-col gap-5"
          onSubmit={(e) => {
            e.preventDefault();
            e.stopPropagation();
            onSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>{title}</DialogTitle>
            {description && <DialogDescription>{description}</DialogDescription>}
          </DialogHeader>
          {children}
          <FormFailure message={failure ?? null} />
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Vazgeç
              </Button>
            </DialogClose>
            {submit}
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

/** A choice list as written in its box: one `value = Label` a line. */
function choicesText(p: FeeParameter | null): string {
  return p ? p.choices.map((c) => `${c.value} = ${c.label}`).join('\n') : '';
}

function parseChoices(text: string) {
  return text
    .split('\n')
    .map((l) => l.trim())
    .filter(Boolean)
    .map((l) => {
      const [value, ...rest] = l.split('=');
      const label = rest.join('=').trim();
      return { value: value.trim(), label: label || value.trim() };
    });
}

export function ParameterDialog({
  def,
  at,
  onSave,
  onClose,
}: {
  def: FeeDefinition;
  at: number | null;
  onSave: (p: FeeParameter) => void;
  onClose: () => void;
}) {
  const p = at == null ? null : def.parameters[at];
  const form = useAppForm({
    defaultValues: {
      label: p?.label ?? '',
      key: p?.key ?? '',
      kind: (p?.kind ?? 'number') as string,
      unit: p?.unit ?? '',
      choices: choicesText(p),
      help: p?.help ?? '',
      required: p?.required ?? true,
    },
    validators: {
      onSubmit: z
        .object({
          label: z.string().trim().min(1, 'Girdiye bir ad verin.'),
          key: keyText.refine((k) => !def.parameters.some((x, i) => x.key === k && i !== at), 'Bu anahtar başka bir girdide var.'),
          kind: z.string(),
          unit: z.string(),
          choices: z.string(),
          help: z.string(),
          required: z.boolean(),
        })
        .refine((v) => v.kind !== 'choice' || parseChoices(v.choices).length > 0, { message: 'En az bir seçenek yazın.', path: ['choices'] }),
    },
    onSubmit: ({ value: v }) => {
      onSave({
        key: v.key.trim(),
        label: v.label.trim(),
        kind: v.kind as FeeParameterKind,
        unit: v.unit.trim() || null,
        choices: v.kind === 'choice' ? parseChoices(v.choices) : [],
        required: v.required,
        help: v.help.trim() || null,
      });
      onClose();
    },
  });
  const kind = useStore(form.store, (s) => s.values.kind);
  return (
    <Shell
      title={p ? `“${p.label}” girdisi` : 'Yeni girdi'}
      description="Tahakkukta sorulan bir bilgi: inşaat alanı, yapının kullanımı, bölge…"
      onClose={onClose}
      onSubmit={() => void form.handleSubmit()}
      submit={
        <form.AppForm>
          <form.SubmitButton>
            <Check /> Tamam
          </form.SubmitButton>
        </form.AppForm>
      }
    >
      <FieldGroup className="grid gap-4 sm:grid-cols-2">
        <form.AppField name="label">{(f) => <f.TextField label="Adı" required />}</form.AppField>
        <form.AppField name="key">
          {(f) => <f.TextField label="Anahtar" required inputClassName="font-mono" description="Formülde @anahtar olarak geçer." autoComplete="off" />}
        </form.AppField>
        <form.AppField name="kind">
          {(f) => <f.SelectField label="Türü" options={Object.entries(KIND_LABEL).map(([value, label]) => ({ value, label }))} />}
        </form.AppField>
        {kind === 'number' && <form.AppField name="unit">{(f) => <f.TextField label="Birimi" placeholder="m², adet, m…" />}</form.AppField>}
        {kind === 'choice' && (
          <form.AppField name="choices">
            {(f) => (
              <f.TextareaField
                label="Seçenekler"
                rows={4}
                className="sm:col-span-2" inputClassName="font-mono"
                description="Her satıra bir seçenek: değer = Etiket (konut = Konut)."
              />
            )}
          </form.AppField>
        )}
        <form.AppField name="help">{(f) => <f.TextField label="Açıklama" className="sm:col-span-2" />}</form.AppField>
        <form.AppField name="required">
          {(f) => <f.CheckboxField label="Zorunlu" description="Girilmezse tahakkuk yapılmaz." className="sm:col-span-2" />}
        </form.AppField>
      </FieldGroup>
    </Shell>
  );
}

export function TableDialog({ def, onSave, onClose }: { def: FeeDefinition; onSave: (t: FeeTable) => void; onClose: () => void }) {
  const choices = def.parameters.filter((p) => p.kind === 'choice');
  const numbers = def.parameters.filter((p) => p.kind === 'number');
  const form = useAppForm({
    defaultValues: { label: '', key: '', by: ' ', quantity: ' ' },
    validators: {
      onSubmit: z.object({
        label: z.string().trim().min(1, 'Tabloya bir ad verin.'),
        key: keyText.refine((k) => !def.tables.some((t) => t.key === k), 'Bu anahtar başka bir tabloda var.'),
        by: z.string(),
        quantity: z.string(),
      }),
    },
    onSubmit: ({ value: v }) => {
      const by = v.by.trim() || null;
      const first = by ? (def.parameters.find((p) => p.key === by)?.choices ?? []) : [];
      onSave({
        key: v.key.trim(),
        label: v.label.trim(),
        by,
        quantity: v.quantity.trim() || null,
        rows: (first.length ? first.map((c) => c.value) : [null]).map((when) => ({ when, from: null, to: null, rate: 0, minRate: null, maxRate: null })),
      });
      onClose();
    },
  });
  return (
    <Shell
      title="Yeni birim tutar tablosu"
      description="Seçeneğe göre ya da miktar dilimine göre değişen birim tutarlar. Seçeneğe göre olan tablo her seçenek için bir satırla açılır."
      onClose={onClose}
      onSubmit={() => void form.handleSubmit()}
      submit={
        <form.AppForm>
          <form.SubmitButton>
            <Check /> Tamam
          </form.SubmitButton>
        </form.AppForm>
      }
    >
      <FieldGroup className="grid gap-4 sm:grid-cols-2">
        <form.AppField name="label">{(f) => <f.TextField label="Adı" required />}</form.AppField>
        <form.AppField name="key">{(f) => <f.TextField label="Anahtar" required inputClassName="font-mono" description="Formülde @anahtar." autoComplete="off" />}</form.AppField>
        <form.AppField name="by">
          {(f) => <f.SelectField label="Seçeneğe göre" options={[{ value: ' ', label: 'Yok' }, ...choices.map((p) => ({ value: p.key, label: p.label }))]} />}
        </form.AppField>
        <form.AppField name="quantity">
          {(f) => <f.SelectField label="Miktar dilimine göre" options={[{ value: ' ', label: 'Yok' }, ...numbers.map((p) => ({ value: p.key, label: p.label }))]} />}
        </form.AppField>
      </FieldGroup>
    </Shell>
  );
}

const GROUPS = ['Harç', 'Ücret', 'Vergi'];

export function ItemDialog({ def, at, onSave, onClose }: { def: FeeDefinition; at: number | null; onSave: (i: FeeItem) => void; onClose: () => void }) {
  const catalog = useCatalog();
  const it = at == null ? null : def.items[at];
  const numbers = def.parameters.filter((p) => p.kind === 'number');
  const rule: FeeRule = it?.rule ?? { kind: 'per_unit', quantity: numbers[0]?.key ?? '', table: def.tables[0]?.key ?? null, rate: null };
  const kinds = kindsOf(catalog, 'application');
  const form = useAppForm({
    defaultValues: {
      label: it?.label ?? '',
      code: it?.code ?? '',
      legalBasis: it?.legalBasis ?? '',
      group: it?.group ?? 'Harç',
      ruleKind: rule.kind as string,
      quantity: rule.kind === 'per_unit' ? rule.quantity : (numbers[0]?.key ?? ''),
      table: rule.kind === 'per_unit' ? (rule.table ?? ' ') : (def.tables[0]?.key ?? ' '),
      rate: rule.kind === 'per_unit' && rule.rate != null ? decimal(rule.rate) : '',
      amount: rule.kind === 'fixed' ? decimal(rule.amount) : '',
      expression: rule.kind === 'formula' ? rule.expression : '',
      condition: it?.condition ?? '',
      minimum: it?.minimum != null ? decimal(it.minimum) : '',
      maximum: it?.maximum != null ? decimal(it.maximum) : '',
      vatPercent: decimal(it?.vatPercent ?? 0),
      appliesTo: it?.appliesTo ?? ([] as string[]),
      beforeDecision: it?.beforeDecision ?? false,
    },
    validators: {
      onSubmit: z
        .object({
          label: z.string().trim().min(1, 'Kaleme bir ad verin.'),
          code: keyText.refine((c) => !def.items.some((x, i) => x.code === c && i !== at), 'Bu kod başka bir kalemde var.'),
          legalBasis: z.string(),
          group: z.string(),
          ruleKind: z.string(),
          quantity: z.string(),
          table: z.string(),
          rate: decimalText,
          amount: decimalText,
          expression: z.string(),
          condition: z.string(),
          minimum: decimalText,
          maximum: decimalText,
          vatPercent: decimalText,
          appliesTo: z.array(z.string()),
          beforeDecision: z.boolean(),
        })
        .refine((v) => v.ruleKind !== 'per_unit' || v.quantity.trim().length > 0, { message: 'Miktarı veren girdiyi seçin.', path: ['quantity'] })
        .refine((v) => v.ruleKind !== 'fixed' || v.amount.trim().length > 0, { message: 'Tutarı yazın.', path: ['amount'] })
        .refine((v) => v.ruleKind !== 'formula' || v.expression.trim().length > 0, { message: 'Formülü yazın.', path: ['expression'] }),
    },
    onSubmit: ({ value: v }) => {
      const table = v.table.trim() || null;
      const next: FeeRule =
        v.ruleKind === 'fixed'
          ? { kind: 'fixed', amount: num(v.amount) ?? 0 }
          : v.ruleKind === 'formula'
            ? { kind: 'formula', expression: v.expression.trim() }
            : { kind: 'per_unit', quantity: v.quantity, table, rate: table ? null : num(v.rate) };
      onSave({
        code: v.code.trim(),
        label: v.label.trim(),
        legalBasis: v.legalBasis.trim(),
        group: v.group,
        rule: next,
        appliesTo: v.appliesTo,
        condition: v.condition.trim() || null,
        minimum: num(v.minimum),
        maximum: num(v.maximum),
        vatPercent: num(v.vatPercent) ?? 0,
        beforeDecision: v.beforeDecision,
      });
      onClose();
    },
  });
  const ruleKind = useStore(form.store, (s) => s.values.ruleKind);
  const table = useStore(form.store, (s) => s.values.table);
  return (
    <Shell
      wide
      title={it ? `“${it.label}”` : 'Yeni kalem'}
      description="Bir harç ya da ücret: neye dayandığı, nasıl hesaplandığı, hangi başvurulara ve hangi koşulda uygulandığı."
      onClose={onClose}
      onSubmit={() => void form.handleSubmit()}
      submit={
        <form.AppForm>
          <form.SubmitButton>
            <Check /> Tamam
          </form.SubmitButton>
        </form.AppForm>
      }
    >
      <FieldGroup className="grid gap-4 sm:grid-cols-2">
        <form.AppField name="label">{(f) => <f.TextField label="Adı" required />}</form.AppField>
        <form.AppField name="code">
          {(f) => <f.TextField label="Kodu" required inputClassName="font-mono" description="Tahakkukta satırın kimliği." autoComplete="off" />}
        </form.AppField>
        <form.AppField name="legalBasis">
          {(f) => <f.TextField label="Yasal dayanak" description="“2464 sayılı Kanun Ek Madde 1” ya da ücret tarifesinin meclis kararı." />}
        </form.AppField>
        <form.AppField name="group">{(f) => <f.SelectField label="Grubu" options={GROUPS.map((g) => ({ value: g, label: g }))} />}</form.AppField>
      </FieldGroup>
      <FieldSet className="bg-muted/30 rounded-lg border p-4">
        <FieldLegend variant="label">Hesap</FieldLegend>
        <FieldGroup className="grid gap-4 sm:grid-cols-2">
          <form.AppField name="ruleKind">
            {(f) => (
              <f.SelectField
                label="Hesap türü"
                className="sm:col-span-2"
                options={[
                  { value: 'per_unit', label: 'Birim başına (miktar × birim tutar)' },
                  { value: 'fixed', label: 'Maktu (sabit tutar)' },
                  { value: 'formula', label: 'Formül' },
                ]}
              />
            )}
          </form.AppField>
          {ruleKind === 'per_unit' && (
            <>
              <form.AppField name="quantity">{(f) => <f.SelectField label="Miktar" options={numbers.map((p) => ({ value: p.key, label: p.label }))} />}</form.AppField>
              <form.AppField name="table">
                {(f) => (
                  <f.SelectField
                    label="Birim tutar"
                    options={[...def.tables.map((t) => ({ value: t.key, label: t.label })), { value: ' ', label: 'Sabit birim tutar' }]}
                  />
                )}
              </form.AppField>
              {!table.trim() && (
                <form.AppField name="rate">{(f) => <f.TextField label="Sabit birim tutar (TL)" inputMode="decimal" inputClassName="tabular" />}</form.AppField>
              )}
            </>
          )}
          {ruleKind === 'fixed' && <form.AppField name="amount">{(f) => <f.TextField label="Tutar (TL)" inputMode="decimal" inputClassName="tabular" />}</form.AppField>}
          {ruleKind === 'formula' && (
            <form.AppField name="expression">
              {(f) => (
                <f.TextareaField
                  label="Formül"
                  rows={3}
                  className="sm:col-span-2" inputClassName="font-mono"
                  description="KentOS ifade dili: @insaat_alani * @bina_insaat_birim, durum eğer @bolge = 'ticaret' ise 2 yoksa 1 son …"
                />
              )}
            </form.AppField>
          )}
        </FieldGroup>
      </FieldSet>
      <Collapsible defaultOpen={Boolean(it && (it.condition || it.minimum != null || it.maximum != null || it.vatPercent || it.appliesTo.length || it.beforeDecision))}>
        <CollapsibleTrigger asChild>
          <Button type="button" variant="ghost" className="group/more -mx-2 w-fit gap-1.5 px-2">
            <ChevronRight className="transition-transform group-data-[state=open]/more:rotate-90" />
            Koşul, sınırlar ve dosya türleri
          </Button>
        </CollapsibleTrigger>
        <CollapsibleContent className="flex flex-col gap-5 pt-3">
          <FieldGroup className="grid gap-4 sm:grid-cols-3">
            <form.AppField name="condition">
              {(f) => <f.TextField label="Koşul" className="sm:col-span-3" inputClassName="font-mono" description="Boşsa her zaman uygulanır; örnek: değil @kamu_istisnasi" />}
            </form.AppField>
            <form.AppField name="minimum">{(f) => <f.TextField label="En az (TL)" inputMode="decimal" inputClassName="tabular" />}</form.AppField>
            <form.AppField name="maximum">{(f) => <f.TextField label="En çok (TL)" inputMode="decimal" inputClassName="tabular" />}</form.AppField>
            <form.AppField name="vatPercent">{(f) => <f.TextField label="KDV (%)" inputMode="decimal" inputClassName="tabular" />}</form.AppField>
          </FieldGroup>
          <form.Field name="appliesTo">
            {(f) => (
              <FieldSet>
                <FieldLegend variant="label">Dosya türleri</FieldLegend>
                <FieldDescription>Hiçbiri seçilmezse her başvuruya uygulanır.</FieldDescription>
                <div className="grid gap-2.5 sm:grid-cols-2">
                  {kinds.map((k) => (
                    <Field key={k.code} orientation="horizontal">
                      <Checkbox
                        id={`applies-${k.code}`}
                        checked={f.state.value.includes(k.code)}
                        onCheckedChange={(on) => f.handleChange(on === true ? [...f.state.value, k.code] : f.state.value.filter((c) => c !== k.code))}
                      />
                      <FieldContent>
                        <FieldLabel htmlFor={`applies-${k.code}`} className="font-normal">
                          {k.label}
                        </FieldLabel>
                      </FieldContent>
                    </Field>
                  ))}
                </div>
              </FieldSet>
            )}
          </form.Field>
          <form.AppField name="beforeDecision">
            {(f) => <f.CheckboxField label="Karardan önce ödenir" description="Ödenmeden başvuru onaylanmaz (2464 Ek Madde 5)." />}
          </form.AppField>
        </CollapsibleContent>
      </Collapsible>
    </Shell>
  );
}

export function NewTariffDialog({ tenant, slug, year, onClose }: { tenant: string; slug: string; year: number; onClose: () => void }) {
  const navigate = useNavigate();
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { name: `${year} Ücret Tarifesi`, year: String(year), validFrom: `${year}-01-01`, decision: '' },
    validators: {
      onSubmit: z.object({
        name: z.string().trim().min(3, 'Tarifeye bir ad verin.'),
        year: z.string().regex(/^\d{4}$/, 'Yılı dört haneyle yazın.'),
        validFrom: z.string().min(1, 'Yürürlüğe giriş gününü seçin.'),
        decision: z.string(),
      }),
    },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        const definition = await api.template(tenant);
        const made = await api.create(tenant, {
          name: v.name.trim(),
          year: Number(v.year),
          validFrom: v.validFrom,
          validTo: null,
          decision: v.decision.trim() || null,
          definition,
        });
        toast.success('Taslak tarife açıldı; birim tutarları yazın.');
        onClose();
        await navigate({ to: '/kurum/$slug/harclar/$id', params: { slug, id: made.id } });
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <Shell
      title="Yeni ücret tarifesi"
      onClose={onClose}
      onSubmit={() => void form.handleSubmit()}
      failure={failure}
      submit={
        <form.AppForm>
          <form.SubmitButton>
            <Plus /> Taslağı aç
          </form.SubmitButton>
        </form.AppForm>
      }
    >
      <FieldGroup className="grid gap-4 sm:grid-cols-2">
        <form.AppField name="name">{(f) => <f.TextField label="Adı" required className="sm:col-span-2" />}</form.AppField>
        <form.AppField name="year">{(f) => <f.TextField label="Yılı" required inputMode="numeric" />}</form.AppField>
        <form.AppField name="validFrom">{(f) => <f.DateField label="Yürürlüğe giriş" required />}</form.AppField>
        <form.AppField name="decision">{(f) => <f.TextField label="Dayanak karar" description="Meclis kararı ya da grup kararı: tarih ve sayı." className="sm:col-span-2" />}</form.AppField>
      </FieldGroup>
      <Alert>
        <Info />
        <AlertTitle>2464 sayılı Kanun’un yapısıyla başlar.</AlertTitle>
        <AlertDescription>
          Bina inşaat harcı (Ek Madde 1, 5, 6), plan ve proje tasdik harcı, yapı kullanma izni harcı (m.80, m.84) ve istisna girdisi hazır gelir. Birim tutarlar 0’dır:
          harçlarda belediyenizin grubu için belirlenmiş yılın tutarlarını, ücretlerde meclis tarifesini yazın.
        </AlertDescription>
      </Alert>
    </Shell>
  );
}

export function CopyDialog({ tenant, slug, s, onClose }: { tenant: string; slug: string; s: FeeSchedule; onClose: () => void }) {
  const navigate = useNavigate();
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { year: String(s.year + 1), validFrom: `${s.year + 1}-01-01`, factor: '1,0' },
    validators: {
      onSubmit: z.object({
        year: z.string().regex(/^\d{4}$/, 'Yılı dört haneyle yazın.'),
        validFrom: z.string().min(1, 'Yürürlüğe giriş gününü seçin.'),
        factor: z.string().refine((t) => (parseDecimal(t) ?? 0) > 0, 'Katsayıyı sıfırdan büyük bir sayı olarak yazın.'),
      }),
    },
    onSubmit: async ({ value: v }) => {
      setFailure(null);
      try {
        const made = await api.copy(tenant, s.id, { year: Number(v.year), validFrom: v.validFrom, factor: parseDecimal(v.factor) ?? 1 });
        toast.success('Yeni yılın taslağı açıldı.');
        onClose();
        await navigate({ to: '/kurum/$slug/harclar/$id', params: { slug, id: made.id } });
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <Shell
      title="Yeni yıla kopyala"
      description="Tarifenin bütün tutarları katsayıyla çarpılıp kuruşa yuvarlanır; yeni tarife taslak olarak açılır."
      onClose={onClose}
      onSubmit={() => void form.handleSubmit()}
      failure={failure}
      submit={
        <form.AppForm>
          <form.SubmitButton>
            <Copy /> Kopyala
          </form.SubmitButton>
        </form.AppForm>
      }
    >
      <FieldGroup className="grid gap-4 sm:grid-cols-2">
        <form.AppField name="year">{(f) => <f.TextField label="Yılı" required inputMode="numeric" />}</form.AppField>
        <form.AppField name="validFrom">{(f) => <f.DateField label="Yürürlüğe giriş" required />}</form.AppField>
        <form.AppField name="factor">
          {(f) => (
            <f.TextField
              label="Yeniden değerleme katsayısı"
              required
              inputMode="decimal"
              className="sm:col-span-2" inputClassName="tabular"
              description="Bütün tutarlar bununla çarpılır; yüzde 25 artış için 1,25. Formüllerin içindeki sayılar çarpılmaz."
            />
          )}
        </form.AppField>
      </FieldGroup>
    </Shell>
  );
}
