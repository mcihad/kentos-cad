// A dossier's fees and charges (docs/adr/9003), the same tab on both sides: what was assessed, on what basis, whether
// it is paid. The municipality's editors issue an assessment from the tariff in force (its inputs asked here, the
// lines shown as they are typed) and record the payment's receipt; its project managers cancel one with a reason.
import { useQuery } from '@tanstack/react-query';
import { Link } from '@tanstack/react-router';
import { Ban, CircleAlert, CircleCheck, Info, Plus, Receipt, TriangleAlert } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { toast } from 'sonner';
import { z } from 'zod';
import { dossierFeesQuery } from '@/api/queries';
import { fees as api } from '@/api/portal';
import type { DossierDetail, FeeAssessment, FeePreview } from '@/api/types';
import { useAppForm } from '@/components/form';
import { DatePicker } from '@/components/date-picker';
import { ListEmpty } from '@/components/list-empty';
import { Fact } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldDescription, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { InputControl, type Value } from '@/features/fees/input-control';
import { LinesTable } from '@/features/fees/lines-table';
import { messageOf } from '@/lib/errors';
import { day, money, moment } from '@/lib/format';
import { useDossierChanged } from './use-dossier';

const STATE = {
  issued: { label: 'Ödenmedi', tone: 'warning' },
  paid: { label: 'Ödendi', tone: 'success' },
  cancelled: { label: 'İptal edildi', tone: 'neutral' },
} as const;

function PaymentDialog({ dossier, fee, onClose }: { dossier: DossierDetail; fee: FeeAssessment; onClose: () => void }) {
  const changed = useDossierChanged(dossier.summary.id);
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { receiptNo: '', paidOn: new Date().toISOString().slice(0, 10) },
    validators: { onSubmit: z.object({ receiptNo: z.string().trim().min(1, 'Makbuz numarasını yazın.').max(60), paidOn: z.string() }) },
    onSubmit: async ({ value }) => {
      try {
        await api.paid(dossier.summary.id, fee.id, { receiptNo: value.receiptNo.trim(), paidOn: value.paidOn || null });
        toast.success('Ödeme kaydedildi; meslek mensubuna bildirildi.');
        onClose();
        await changed();
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-md">
        <form
          noValidate
          className="flex flex-col gap-5"
          onSubmit={(e) => {
            e.preventDefault();
            void form.handleSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>Ödemeyi kaydet</DialogTitle>
            <DialogDescription>
              {money(fee.total)}, {fee.scheduleName}
            </DialogDescription>
          </DialogHeader>
          <FieldGroup className="grid gap-4 sm:grid-cols-2">
            <form.AppField name="receiptNo">{(f) => <f.TextField label="Makbuz numarası" required maxLength={60} autoFocus />}</form.AppField>
            <form.AppField name="paidOn">{(f) => <f.DateField label="Ödeme günü" />}</form.AppField>
          </FieldGroup>
          {failure && (
            <Alert variant="destructive">
              <CircleAlert />
              <AlertDescription>{failure}</AlertDescription>
            </Alert>
          )}
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Vazgeç
              </Button>
            </DialogClose>
            <form.AppForm>
              <form.SubmitButton>
                <CircleCheck /> Kaydet
              </form.SubmitButton>
            </form.AppForm>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function CancelDialog({ dossier, fee, onClose }: { dossier: DossierDetail; fee: FeeAssessment; onClose: () => void }) {
  const changed = useDossierChanged(dossier.summary.id);
  const [failure, setFailure] = useState<string | null>(null);
  const form = useAppForm({
    defaultValues: { reason: '' },
    validators: { onSubmit: z.object({ reason: z.string().trim().min(1, 'Gerekçe yazın.') }) },
    onSubmit: async ({ value }) => {
      try {
        await api.cancel(dossier.summary.id, fee.id, value.reason.trim());
        toast.success('Tahakkuk iptal edildi.');
        onClose();
        await changed();
      } catch (e) {
        setFailure(messageOf(e));
      }
    },
  });
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-md">
        <form
          noValidate
          className="flex flex-col gap-5"
          onSubmit={(e) => {
            e.preventDefault();
            void form.handleSubmit();
          }}
        >
          <DialogHeader>
            <DialogTitle>Tahakkuku iptal et</DialogTitle>
            <DialogDescription>
              {money(fee.total)}, {fee.scheduleName}
            </DialogDescription>
          </DialogHeader>
          <form.AppField name="reason">
            {(f) => (
              <f.TextareaField
                label="Gerekçe"
                required
                rows={3}
                description={fee.state === 'paid' ? 'Ödenmiş tahakkuk iptal edilir; iadesi veznenin işidir.' : 'Dosyanın geçmişine yazılır.'}
                autoFocus
              />
            )}
          </form.AppField>
          {failure && (
            <Alert variant="destructive">
              <CircleAlert />
              <AlertDescription>{failure}</AlertDescription>
            </Alert>
          )}
          <DialogFooter>
            <DialogClose asChild>
              <Button type="button" variant="outline">
                Vazgeç
              </Button>
            </DialogClose>
            <form.Subscribe selector={(s) => s.isSubmitting}>
              {(busy) => (
                <Button type="submit" variant="destructive" disabled={busy}>
                  {busy && <Spinner />} İptal et
                </Button>
              )}
            </form.Subscribe>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function Assessment({ dossier, fee }: { dossier: DossierDetail; fee: FeeAssessment }) {
  const [open, setOpen] = useState<'paid' | 'cancel' | null>(null);
  const st = STATE[fee.state] ?? STATE.issued;
  const canPay = dossier.side === 'municipality' && fee.state === 'issued' && (dossier.canAssessFees || dossier.canCancelFees);
  const canCancel = dossier.canCancelFees && fee.state !== 'cancelled';
  return (
    <Card className="gap-4">
      <CardHeader>
        <CardTitle className="flex flex-wrap items-center gap-2 text-base">
          {fee.scheduleName}
          <StatusBadge tone={st.tone}>{st.label}</StatusBadge>
        </CardTitle>
        <CardDescription>
          {moment(fee.issuedAt)} · {fee.issuedByName} tahakkuk etti
        </CardDescription>
        {(canPay || canCancel) && (
          <CardAction className="flex gap-2">
            {canPay && (
              <Button variant="outline" size="sm" onClick={() => setOpen('paid')}>
                <CircleCheck /> Ödemeyi kaydet
              </Button>
            )}
            {canCancel && (
              <Button variant="ghost" size="sm" onClick={() => setOpen('cancel')}>
                <Ban /> İptal et
              </Button>
            )}
          </CardAction>
        )}
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        <LinesTable lines={fee.lines} total={fee.total} />
        <dl className="divide-y">
          {fee.dueOn && <Fact label="Son ödeme">{day(fee.dueOn)}</Fact>}
          {fee.state === 'paid' && (
            <Fact label="Ödeme">
              {day(fee.paidAt)}, makbuz {fee.receiptNo ?? '—'}
              {fee.paidRecordedByName ? ` (${fee.paidRecordedByName} kaydetti)` : ''}
            </Fact>
          )}
          {fee.state === 'cancelled' && <Fact label="İptal gerekçesi">{fee.cancelReason}</Fact>}
        </dl>
        {fee.state === 'issued' && fee.paymentNote && (
          <Alert>
            <Info />
            <AlertTitle>{dossier.side === 'professional' ? 'Nasıl ödenir' : 'Ödeme notu'}</AlertTitle>
            <AlertDescription className="whitespace-pre-wrap">{fee.paymentNote}</AlertDescription>
          </Alert>
        )}
      </CardContent>
      {open === 'paid' && <PaymentDialog dossier={dossier} fee={fee} onClose={() => setOpen(null)} />}
      {open === 'cancel' && <CancelDialog dossier={dossier} fee={fee} onClose={() => setOpen(null)} />}
    </Card>
  );
}

/** The municipality's new assessment: the tariff's inputs for this kind, the lines as they are typed, then issued. */
function IssueCard({ dossier, first, onDone }: { dossier: DossierDetail; first: FeePreview; onDone: () => void }) {
  const changed = useDossierChanged(dossier.summary.id);
  const [inputs, setInputs] = useState<Record<string, Value>>({});
  const [preview, setPreview] = useState<FeePreview>(first);
  const [problem, setProblem] = useState<string | null>(null);
  const [dueOn, setDueOn] = useState('');
  const [busy, setBusy] = useState(false);
  const seq = useRef(0);

  useEffect(() => {
    const mine = ++seq.current;
    const t = window.setTimeout(() => {
      api
        .preview(dossier.summary.id, { inputs, dueOn: null })
        .then((p) => {
          if (mine === seq.current) {
            setPreview(p);
            setProblem(null);
          }
        })
        .catch((e) => mine === seq.current && setProblem(messageOf(e)));
    }, 250);
    return () => window.clearTimeout(t);
  }, [inputs, dossier.summary.id]);

  const typed = Object.keys(inputs).length > 0;
  return (
    <Card className="gap-4">
      <CardHeader>
        <CardTitle className="text-base">Yeni tahakkuk</CardTitle>
        <CardDescription>{first.scheduleName} ile. Satırlar girdileri doldurdukça hesaplanır.</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-5">
        <FieldGroup className="grid gap-4 sm:grid-cols-2">
          {first.parameters.map((p) => (
            <InputControl
              key={p.key}
              p={p}
              onValue={(v) =>
                setInputs((all) => {
                  const next = { ...all };
                  if (v === null) delete next[p.key];
                  else next[p.key] = v;
                  return next;
                })
              }
            />
          ))}
          <Field>
            <FieldLabel htmlFor="fee-due">Son ödeme günü</FieldLabel>
            <DatePicker id="fee-due" value={dueOn} onChange={setDueOn} clearable />
            <FieldDescription>Boş bırakılabilir.</FieldDescription>
          </Field>
        </FieldGroup>
        {problem ? (
          <Alert variant="destructive">
            <TriangleAlert />
            <AlertTitle>Hesaplanamadı.</AlertTitle>
            <AlertDescription>{problem}</AlertDescription>
          </Alert>
        ) : (
          <LinesTable lines={preview.lines} total={preview.total} />
        )}
        {typed && Object.values(preview.missing).length > 0 && (
          <ul className="text-warning-foreground flex flex-col gap-1 text-sm">
            {Object.values(preview.missing).map((m) => (
              <li key={m} className="flex items-center gap-2">
                <TriangleAlert className="size-3.5" /> {m}
              </li>
            ))}
          </ul>
        )}
        <div className="flex justify-end">
          <Button
            disabled={busy}
            onClick={async () => {
              setBusy(true);
              try {
                const made = await api.issue(dossier.summary.id, { inputs, dueOn: dueOn || null });
                toast.success(`${money(made.total)} tahakkuk etti; meslek mensubuna bildirildi.`);
                onDone();
                await changed();
              } catch (e) {
                toast.error(messageOf(e));
              } finally {
                setBusy(false);
              }
            }}
          >
            {busy ? <Spinner /> : <Receipt />} Tahakkuk et
          </Button>
        </div>
      </CardContent>
    </Card>
  );
}

export function Fees({ dossier }: { dossier: DossierDetail }) {
  const list = useQuery(dossierFeesQuery(dossier.summary.id));
  const preview = useQuery({
    queryKey: ['dossier', dossier.summary.id, 'fees', 'preview'],
    queryFn: () => api.preview(dossier.summary.id, { inputs: {}, dueOn: null }),
    enabled: dossier.canAssessFees,
    retry: false,
  });
  const [adding, setAdding] = useState(false);
  if (list.isPending) return <Skeleton className="h-64 rounded-xl" />;
  const fees = list.data ?? [];
  const open = fees.filter((f) => f.state === 'issued');
  const inForce = fees.some((f) => f.state !== 'cancelled');
  const showForm = dossier.canAssessFees && preview.data && (!inForce || adding);
  return (
    <div className="flex flex-col gap-4">
      {dossier.side === 'professional' && open.length > 0 && (
        <Alert className="border-warning/30 bg-warning/5">
          <Receipt className="text-warning-foreground" />
          <AlertTitle>Ödenecek: {money(open.reduce((n, f) => n + f.total, 0))}</AlertTitle>
          <AlertDescription>Ödeme belediyeye kaydedilince bildirim alırsınız.</AlertDescription>
        </Alert>
      )}
      {dossier.canAssessFees && preview.isError && (
        <Alert className="border-warning/30 bg-warning/5">
          <TriangleAlert className="text-warning-foreground" />
          <AlertTitle>Harç tahakkuk edilemiyor.</AlertTitle>
          <AlertDescription>
            {messageOf(preview.error)}{' '}
            <Link to="/kurum/$slug/harclar" params={{ slug: dossier.organization.slug }} className="font-medium underline underline-offset-4">
              Harç ve ücretler
            </Link>
          </AlertDescription>
        </Alert>
      )}
      {showForm && !inForce && <IssueCard dossier={dossier} first={preview.data} onDone={() => setAdding(false)} />}
      {[...fees].reverse().map((f) => (
        <Assessment key={f.id} dossier={dossier} fee={f} />
      ))}
      {dossier.canAssessFees && inForce && preview.data && !adding && (
        <div>
          <Button variant="outline" onClick={() => setAdding(true)}>
            <Plus /> Ek tahakkuk
          </Button>
        </div>
      )}
      {showForm && inForce && <IssueCard dossier={dossier} first={preview.data} onDone={() => setAdding(false)} />}
      {!fees.length && !dossier.canAssessFees && (
        <Card className="py-0">
          <ListEmpty
            icon={Receipt}
            title="Tahakkuk yok"
            description={
              dossier.side === 'professional'
                ? 'Belediye harç ve ücret tahakkuk ettirdiğinde burada ve bildirimlerinizde görünür.'
                : 'Bu dosyaya harç tahakkuk edilmedi.'
            }
          />
        </Card>
      )}
    </div>
  );
}
