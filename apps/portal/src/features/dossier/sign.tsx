// E-signing a dossier's files from the browser (docs/adr/9004): the server signs a request naming the files and the
// digests of the bytes it keeps; KentOS İmza on this computer checks that request, asks for the card and the PIN in its
// own window and signs; the page hands the result back to the server, which checks it against its own record. The
// page never sees the PIN or the private key, and nothing the page says about the files is believed by the server.
import { Link } from '@tanstack/react-router';
import { CircleAlert, CircleCheck, FileSignature, Info, ShieldAlert, ShieldCheck } from 'lucide-react';
import { useRef, useState } from 'react';
import { toast } from 'sonner';
import { signing as api } from '@/api/portal';
import type { DossierDetail, DossierFileView, DossierSignatureView, SigningVerdict } from '@/api/types';
import { Badge } from '@/components/reui/badge';
import { Fact } from '@/components/page';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Label } from '@/components/ui/label';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Spinner } from '@/components/ui/spinner';
import { bytes, moment } from '@/lib/format';
import { ImzaError, imza } from '@/lib/imza';
import { messageOf } from '@/lib/errors';
import { useDossierChanged } from './use-dossier';

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** The certificate holder's name, from its subject (`CN=…`). */
export function holder(subject: string): string {
  return subject.split(',').map((p) => p.trim()).find((p) => p.startsWith('CN='))?.slice(3) ?? subject;
}

/** A file's signatures as a small mark; its details open on a click. */
export function SignatureMark({ file, signatures }: { file: DossierFileView; signatures: DossierSignatureView[] }) {
  const [open, setOpen] = useState(false);
  if (!signatures.length) return null;
  const broken = signatures.some((s) => !s.stillMatches);
  const names = [...new Set(signatures.map((s) => holder(s.subject)))].join(', ');
  return (
    <>
      <button type="button" onClick={() => setOpen(true)} title={`E-imzalı: ${names}`}>
        <Badge variant={broken ? 'destructive-light' : 'success-light'} radius="full" className="cursor-pointer gap-1">
          {broken ? <ShieldAlert /> : <ShieldCheck />}
          {broken ? 'imzadan sonra değişti' : `e-imzalı: ${names}`}
        </Badge>
      </button>
      {open && (
        <Dialog open onOpenChange={setOpen}>
          <DialogContent className="sm:max-w-2xl">
            <DialogHeader>
              <DialogTitle>“{file.name}” e-imzaları</DialogTitle>
              <DialogDescription>Sunucu her imzayı kendi sakladığı baytlara ve sertifikanın kendi anahtarına karşı doğruladı.</DialogDescription>
            </DialogHeader>
            <ScrollArea className="max-h-[60vh]">
              <div className="flex flex-col gap-4 pr-3">
                {signatures.map((s) => (
                  <div key={s.id} className="rounded-lg border p-4">
                    <div className="mb-2 flex items-start justify-between gap-3">
                      <div className="flex items-center gap-3">
                        <span className="bg-primary/10 text-primary flex size-9 items-center justify-center rounded-lg">
                          <FileSignature className="size-4" />
                        </span>
                        <div className="grid leading-tight">
                          <span className="font-medium">{holder(s.subject)}</span>
                          <span className="text-muted-foreground text-xs">
                            {s.side === 'municipality' ? 'Belediye' : 'Meslek mensubu'} tarafı; {s.signerName} hesabıyla
                          </span>
                        </div>
                      </div>
                      <Badge variant={s.stillMatches ? 'success-light' : 'destructive-light'} radius="full">
                        {s.stillMatches ? 'Belge aynı' : 'Belge imzadan sonra değişti'}
                      </Badge>
                    </div>
                    <dl className="divide-y">
                      <Fact label="İmzalandı">{moment(s.signedAt)}</Fact>
                      <Fact label="Doğrulandı">{moment(s.verifiedAt)}</Fact>
                      <Fact label="Sertifika">
                        <span className="font-mono text-xs">{s.subject}</span>
                      </Fact>
                      <Fact label="Yayıncı">
                        <span className="font-mono text-xs">{s.issuer}</span>
                      </Fact>
                      <Fact label="Seri no">
                        <span className="tabular">{s.serialNumber}</span>
                      </Fact>
                      <Fact label="Parmak izi (SHA-256)">
                        <span className="font-mono text-xs break-all">{s.fingerprintSha256}</span>
                      </Fact>
                      <Fact label="Algoritma">
                        {s.signatureAlgorithm}, özet {s.digestAlgorithm}
                      </Fact>
                    </dl>
                  </div>
                ))}
                <Alert>
                  <Info />
                  <AlertTitle>Yasal geçerlilik henüz denetlenmiyor.</AlertTitle>
                  <AlertDescription>
                    Kanıtlanan, bu sertifikanın anahtarının bu baytları imzaladığıdır. Sertifikanın kök sertifikalara zinciri ve iptal durumu (OCSP / SİL) bu
                    sürümde denetlenmez.
                  </AlertDescription>
                </Alert>
              </div>
            </ScrollArea>
          </DialogContent>
        </Dialog>
      )}
    </>
  );
}

type Phase = { kind: 'idle' } | { kind: 'step'; text: string } | { kind: 'pin' } | { kind: 'done'; verdict: SigningVerdict } | { kind: 'failed'; message: string; unreachable: boolean };

/** The signing of `files` (all chosen to begin with), step by step in one window. */
export function SignDialog({ dossier, files, onClose }: { dossier: DossierDetail; files: DossierFileView[]; onClose: () => void }) {
  const changed = useDossierChanged(dossier.summary.id);
  const [chosen, setChosen] = useState<Set<string>>(() => new Set(files.map((f) => f.id)));
  const [phase, setPhase] = useState<Phase>({ kind: 'idle' });
  const run = useRef<{ batch: string | null; transaction: string | null; cancelled: boolean }>({ batch: null, transaction: null, cancelled: false });
  const busy = phase.kind === 'step' || phase.kind === 'pin';
  const names = new Map(files.map((f) => [f.id, f.name]));

  const abandon = async () => {
    const r = run.current;
    if (r.batch) await imza.cancel(r.batch).catch(() => undefined);
    if (r.transaction) await api.cancel(r.transaction).catch(() => undefined);
    r.batch = null;
    r.transaction = null;
  };

  const start = async () => {
    if (!chosen.size) {
      setPhase({ kind: 'failed', message: 'İmzalanacak belge seçin.', unreachable: false });
      return;
    }
    run.current = { batch: null, transaction: null, cancelled: false };
    try {
      setPhase({ kind: 'step', text: 'KentOS İmza aranıyor…' });
      const health = await imza.health();
      if (!health.interactiveAgent) throw new ImzaError('KentOS İmza’nın PIN penceresi çalışmıyor: bilgisayarınızda KentOS İmza uygulamasını başlatın.');
      setPhase({ kind: 'step', text: 'Sunucu imza isteğini hazırlıyor…' });
      const req = await api.request(dossier.summary.id, [...chosen]);
      run.current.transaction = req.transactionId;
      const batch = await imza.create(req.signedRequest);
      run.current.batch = batch.id;
      await imza.open(batch.id);
      await imza.sign(batch.id);
      setPhase({ kind: 'pin' });
      let state = await imza.get(batch.id);
      while (!['DELIVERING', 'FAILED', 'CANCELLED', 'EXPIRED'].includes(state.status) && !run.current.cancelled) {
        await sleep(600);
        state = await imza.get(batch.id);
      }
      if (run.current.cancelled) return;
      if (state.status !== 'DELIVERING') {
        throw new ImzaError(state.lastError?.userMessage ?? (state.status === 'EXPIRED' ? 'PIN zamanında girilmedi; yeniden deneyin.' : 'İmza tamamlanamadı.'));
      }
      setPhase({ kind: 'step', text: 'Sunucu imzaları doğruluyor…' });
      const result = await imza.result(batch.id);
      const verdict = await api.deliver(req.transactionId, result);
      await imza.acknowledge(batch.id, verdict.accepted, verdict.reason).catch(() => undefined);
      setPhase({ kind: 'done', verdict });
      if (verdict.signed) toast.success(`${verdict.signed} belge e-imzalandı.`);
      await changed();
    } catch (e) {
      await abandon();
      setPhase({ kind: 'failed', message: messageOf(e), unreachable: e instanceof ImzaError && e.code === 'unreachable' });
    }
  };

  const close = () => {
    if (busy) {
      run.current.cancelled = true;
      void abandon();
    }
    onClose();
  };

  return (
    <Dialog open onOpenChange={(o) => !o && close()}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>Belgeleri e-imzala</DialogTitle>
          <DialogDescription>Nitelikli elektronik sertifikanızla; imza sunucuda belgenin kendisine karşı doğrulanır.</DialogDescription>
        </DialogHeader>
        <div className="flex flex-col gap-2 rounded-lg border p-3">
          {files.map((f) => (
            <div key={f.id} className="flex items-center gap-3">
              <Checkbox
                id={`sign-${f.id}`}
                checked={chosen.has(f.id)}
                disabled={busy || phase.kind === 'done'}
                onCheckedChange={(v) =>
                  setChosen((s) => {
                    const n = new Set(s);
                    if (v === true) n.add(f.id);
                    else n.delete(f.id);
                    return n;
                  })
                }
              />
              <Label htmlFor={`sign-${f.id}`} className="flex-1 font-normal">
                <span className="truncate">{f.name}</span>
                <span className="text-muted-foreground ml-auto text-xs">{bytes(f.size)}</span>
              </Label>
            </div>
          ))}
        </div>
        {phase.kind === 'step' && (
          <div className="text-muted-foreground flex items-center gap-2 text-sm">
            <Spinner /> {phase.text}
          </div>
        )}
        {phase.kind === 'pin' && (
          <Alert>
            <Spinner />
            <AlertTitle>Kartınızı takın ve PIN’inizi KentOS İmza penceresine girin.</AlertTitle>
            <AlertDescription>PIN bu sayfaya hiç gelmez; pencere 3 dakika bekler.</AlertDescription>
          </Alert>
        )}
        {phase.kind === 'failed' && (
          <Alert variant="destructive">
            <CircleAlert />
            <AlertTitle>{phase.message}</AlertTitle>
            {phase.unreachable && (
              <AlertDescription>
                <Link to="/hesabim" search={{ bolum: 'e-imza' }} className="underline underline-offset-4">
                  E-imza ayarları
                </Link>
              </AlertDescription>
            )}
          </Alert>
        )}
        {phase.kind === 'done' && (
          <Alert variant={phase.verdict.status === 'completed' ? 'default' : 'destructive'} className={phase.verdict.status === 'completed' ? 'border-success/30 bg-success/5' : undefined}>
            {phase.verdict.status === 'completed' ? <CircleCheck className="text-success-foreground" /> : <CircleAlert />}
            <AlertTitle>
              {phase.verdict.status === 'completed'
                ? `${phase.verdict.signed} belge e-imzalandı.`
                : phase.verdict.status === 'partially'
                  ? `${phase.verdict.required} belgeden ${phase.verdict.signed} tanesi e-imzalandı.`
                  : 'Hiçbir imza kabul edilmedi.'}
            </AlertTitle>
            <AlertDescription>
              {phase.verdict.signer ? `İmzalayan: ${holder(phase.verdict.signer.subject)}` : phase.verdict.reason}
              <ul className="mt-2 flex flex-col gap-1">
                {phase.verdict.files.map((f) => (
                  <li key={f.fileId} className="flex items-center gap-2">
                    {f.verified ? <CircleCheck className="text-success-foreground size-3.5" /> : <CircleAlert className="size-3.5" />}
                    {names.get(f.fileId) ?? f.fileId}
                    {f.error && <span className="text-xs opacity-80">({f.error})</span>}
                  </li>
                ))}
              </ul>
            </AlertDescription>
          </Alert>
        )}
        <DialogFooter>
          <Button variant="outline" onClick={close}>
            {phase.kind === 'done' ? 'Kapat' : 'Vazgeç'}
          </Button>
          {phase.kind !== 'done' && (
            <Button onClick={() => void start()} disabled={busy}>
              {busy ? <Spinner /> : <FileSignature />} İmzala
            </Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
