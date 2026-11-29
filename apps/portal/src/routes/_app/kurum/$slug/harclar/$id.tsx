// One fee tariff (docs/adr/9003): its particulars, the inputs an assessment asks, the year's rate tables, its items,
// a trial of what it makes of a kind's inputs, and its whole text. A draft is what changes; a tariff in force or past
// does not (its admins copy it to a new year). Changes stay on the page until saved.
import { useQueryClient, useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute, useNavigate } from '@tanstack/react-router';
import { Copy, Info, ListPlus, Pencil, Plus, Save, Stamp, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { feeScheduleQuery } from '@/api/queries';
import { fees as api } from '@/api/portal';
import type { FeeDefinition, FeeRounding, FeeSchedule, FeeScheduleEdit } from '@/api/types';
import { ListEmpty } from '@/components/list-empty';
import { DatePicker } from '@/components/date-picker';
import { Page, PageHeader, Section } from '@/components/page';
import { Badge } from '@/components/reui/badge';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Field, FieldDescription, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { LineTabsList } from '@/components/line-tabs';
import { Tabs, TabsContent, TabsTrigger } from '@/components/ui/tabs';
import { Textarea } from '@/components/ui/textarea';
import { CopyDialog, ItemDialog, ParameterDialog, TableDialog } from '@/features/fees/dialogs';
import { RateTables } from '@/features/fees/rate-tables';
import { KIND_LABEL, RuleText, ScheduleState, period } from '@/features/fees/schedule';
import { TryPanel } from '@/features/fees/try-panel';
import { useCatalog } from '@/hooks/use-session';
import { kindLabel } from '@/lib/catalog';
import { isOrgAdmin } from '@/lib/contexts';
import { messageOf } from '@/lib/errors';
import { decimal, moment } from '@/lib/format';

export const Route = createFileRoute('/_app/kurum/$slug/harclar/$id')({
  loader: async ({ context, params }) => {
    const s = await context.queryClient.ensureQueryData(feeScheduleQuery(context.org.tenantId, params.id));
    return { crumb: s.name };
  },
  component: TariffPage,
});

type Head = { name: string; year: string; validFrom: string; validTo: string; decision: string; rounding: FeeRounding; paymentNote: string };

function headOf(s: FeeSchedule): Head {
  return {
    name: s.name,
    year: String(s.year),
    validFrom: s.validFrom,
    validTo: s.validTo ?? '',
    decision: s.decision ?? '',
    rounding: s.definition.rounding,
    paymentNote: s.definition.paymentNote ?? '',
  };
}

function TariffPage() {
  const { id } = Route.useParams();
  const { org } = Route.useRouteContext();
  const s = useSuspenseQuery(feeScheduleQuery(org.tenantId, id)).data;
  // A fresh editor for each version read: the page's changes start from what was saved.
  return <Editor key={`${s.id}-${s.updatedAt}`} s={s} />;
}

function Editor({ s }: { s: FeeSchedule }) {
  const { org } = Route.useRouteContext();
  const catalog = useCatalog();
  const qc = useQueryClient();
  const navigate = useNavigate();
  const admin = isOrgAdmin(org);
  const editable = admin && s.state === 'draft';
  const [def, setDef] = useState<FeeDefinition>(() => structuredClone(s.definition));
  const [head, setHead] = useState<Head>(() => headOf(s));
  const [dirty, setDirty] = useState(false);
  const [busy, setBusy] = useState<null | 'save' | 'activate' | 'json'>(null);
  const [dialog, setDialog] = useState<
    null | { kind: 'parameter'; at: number | null } | { kind: 'item'; at: number | null } | { kind: 'table' } | { kind: 'copy' } | { kind: 'activate' } | { kind: 'remove' }
  >(null);
  // The text box shows the tariff on the page until it is typed into; a change elsewhere shows the page's again.
  const [jsonEdit, setJsonEdit] = useState<string | null>(null);
  const json = jsonEdit ?? JSON.stringify(def, null, 2);

  const change = (fn: (d: FeeDefinition) => void) => {
    setDef((prev) => {
      const next = structuredClone(prev);
      fn(next);
      return next;
    });
    setJsonEdit(null);
    setDirty(true);
  };
  const edit = (patch: Partial<Head>) => {
    setHead((h) => ({ ...h, ...patch }));
    setDirty(true);
  };
  const collect = (definition: FeeDefinition = def): FeeScheduleEdit => ({
    name: head.name.trim(),
    year: Number(head.year),
    validFrom: head.validFrom,
    validTo: head.validTo || null,
    decision: head.decision.trim() || null,
    definition: { ...definition, rounding: head.rounding, paymentNote: head.paymentNote.trim() || null },
  });
  const reread = () => qc.invalidateQueries({ queryKey: ['org', org.tenantId, 'fees'] });

  const save = async () => {
    setBusy('save');
    try {
      await api.update(org.tenantId, s.id, collect());
      toast.success('Tarife kaydedildi.');
      setDirty(false);
      await reread();
    } catch (e) {
      toast.error(messageOf(e));
    } finally {
      setBusy(null);
    }
  };
  const activate = async () => {
    setBusy('activate');
    try {
      await api.update(org.tenantId, s.id, collect());
      await api.activate(org.tenantId, s.id);
      toast.success('Tarife yürürlükte.');
      setDialog(null);
      await reread();
    } catch (e) {
      toast.error(messageOf(e));
    } finally {
      setBusy(null);
    }
  };
  const remove = async () => {
    try {
      await api.remove(org.tenantId, s.id);
      toast.success('Taslak silindi.');
      await reread();
      await navigate({ to: '/kurum/$slug/harclar', params: { slug: org.tenantSlug } });
    } catch (e) {
      toast.error(messageOf(e));
    }
  };
  const saveJson = async () => {
    setBusy('json');
    try {
      const parsed = JSON.parse(json) as FeeDefinition;
      await api.update(org.tenantId, s.id, collect(parsed));
      toast.success('Tarife JSON metninden kaydedildi.');
      setDirty(false);
      await reread();
    } catch (e) {
      toast.error(e instanceof SyntaxError ? `JSON metni okunamadı: ${e.message}` : messageOf(e));
    } finally {
      setBusy(null);
    }
  };

  const actions = editable ? (
    <>
      {dirty && <span className="text-muted-foreground mr-1 text-sm">Kaydedilmemiş değişiklik var</span>}
      <Button variant="ghost" onClick={() => setDialog({ kind: 'remove' })}>
        <Trash2 /> Sil
      </Button>
      <Button variant="outline" onClick={() => void save()} disabled={busy !== null}>
        {busy === 'save' ? <Spinner /> : <Save />} Kaydet
      </Button>
      <Button onClick={() => setDialog({ kind: 'activate' })} disabled={busy !== null}>
        <Stamp /> Yürürlüğe koy
      </Button>
    </>
  ) : (
    admin && (
      <Button variant="outline" onClick={() => setDialog({ kind: 'copy' })}>
        <Copy /> Yeni yıla kopyala
      </Button>
    )
  );

  return (
    <Page>
      <PageHeader title={s.name} actions={actions}>
        <div className="text-muted-foreground mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
          <ScheduleState s={s} />
          <span className="tabular">{period(s)}</span>
          <span>
            Son değişiklik {moment(s.updatedAt)}, {s.updatedByName}
          </span>
        </div>
      </PageHeader>
      {!editable && (
        <Alert>
          <Info />
          <AlertTitle>{s.state === 'active' ? 'Yürürlükteki tarife değişmez.' : s.state === 'retired' ? 'Geçmiş tarife değişmez.' : 'Tarifeyi kurumun yöneticileri yazar.'}</AlertTitle>
          {admin && <AlertDescription>Değiştirmek için yeni yıla kopyalayın; kopya taslak olarak açılır.</AlertDescription>}
        </Alert>
      )}

      <Section title="Künye" description="Tarifenin adı, yılı, yürürlüğü ve dayanağı." contentClassName="p-5">
        <FieldGroup className="grid gap-5 sm:grid-cols-2 xl:grid-cols-3">
          <Field>
            <FieldLabel htmlFor="t-name">Adı</FieldLabel>
            <Input id="t-name" value={head.name} disabled={!editable} onChange={(e) => edit({ name: e.target.value })} />
          </Field>
          <Field>
            <FieldLabel htmlFor="t-year">Yılı</FieldLabel>
            <Input id="t-year" inputMode="numeric" className="tabular" value={head.year} disabled={!editable} onChange={(e) => edit({ year: e.target.value })} />
          </Field>
          <Field>
            <FieldLabel htmlFor="t-decision">Dayanak karar</FieldLabel>
            <Input id="t-decision" value={head.decision} disabled={!editable} onChange={(e) => edit({ decision: e.target.value })} />
          </Field>
          <Field>
            <FieldLabel htmlFor="t-from">Yürürlüğe giriş</FieldLabel>
            <DatePicker id="t-from" value={head.validFrom} disabled={!editable} onChange={(v) => edit({ validFrom: v })} />
          </Field>
          <Field>
            <FieldLabel htmlFor="t-to">Bitiş</FieldLabel>
            <DatePicker id="t-to" value={head.validTo} disabled={!editable} clearable placeholder="Bitiş günü yok" onChange={(v) => edit({ validTo: v })} />
            <FieldDescription>Boşsa yerini başka tarife alana kadar.</FieldDescription>
          </Field>
          <Field>
            <FieldLabel htmlFor="t-round">Yuvarlama</FieldLabel>
            <Select value={head.rounding} disabled={!editable} onValueChange={(v) => edit({ rounding: v as FeeRounding })}>
              <SelectTrigger id="t-round" className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="kurus">Kuruşa (yarım kuruş yukarı)</SelectItem>
                <SelectItem value="lira">Liraya (yarım lira yukarı)</SelectItem>
                <SelectItem value="lira_down">Liraya, aşağı</SelectItem>
              </SelectContent>
            </Select>
          </Field>
          <Field className="sm:col-span-2 xl:col-span-3">
            <FieldLabel htmlFor="t-note">Ödeme notu</FieldLabel>
            <Textarea id="t-note" rows={2} value={head.paymentNote} disabled={!editable} onChange={(e) => edit({ paymentNote: e.target.value })} />
            <FieldDescription>Tahakkukta meslek mensubuna görünür: nereye, nasıl ödenir.</FieldDescription>
          </Field>
        </FieldGroup>
      </Section>

      <Tabs defaultValue="items" className="gap-4">
        <LineTabsList>
          <TabsTrigger value="items" className="gap-1.5">
            Kalemler <Count n={def.items.length} />
          </TabsTrigger>
          <TabsTrigger value="tables" className="gap-1.5">
            Birim tutar tabloları <Count n={def.tables.length} />
          </TabsTrigger>
          <TabsTrigger value="params" className="gap-1.5">
            Girdiler <Count n={def.parameters.length} />
          </TabsTrigger>
          <TabsTrigger value="try">Dene</TabsTrigger>
          <TabsTrigger value="json">JSON metni</TabsTrigger>
        </LineTabsList>

        <TabsContent value="items">
          <Section
            title="Kalemler"
            description="Harç ve ücret kalemleri: dayanağı, hesabı, uygulandığı dosya türleri ve koşulu."
            action={
              editable && (
                <Button variant="outline" size="sm" onClick={() => setDialog({ kind: 'item', at: null })}>
                  <Plus /> Kalem ekle
                </Button>
              )
            }
          >
            {def.items.length === 0 ? (
              <ListEmpty icon={ListPlus} title="Kalem yok" description="Harç ve ücret kalemlerini ekleyin." />
            ) : (
              <Table>
                <TableHeader className="bg-muted/40">
                  <TableRow>
                    <TableHead>Kalem</TableHead>
                    <TableHead>Hesap</TableHead>
                    <TableHead>Dosya türleri</TableHead>
                    <TableHead>Koşul</TableHead>
                    <TableHead>Sınır / KDV</TableHead>
                    {editable && <TableHead className="w-24" />}
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {def.items.map((it, i) => (
                    <TableRow key={`${it.code}-${i}`}>
                      <TableCell className="whitespace-normal">
                        <div className="flex flex-wrap items-center gap-1.5 font-medium">
                          {it.label}
                          {it.beforeDecision && (
                            <Badge variant="warning-light" size="sm" radius="full">
                              Karardan önce
                            </Badge>
                          )}
                        </div>
                        <div className="text-muted-foreground text-xs">{it.legalBasis || it.group}</div>
                      </TableCell>
                      <TableCell className="text-sm whitespace-normal">
                        <RuleText def={def} rule={it.rule} />
                      </TableCell>
                      <TableCell className="text-muted-foreground max-w-56 text-sm whitespace-normal">
                        {it.appliesTo.length ? it.appliesTo.map((c) => kindLabel(catalog, 'application', c)).join(', ') : 'Her başvuru'}
                      </TableCell>
                      <TableCell className="text-sm whitespace-normal">
                        {it.condition ? <code className="bg-muted rounded px-1.5 py-0.5 font-mono text-xs">{it.condition}</code> : <span className="text-muted-foreground">—</span>}
                      </TableCell>
                      <TableCell className="text-muted-foreground tabular text-sm">
                        {[it.minimum != null ? `en az ${decimal(it.minimum)}` : null, it.maximum != null ? `en çok ${decimal(it.maximum)}` : null, it.vatPercent ? `KDV %${decimal(it.vatPercent)}` : null]
                          .filter(Boolean)
                          .join(' · ') || '—'}
                      </TableCell>
                      {editable && (
                        <TableCell>
                          <div className="flex justify-end gap-0.5">
                            <Button variant="ghost" size="icon-sm" aria-label={`${it.label} kalemini düzenle`} onClick={() => setDialog({ kind: 'item', at: i })}>
                              <Pencil />
                            </Button>
                            <Button variant="ghost" size="icon-sm" aria-label={`${it.label} kalemini kaldır`} onClick={() => change((d) => d.items.splice(i, 1))}>
                              <Trash2 />
                            </Button>
                          </div>
                        </TableCell>
                      )}
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            )}
          </Section>
        </TabsContent>

        <TabsContent value="tables">
          <Section
            title="Birim tutar tabloları"
            description="Yılın tutarları: seçeneğe ya da miktar dilimine göre değişen birim tutarlar."
            action={
              editable && (
                <Button variant="outline" size="sm" onClick={() => setDialog({ kind: 'table' })}>
                  <Plus /> Tablo ekle
                </Button>
              )
            }
          >
            <RateTables def={def} editable={editable} change={change} />
          </Section>
        </TabsContent>

        <TabsContent value="params">
          <Section
            title="Girdiler"
            description="Tahakkukta sorulanlar: inşaat alanı, yapının kullanımı, bölge…"
            action={
              editable && (
                <Button variant="outline" size="sm" onClick={() => setDialog({ kind: 'parameter', at: null })}>
                  <Plus /> Girdi ekle
                </Button>
              )
            }
          >
            {def.parameters.length === 0 ? (
              <ListEmpty icon={ListPlus} title="Girdi yok" description="Tahakkukta sorulacak bilgiler: inşaat alanı, yapının kullanımı, bölge…" />
            ) : (
              <Table>
                <TableHeader className="bg-muted/40">
                  <TableRow>
                    <TableHead>Girdi</TableHead>
                    <TableHead>Türü</TableHead>
                    <TableHead>Seçenekler</TableHead>
                    <TableHead>Zorunlu</TableHead>
                    {editable && <TableHead className="w-24" />}
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {def.parameters.map((p, i) => (
                    <TableRow key={`${p.key}-${i}`}>
                      <TableCell>
                        <div className="font-medium">{p.label}</div>
                        <code className="text-muted-foreground font-mono text-xs">@{p.key}</code>
                      </TableCell>
                      <TableCell className="text-sm">
                        {KIND_LABEL[p.kind]}
                        {p.unit ? `, ${p.unit}` : ''}
                      </TableCell>
                      <TableCell className="text-muted-foreground max-w-80 text-sm whitespace-normal">{p.choices.length ? p.choices.map((c) => c.label).join(', ') : '—'}</TableCell>
                      <TableCell className="text-sm">{p.required ? 'Evet' : 'Hayır'}</TableCell>
                      {editable && (
                        <TableCell>
                          <div className="flex justify-end gap-0.5">
                            <Button variant="ghost" size="icon-sm" aria-label={`${p.label} girdisini düzenle`} onClick={() => setDialog({ kind: 'parameter', at: i })}>
                              <Pencil />
                            </Button>
                            <Button variant="ghost" size="icon-sm" aria-label={`${p.label} girdisini kaldır`} onClick={() => change((d) => d.parameters.splice(i, 1))}>
                              <Trash2 />
                            </Button>
                          </div>
                        </TableCell>
                      )}
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            )}
          </Section>
        </TabsContent>

        <TabsContent value="try">
          <Section title="Dene" description="Bir dosya türünün girdileriyle tarifenin sayfadaki hâli ne tahakkuk eder.">
            <TryPanel tenant={org.tenantId} def={def} />
          </Section>
        </TabsContent>

        <TabsContent value="json">
          <Section
            title="Tarifenin JSON metni"
            description="Tarifenin tamamı tek bir belge; API ile de yazılır. Kaydederken sunucu doğrular ve yanlışın yerini söyler."
            contentClassName="flex flex-col gap-3 p-5"
          >
            <Textarea
              value={json}
              onChange={(e) => setJsonEdit(e.target.value)}
              readOnly={!editable}
              rows={20}
              spellCheck={false}
              aria-label="Tarifenin JSON metni"
              className="font-mono text-xs"
            />
            {editable && (
              <div>
                <Button variant="outline" onClick={() => void saveJson()} disabled={busy !== null}>
                  {busy === 'json' ? <Spinner /> : <Save />} JSON metnini kaydet
                </Button>
              </div>
            )}
          </Section>
        </TabsContent>
      </Tabs>

      {dialog?.kind === 'parameter' && (
        <ParameterDialog
          def={def}
          at={dialog.at}
          onClose={() => setDialog(null)}
          onSave={(p) =>
            change((d) => {
              if (dialog.at == null) d.parameters.push(p);
              else d.parameters[dialog.at] = p;
            })
          }
        />
      )}
      {dialog?.kind === 'item' && (
        <ItemDialog
          def={def}
          at={dialog.at}
          onClose={() => setDialog(null)}
          onSave={(it) =>
            change((d) => {
              if (dialog.at == null) d.items.push(it);
              else d.items[dialog.at] = it;
            })
          }
        />
      )}
      {dialog?.kind === 'table' && <TableDialog def={def} onClose={() => setDialog(null)} onSave={(t) => change((d) => d.tables.push(t))} />}
      {dialog?.kind === 'copy' && <CopyDialog tenant={org.tenantId} slug={org.tenantSlug} s={s} onClose={() => setDialog(null)} />}
      {dialog?.kind === 'activate' && (
        <AlertDialog open onOpenChange={(o) => !o && setDialog(null)}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Tarife yürürlüğe girsin mi?</AlertDialogTitle>
              <AlertDialogDescription>
                Bundan sonraki tahakkuklar bu tarifeyle yapılır; yürürlükteki tarife geçmişe düşer. Yapılmış tahakkuklar değişmez.
                {dirty ? ' Sayfadaki değişiklikler önce kaydedilir.' : ''}
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Vazgeç</AlertDialogCancel>
              <AlertDialogAction
                disabled={busy !== null}
                onClick={(e) => {
                  e.preventDefault();
                  void activate();
                }}
              >
                {busy === 'activate' && <Spinner />} Yürürlüğe koy
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      )}
      {dialog?.kind === 'remove' && (
        <AlertDialog open onOpenChange={(o) => !o && setDialog(null)}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Taslak silinsin mi?</AlertDialogTitle>
              <AlertDialogDescription>“{s.name}” silinir; geri alınamaz.</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Vazgeç</AlertDialogCancel>
              <AlertDialogAction
                variant="destructive"
                onClick={(e) => {
                  e.preventDefault();
                  void remove();
                }}
              >
                Sil
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      )}
    </Page>
  );
}

function Count({ n }: { n: number }) {
  return <span className="bg-muted text-muted-foreground tabular rounded-full px-1.5 text-[11px] leading-4 font-medium">{n}</span>;
}
