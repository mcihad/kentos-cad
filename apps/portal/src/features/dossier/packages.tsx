// A dossier's packages on its page (docs/adr/9000 §7): the one being prepared (files dropped or chosen, a cloud
// project's present state added), each package as it was sent, and a KentOS project file opened as a project in the
// reader's own workspace or their organisation's.
import { useQuery } from '@tanstack/react-query';
import { Box, CircleAlert, Download, ExternalLink, FileSignature, FileText, FolderClosed, FolderOpen, Paperclip, ShieldCheck, Trash2, Upload } from 'lucide-react';
import { type DragEvent, useRef, useState } from 'react';
import { toast } from 'sonner';
import { dossierSignaturesQuery, projectsQuery } from '@/api/queries';
import { dossier as api } from '@/api/portal';
import type { DossierDetail, DossierFileView, DossierRound, DossierSignatureView } from '@/api/types';
import { Badge } from '@/components/reui/badge';
import { ListEmpty } from '@/components/list-empty';
import { UploadList, useUploads } from '@/components/uploads';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Label } from '@/components/ui/label';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useCatalog } from '@/hooks/use-session';
import { messageOf } from '@/lib/errors';
import { bytes, moment } from '@/lib/format';
import { cn } from '@/lib/utils';
import { SignDialog, SignatureMark } from './sign';
import { useDossierChanged } from './use-dossier';

type Signatures = Map<string, DossierSignatureView[]>;

function FileIcon({ f }: { f: DossierFileView }) {
  const pdf = f.mediaType === 'application/pdf' || f.name.toLowerCase().endsWith('.pdf');
  return (
    <span
      className={cn(
        'flex size-9 shrink-0 items-center justify-center rounded-lg',
        f.isProject ? 'bg-primary/10 text-primary' : pdf ? 'bg-destructive/10 text-destructive' : 'bg-muted text-muted-foreground',
      )}
    >
      {f.isProject ? <Box className="size-4" /> : <FileText className="size-4" />}
    </span>
  );
}

/** Opens a KentOS project file as a new project of the reader. */
function ImportDialog({ dossier, file, onClose }: { dossier: DossierDetail; file: DossierFileView; onClose: () => void }) {
  const member = dossier.side === 'municipality';
  const where = member ? `${dossier.organization.name} kurumunun projeleri` : 'kişisel çalışma alanınız';
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Proje olarak aç</DialogTitle>
          <DialogDescription>
            “{file.name}” dosyası {where} içinde yeni bir dosya projesi olarak açılacak. Dosyadaki çizim olduğu gibi kalır; projede yaptığınız değişiklik bu
            dosyayı değiştirmez.
          </DialogDescription>
        </DialogHeader>
        {failure && (
          <Alert variant="destructive">
            <CircleAlert />
            <AlertDescription>{failure}</AlertDescription>
          </Alert>
        )}
        <DialogFooter>
          <DialogClose asChild>
            <Button variant="outline">Vazgeç</Button>
          </DialogClose>
          <Button
            disabled={busy}
            onClick={async () => {
              setBusy(true);
              try {
                const made = await api.importFile(dossier.summary.id, file.id, member ? dossier.organization.tenantId : null);
                toast.success(`“${made.name}” projesi açıldı; KentOS'ta bulut projeleri arasında.`);
                onClose();
              } catch (e) {
                setFailure(messageOf(e));
                setBusy(false);
              }
            }}
          >
            {busy ? <Spinner /> : <ExternalLink />} Proje olarak aç
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function FileRow({ dossier, file, signatures }: { dossier: DossierDetail; file: DossierFileView; signatures: DossierSignatureView[] }) {
  const changed = useDossierChanged(dossier.summary.id);
  const [importing, setImporting] = useState(false);
  const [removing, setRemoving] = useState(false);
  return (
    <div className="hover:bg-muted/40 flex items-center gap-3 px-4 py-3 transition-colors">
      <FileIcon f={file} />
      <div className="grid min-w-0 flex-1 gap-1">
        <span className="truncate text-sm font-medium" title={`${file.name} (SHA-256 ${file.sha256})`}>
          {file.name}
        </span>
        <div className="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
          <span>{file.docTypeLabel}</span>
          <span aria-hidden="true">·</span>
          <span className="tabular">{bytes(file.size)}</span>
          <span aria-hidden="true">·</span>
          <span>{file.addedByName}</span>
          {file.source && (
            <>
              <span aria-hidden="true">·</span>
              <span>Projeden: {file.source.projectName}</span>
            </>
          )}
          {file.scan === 'clean' ? (
            <Badge variant="success-light" size="sm" radius="full" className="gap-1" title="Antivirüs taramasından geçti">
              <ShieldCheck /> Tarandı
            </Badge>
          ) : (
            file.scanNote && (
              <Badge variant="warning-light" size="sm" radius="full" title={file.scanNote}>
                Taranamadı
              </Badge>
            )
          )}
          <SignatureMark file={file} signatures={signatures} />
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-1">
        {file.isProject && file.state === 'final' && dossier.canImport && (
          <Tooltip>
            <TooltipTrigger asChild>
              <Button variant="ghost" size="icon" aria-label="Proje olarak aç" onClick={() => setImporting(true)}>
                <ExternalLink />
              </Button>
            </TooltipTrigger>
            <TooltipContent>Proje olarak aç</TooltipContent>
          </Tooltip>
        )}
        <Tooltip>
          <TooltipTrigger asChild>
            <Button variant="ghost" size="icon" asChild>
              <a href={api.fileUrl(dossier.summary.id, file.id)} download={file.name} aria-label={`${file.name} dosyasını indir`}>
                <Download />
              </a>
            </Button>
          </TooltipTrigger>
          <TooltipContent>İndir</TooltipContent>
        </Tooltip>
        {file.state === 'pending' && (
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant="ghost"
                size="icon"
                aria-label={`${file.name} dosyasını paketten çıkar`}
                disabled={removing}
                onClick={async () => {
                  setRemoving(true);
                  try {
                    await api.removeFile(dossier.summary.id, file.id);
                    await changed();
                  } catch (e) {
                    toast.error(messageOf(e));
                    setRemoving(false);
                  }
                }}
              >
                {removing ? <Spinner /> : <Trash2 />}
              </Button>
            </TooltipTrigger>
            <TooltipContent>Paketten çıkar</TooltipContent>
          </Tooltip>
        )}
      </div>
      {importing && <ImportDialog dossier={dossier} file={file} onClose={() => setImporting(false)} />}
    </div>
  );
}

/** What a round is called on its page. */
function roundTitle(d: DossierDetail, r: DossierRound): string {
  if (d.summary.direction === 'application') return r.round === 1 ? 'İlk başvuru' : `${r.round}. sürüm (düzeltilmiş)`;
  return r.round === 1 ? 'Belediyenin gönderdiği paket' : `${r.round - 1}. teslim`;
}

/** Adds a cloud project's present state to the package. */
function FromProjectDialog({ dossier, onClose }: { dossier: DossierDetail; onClose: () => void }) {
  const member = dossier.side === 'municipality';
  const catalog = useCatalog();
  const changed = useDossierChanged(dossier.summary.id);
  const projects = useQuery(projectsQuery(member ? 'organization' : 'mine', member ? dossier.organization.tenantId : undefined));
  const [picked, setPicked] = useState('');
  const [docType, setDocType] = useState('kentos_project');
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  const rows = (projects.data?.projects ?? []).filter((p) => p.state === 'active');
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()}>
      <DialogContent className="sm:max-w-xl">
        <DialogHeader>
          <DialogTitle>Projeden ekle</DialogTitle>
          <DialogDescription>
            {member
              ? `${dossier.organization.name} kurumunun projelerinden birini seçin. Projenin şimdiki hâli bir KCAD dosyası olarak pakete eklenir.`
              : 'Projelerinizden birini seçin. Projenin şimdiki hâli bir KCAD dosyası olarak pakete eklenir; projede sonra yaptığınız değişiklik pakete geçmez.'}
          </DialogDescription>
        </DialogHeader>
        <ScrollArea className="max-h-72 rounded-lg border">
          {projects.isPending ? (
            <div className="flex flex-col gap-2 p-3">
              <Skeleton className="h-12" />
              <Skeleton className="h-12" />
            </div>
          ) : rows.length ? (
            <RadioGroup value={picked} onValueChange={setPicked} className="gap-0 divide-y">
              {rows.map((p) => {
                const value = `${p.tenantId}/${p.id}`;
                return (
                  <Label key={value} htmlFor={value} className="hover:bg-muted/50 flex cursor-pointer items-center gap-3 px-3 py-2.5 font-normal">
                    <RadioGroupItem value={value} id={value} />
                    <span className="bg-primary/10 text-primary flex size-8 items-center justify-center rounded-md">
                      <Box className="size-4" />
                    </span>
                    <span className="grid flex-1 leading-tight">
                      <span className="font-medium">{p.name}</span>
                      <span className="text-muted-foreground text-xs">
                        {p.storage === 'file' ? 'Dosya projesi' : 'Veritabanı projesi'}, son değişiklik {moment(p.updatedAt)}
                      </span>
                    </span>
                  </Label>
                );
              })}
            </RadioGroup>
          ) : (
            <p className="text-muted-foreground p-6 text-center text-sm">
              {member ? 'Kurumun projesi yok. KentOS masaüstünden buluta proje kaydedin.' : 'Bulutta projeniz yok. KentOS masaüstünden projenizi buluta kaydedin; burada görünür.'}
            </p>
          )}
        </ScrollArea>
        <div className="grid gap-2">
          <Label>Belge türü</Label>
          <Select value={docType} onValueChange={setDocType}>
            <SelectTrigger className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {(catalog?.docTypes ?? []).map((t) => (
                <SelectItem key={t.code} value={t.code}>
                  {t.label}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        {failure && (
          <Alert variant="destructive">
            <CircleAlert />
            <AlertDescription>{failure}</AlertDescription>
          </Alert>
        )}
        <DialogFooter>
          <DialogClose asChild>
            <Button variant="outline">Vazgeç</Button>
          </DialogClose>
          <Button
            disabled={busy || !picked}
            onClick={async () => {
              const [tenantId, projectId] = picked.split('/');
              setBusy(true);
              try {
                await api.fromProject(dossier.summary.id, tenantId, projectId, docType);
                toast.success('Proje pakete eklendi.');
                onClose();
                await changed();
              } catch (e) {
                setFailure(messageOf(e));
                setBusy(false);
              }
            }}
          >
            {busy && <Spinner />} Pakete ekle
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}


function DropZone({ dossier }: { dossier: DossierDetail }) {
  const catalog = useCatalog();
  const changed = useDossierChanged(dossier.summary.id);
  const input = useRef<HTMLInputElement>(null);
  const [over, setOver] = useState(false);
  const [docType, setDocType] = useState('');
  const [fromProject, setFromProject] = useState(false);
  const wanted = new Set(dossier.checklist?.items.filter((i) => !i.present).map((i) => i.docType) ?? []);
  const { sending, send, dismiss } = useUploads(
    (up) => api.fromUpload(dossier.summary.id, up.id, docType || null),
    () => changed(),
  );
  const drop = (e: DragEvent) => {
    e.preventDefault();
    setOver(false);
    void send(Array.from(e.dataTransfer.files));
  };
  return (
    <div
      className={cn(
        'm-4 flex flex-col items-center gap-3 rounded-xl border-2 border-dashed px-4 py-6 text-center transition-colors',
        over ? 'border-primary bg-primary/5' : 'border-border bg-muted/20',
      )}
      onDragOver={(e) => {
        e.preventDefault();
        setOver(true);
      }}
      onDragLeave={() => setOver(false)}
      onDrop={drop}
    >
      <span className="bg-background flex size-10 items-center justify-center rounded-full border shadow-xs">
        <Upload className="text-muted-foreground size-4" />
      </span>
      <div>
        <p className="text-sm font-medium">Dosyaları buraya bırakın ya da seçin</p>
        <p className="text-muted-foreground mt-1 max-w-lg text-xs">
          En çok 200 MB. KentOS proje dosyası (KCAD), PDF, çizim, resim ve ofis belgeleri; program, betik ve makrolu belge alınmaz. Bağlantı kesilirse yükleme
          kaldığı yerden sürer.
        </p>
      </div>
      <div className="flex w-full max-w-xl flex-col gap-2 sm:flex-row">
        <Select value={docType || undefined} onValueChange={setDocType}>
          <SelectTrigger className="bg-background flex-1" aria-label="Eklenecek dosyaların belge türü">
            <SelectValue placeholder="Belge türü (isteğe bağlı)" />
          </SelectTrigger>
          <SelectContent>
            {(catalog?.docTypes ?? []).map((t) => (
              <SelectItem key={t.code} value={t.code}>
                {t.label}
                {wanted.has(t.code) ? ' (eksik)' : ''}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <Button variant="outline" className="bg-background" onClick={() => input.current?.click()}>
          <Paperclip /> Dosya seç
        </Button>
        <Button variant="outline" className="bg-background" onClick={() => setFromProject(true)}>
          <Box /> Projeden ekle
        </Button>
      </div>
      <input
        ref={input}
        type="file"
        multiple
        hidden
        onChange={(e) => {
          void send(Array.from(e.target.files ?? []));
          e.target.value = '';
        }}
      />
      <UploadList sending={sending} onDismiss={dismiss} />
      {fromProject && <FromProjectDialog dossier={dossier} onClose={() => setFromProject(false)} />}
    </div>
  );
}

function SignButton({ dossier, files }: { dossier: DossierDetail; files: DossierFileView[] }) {
  const [open, setOpen] = useState(false);
  if (!dossier.canSign || !files.length) return null;
  return (
    <>
      <Button variant="ghost" size="sm" onClick={() => setOpen(true)}>
        <FileSignature /> E-imzala
      </Button>
      {open && <SignDialog dossier={dossier} files={files} onClose={() => setOpen(false)} />}
    </>
  );
}

function RoundHeader({ icon: Icon, title, meta, children }: { icon: typeof FolderClosed; title: string; meta: string; children?: React.ReactNode }) {
  return (
    <div className="bg-muted/30 flex flex-wrap items-center gap-x-3 gap-y-1 border-b px-4 py-2.5">
      <Icon className="text-muted-foreground size-4" />
      <span className="text-sm font-semibold">{title}</span>
      <span className="text-muted-foreground text-xs">{meta}</span>
      <span className="ml-auto">{children}</span>
    </div>
  );
}

/** The packages: the one being prepared (when the reader prepares it), then every sent one, newest first. */
export function Packages({ dossier }: { dossier: DossierDetail }) {
  const signed = useQuery(dossierSignaturesQuery(dossier.summary.id));
  const sigs: Signatures = new Map();
  for (const s of signed.data ?? []) sigs.set(s.fileId, [...(sigs.get(s.fileId) ?? []), s]);
  const d = dossier;
  const pendingTitle =
    d.summary.direction === 'application'
      ? d.summary.round
        ? `Hazırlanan ${d.pendingRound}. sürüm`
        : 'Hazırlanan başvuru paketi'
      : d.side === 'municipality'
        ? 'Gönderilecek paket'
        : `Hazırlanan ${d.pendingRound - 1}. teslim`;
  const rounds = [...d.rounds].reverse();
  return (
    <div className="flex flex-col gap-4">
      {d.canAddFiles && (
        <Card className="gap-0 overflow-hidden border-dashed py-0">
          <RoundHeader icon={Upload} title={pendingTitle} meta="Gönderene kadar yalnız siz görürsünüz; gönderilen dosya değiştirilmez.">
            <SignButton dossier={d} files={d.pending} />
          </RoundHeader>
          {d.pending.length > 0 && (
            <div className="divide-y border-b">
              {d.pending.map((f) => (
                <FileRow key={f.id} dossier={d} file={f} signatures={sigs.get(f.id) ?? []} />
              ))}
            </div>
          )}
          <DropZone dossier={d} />
        </Card>
      )}
      {rounds.map((r) => (
        <Card key={r.round} className="gap-0 overflow-hidden py-0">
          <RoundHeader icon={FolderOpen} title={roundTitle(d, r)} meta={r.sentAt ? `${moment(r.sentAt)} gönderildi · ${r.files.length} dosya` : `${r.files.length} dosya`}>
            <SignButton dossier={d} files={r.files} />
          </RoundHeader>
          <CardContent className="divide-y p-0">
            {r.files.map((f) => (
              <FileRow key={f.id} dossier={d} file={f} signatures={sigs.get(f.id) ?? []} />
            ))}
          </CardContent>
        </Card>
      ))}
      {!d.canAddFiles && !rounds.length && (
        <Card className="py-0">
          <ListEmpty
            icon={FolderClosed}
            title="Henüz paket yok"
            description={
              d.side === 'professional' && d.summary.direction === 'transfer'
                ? 'Belediye işi dosyasız gönderdi; ayrıntı açıklamada ve yazışmada.'
                : 'Gönderilen paketler burada sürüm sürüm görünür.'
            }
          />
        </Card>
      )}
    </div>
  );
}
