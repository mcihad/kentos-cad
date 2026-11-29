// A cloud project's page (docs/adr/9000 §15): its drawing as the server draws it, the files kept beside it and, for a
// file project, its revisions; for a database project its records as the caller's role reads them, and the caller's
// access (docs/adr/9194). What a browser or a phone shows of a project without a CAD view.
import { useQueryClient, useSuspenseQuery } from '@tanstack/react-query';
import { createFileRoute } from '@tanstack/react-router';
import { Box, Database, Download, Eye, FileImage, FileText, ImageOff, Paperclip, Trash2, Upload } from 'lucide-react';
import { type DragEvent, useEffect, useRef, useState } from 'react';
import { toast } from 'sonner';
import { attachmentsQuery, projectDetailsQuery, recordsQuery, revisionsQuery } from '@/api/queries';
import { cloud } from '@/api/portal';
import type { AttachmentView, FeatureLayer, FeatureRecord, FileRevisions, LayerField, ProjectDetails, ProjectSummary } from '@/api/types';
import { type Column, DataTable } from '@/components/data-table';
import { ListEmpty } from '@/components/list-empty';
import { Fact, Page, PageHeader, Section } from '@/components/page';
import { UploadList, useUploads } from '@/components/uploads';
import { Badge } from '@/components/reui/badge';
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
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { AccessText, throughForms } from '@/features/projects/access';
import { messageOf } from '@/lib/errors';
import { bytes, day, moment } from '@/lib/format';
import { byLabel, byLayer, recordBase, valueText, withheldWords } from '@/lib/records';
import { cn } from '@/lib/utils';

/** The records the page reads at most: the first page of the server's, in id order. */
const READ = 500;

export const Route = createFileRoute('/_app/proje/$tenant/$project')({
  loader: async ({ context, params }) => {
    const d = await context.queryClient.ensureQueryData(projectDetailsQuery(params.tenant, params.project));
    const org = context.me.organizations.find((o) => o.tenantId === params.tenant);
    // The place the project belongs to, then its list: the same path as the organisation's own pages.
    const place = org
      ? [{ label: org.tenantName, to: `/kurum/${org.tenantSlug}` }, { label: 'Projeler', to: `/kurum/${org.tenantSlug}/projeler` }]
      : [{ label: 'Projelerim', to: '/mesleki/projeler' }];
    return { crumbs: [...place, { label: d.project.name }] };
  },
  component: ProjectPage,
});

/** The server's own words in a refusal's body, when it gives them. */
async function refusal(res: Response): Promise<string | null> {
  try {
    const body: unknown = await res.json();
    const message = (body as { message?: unknown } | null)?.message;
    return typeof message === 'string' ? message : null;
  } catch {
    return null;
  }
}

type Drawn = { state: 'loading' } | { state: 'shown'; url: string; drawn: number; skipped: number } | { state: 'none'; title: string; text: string };

/** The drawing: fetched with the session, its counts read from the answer, shown as a picture. */
function Drawing({ p }: { p: ProjectSummary }) {
  const [drawn, setDrawn] = useState<Drawn>({ state: 'loading' });
  useEffect(() => {
    let url: string | null = null;
    let live = true;
    void (async () => {
      try {
        const res = await fetch(cloud.previewUrl(p.tenantId, p.id, 1600), { credentials: 'same-origin' });
        if (!res.ok) {
          // A refusal says why in the server's words (a Veri girişi reads the records, not the drawing); a missing
          // drawing and a server that cannot draw now are said apart.
          const refused = res.status === 403 ? await refusal(res) : null;
          if (live)
            setDrawn({
              state: 'none',
              title: refused ? 'Çizim size kapalı' : 'Çizim yok',
              text: refused ?? (res.status === 404 ? 'Projede henüz kaydedilmiş bir çizim yok.' : 'Çizim şu an gösterilemiyor.'),
            });
          return;
        }
        const counts = { drawn: Number(res.headers.get('x-kentos-drawn') ?? 0), skipped: Number(res.headers.get('x-kentos-skipped') ?? 0) };
        url = URL.createObjectURL(await res.blob());
        if (live) setDrawn({ state: 'shown', url, ...counts });
      } catch {
        if (live) setDrawn({ state: 'none', title: 'Çizim yok', text: 'Sunucuya ulaşılamadı.' });
      }
    })();
    return () => {
      live = false;
      if (url) URL.revokeObjectURL(url);
    };
  }, [p.tenantId, p.id, p.dataRevision]);

  // The slot and the loading mark are what the forms acceptance waits on (apps/portal/scripts/forms-shots.mjs).
  if (drawn.state === 'loading')
    return (
      <div data-slot="project-drawing" data-loading="">
        <Skeleton className="aspect-[16/10] w-full rounded-none" />
      </div>
    );
  if (drawn.state === 'none')
    return (
      <div data-slot="project-drawing">
        <ListEmpty icon={ImageOff} title={drawn.title} description={drawn.text} />
      </div>
    );
  return (
    <figure data-slot="project-drawing" className="flex flex-col">
      <a href={drawn.url} target="_blank" rel="noopener" title="Tam boy aç" className="bg-muted/30 block border-b">
        <img src={drawn.url} alt="Projenin çizimi" className="mx-auto max-h-[560px] w-full object-contain" />
      </a>
      <figcaption className="text-muted-foreground px-5 py-3 text-xs">
        {drawn.skipped
          ? `${drawn.drawn} nesne çizildi; ${drawn.skipped} nesne (ölçü, tablo, resim…) önizlemede gösterilmez.`
          : `${drawn.drawn} nesne çizildi.`}
      </figcaption>
    </figure>
  );
}

/** A value in its cell: a value never written (NULL) muted, an empty text said to a screen reader. */
function Value({ field, raw }: { field: LayerField; raw: string | undefined }) {
  const text = valueText(field, raw);
  if (text === null)
    return (
      <span className="text-muted-foreground/70 font-mono text-[11px]" title="Hiç yazılmamış değer">
        NULL
      </span>
    );
  if (text === '') return <span title="Boş metin" aria-label="Boş metin" />;
  return <span>{text}</span>;
}

function LayerTable({ layer, records }: { layer: FeatureLayer; records: FeatureRecord[] }) {
  const columns: Column<FeatureRecord>[] = [
    {
      id: '__label',
      header: 'Ad',
      size: 140,
      cell: ({ row }) => recordBase(row.original).label ?? <span className="text-muted-foreground">—</span>,
    },
    ...layer.fields.map(
      (f): Column<FeatureRecord> => ({
        id: f.name,
        header: f.alias ?? f.name,
        cell: ({ row }) => <Value field={f} raw={recordBase(row.original).attrs[f.name]} />,
      }),
    ),
  ];
  const notes: string[] = [];
  if (layer.narrowed) notes.push('Formun kapsamı bu katmanın yalnız bazı kayıtlarını size açıyor; öbürleri burada yok.');
  if (layer.withheld?.length) notes.push(withheldWords(layer.withheld));
  return (
    <div className="flex flex-col">
      <DataTable
        columns={columns}
        data={byLabel(records)}
        initialPageSize={25}
        emptyMessage={layer.narrowed ? 'Formun kapsamında kayıt yok.' : 'Katmanda kayıt yok.'}
      />
      {notes.map((n) => (
        <p key={n} className="text-muted-foreground border-t px-5 py-2.5 text-xs">
          {n}
        </p>
      ))}
    </div>
  );
}

/** A database project's records by layer; none for a file project, whose objects are in its revisions. */
function Records({ p }: { p: ProjectSummary }) {
  const page = useSuspenseQuery(recordsQuery(p.tenantId, p.id, READ)).data;
  const layers = page.layers ?? [];
  if (!layers.length) return null;
  const by = byLayer(page.features);
  const read = layers.reduce((n, l) => n + (by.get(l.id)?.length ?? 0), 0);
  return (
    <Section title="Kayıtlar" description={page.next ? `İlk ${READ} kayıt okundu` : `${read} kayıt, ${layers.length} katman`}>
      <div data-slot="project-records">
      <Tabs defaultValue={layers[0].id} className="gap-0">
        <div className="overflow-x-auto border-b px-3">
          <TabsList variant="line" className="h-11">
            {layers.map((l) => (
              <TabsTrigger key={l.id} value={l.id} className="gap-1.5">
                {l.name}
                <span className="bg-muted text-muted-foreground tabular rounded-full px-1.5 text-[11px] leading-4">{by.get(l.id)?.length ?? 0}</span>
              </TabsTrigger>
            ))}
          </TabsList>
        </div>
        {layers.map((l) => (
          // Every layer stays in the page (the hidden ones too): a reader of the page's text finds all of them.
          <TabsContent key={l.id} value={l.id} forceMount className="data-[state=inactive]:hidden">
            <LayerTable layer={l} records={by.get(l.id) ?? []} />
          </TabsContent>
        ))}
      </Tabs>
      </div>
    </Section>
  );
}

function kindIcon(media: string, name: string) {
  if (media === 'application/pdf') return FileText;
  if (media.startsWith('image/') || media.startsWith('video/')) return FileImage;
  if (name.toLowerCase().endsWith('.kcad')) return Box;
  return Paperclip;
}

function RemoveAttachment({ p, a, onClose }: { p: ProjectSummary; a: AttachmentView; onClose: () => void }) {
  const qc = useQueryClient();
  const [busy, setBusy] = useState(false);
  return (
    <AlertDialog open onOpenChange={(o) => !o && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Ek kaldırılsın mı?</AlertDialogTitle>
          <AlertDialogDescription>“{a.name}” projeden kaldırılır.</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Vazgeç</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            disabled={busy}
            onClick={async (e) => {
              e.preventDefault();
              setBusy(true);
              try {
                await cloud.removeAttachment(p.tenantId, p.id, a.id);
                toast.success('Ek kaldırıldı.');
                onClose();
                await qc.invalidateQueries({ queryKey: attachmentsQuery(p.tenantId, p.id).queryKey });
              } catch (err) {
                toast.error(messageOf(err));
                setBusy(false);
              }
            }}
          >
            Kaldır
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}

/** Files dropped or chosen go up in parts, each with its progress; the server's refusal is shown as it says it. */
function AttachZone({ p }: { p: ProjectSummary }) {
  const qc = useQueryClient();
  const input = useRef<HTMLInputElement>(null);
  const [over, setOver] = useState(false);
  const [note, setNote] = useState('');
  const { sending, send, dismiss } = useUploads(
    (up) => cloud.attach(p.tenantId, p.id, up.id, note.trim() || null),
    async (added) => {
      toast.success(added === 1 ? 'Dosya eklendi.' : `${added} dosya eklendi.`);
      setNote('');
      await qc.invalidateQueries({ queryKey: attachmentsQuery(p.tenantId, p.id).queryKey });
    },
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
          En çok 512 MB. Bağlantı kesilirse yükleme kaldığı yerden sürer. Program, betik ve makrolu belge alınmaz.
        </p>
      </div>
      <div className="flex w-full max-w-xl flex-col gap-2 sm:flex-row">
        <Input
          value={note}
          onChange={(e) => setNote(e.target.value)}
          maxLength={2000}
          placeholder="Not (isteğe bağlı): “Kuzey cephe, 12 Kasım”"
          aria-label="Eklerin notu"
          className="bg-background flex-1"
        />
        <Button variant="outline" className="bg-background" onClick={() => input.current?.click()}>
          <Paperclip /> Dosya seç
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
    </div>
  );
}

function Attachments({ d }: { d: ProjectDetails }) {
  const p = d.project;
  const list = useSuspenseQuery(attachmentsQuery(p.tenantId, p.id)).data;
  const [removing, setRemoving] = useState<AttachmentView | null>(null);
  const canWrite = p.access.permissions.includes('feature.write') && p.state === 'active';
  const canDownload = p.access.permissions.includes('project.download');
  const columns: Column<AttachmentView>[] = [
    {
      id: 'name',
      header: 'Dosya',
      cell: ({ row }) => {
        const a = row.original;
        const Icon = kindIcon(a.mediaType, a.name);
        return (
          <div className="flex items-center gap-3">
            <span className="bg-muted text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg">
              <Icon className="size-4" />
            </span>
            <div className="grid min-w-0 leading-tight">
              <span className="truncate font-medium" title={`SHA-256 ${a.sha256}`}>
                {a.name}
              </span>
              <span className="text-muted-foreground truncate text-xs">{a.note ?? `${a.createdByName} ekledi`}</span>
            </div>
          </div>
        );
      },
    },
    { id: 'size', header: 'Boyut', size: 100, cell: ({ row }) => <span className="text-muted-foreground tabular">{bytes(row.original.size)}</span> },
    { id: 'added', header: 'Eklendi', size: 140, cell: ({ row }) => <span className="text-muted-foreground tabular whitespace-nowrap">{moment(row.original.createdAt)}</span> },
    {
      id: 'scan',
      header: 'Tarama',
      size: 120,
      cell: ({ row }) =>
        row.original.scan === 'clean' ? (
          <Badge variant="success-light" radius="full">
            Tarandı
          </Badge>
        ) : row.original.scanNote ? (
          <Tooltip>
            <TooltipTrigger asChild>
              <span>
                <Badge variant="warning-light" radius="full">
                  Taranamadı
                </Badge>
              </span>
            </TooltipTrigger>
            <TooltipContent className="max-w-xs">{row.original.scanNote}</TooltipContent>
          </Tooltip>
        ) : null,
    },
    {
      id: 'act',
      header: '',
      size: 130,
      cell: ({ row }) => {
        const a = row.original;
        return (
          <div className="flex justify-end gap-0.5">
            {canDownload && a.viewable && (
              <Button variant="ghost" size="icon-sm" asChild aria-label={`${a.name} dosyasını aç`}>
                <a href={cloud.attachmentUrl(p.tenantId, p.id, a.id, true)} target="_blank" rel="noopener">
                  <Eye />
                </a>
              </Button>
            )}
            {canDownload && (
              <Button variant="ghost" size="icon-sm" asChild aria-label={`${a.name} dosyasını indir`}>
                <a href={cloud.attachmentUrl(p.tenantId, p.id, a.id)} download={a.name}>
                  <Download />
                </a>
              </Button>
            )}
            {canWrite && (
              <Button variant="ghost" size="icon-sm" aria-label={`${a.name} dosyasını kaldır`} onClick={() => setRemoving(a)}>
                <Trash2 />
              </Button>
            )}
          </div>
        );
      },
    },
  ];
  return (
    <Section title="Ekler" description={canWrite ? 'Rapor, pafta, çizelge, fotoğraf ya da kaynak dosyaları projenin yanında saklanır.' : 'Ek koymak için projede değişiklik yetkisi gerekir.'}>
      <DataTable
        columns={columns}
        data={list}
        getRowId={(a) => a.id}
        emptyMessage={<ListEmpty icon={Paperclip} title="Ek yok" description="Rapor, pafta, çizelge, fotoğraf ya da kaynak dosyaları projenin yanında burada saklanır." />}
      />
      {canWrite && <AttachZone p={p} />}
      {removing && <RemoveAttachment p={p} a={removing} onClose={() => setRemoving(null)} />}
    </Section>
  );
}

function Revisions({ p, r }: { p: ProjectSummary; r: FileRevisions }) {
  const canDownload = p.access.permissions.includes('project.download');
  const shown = r.revisions.slice(0, 12);
  return (
    <Section title="Revizyonlar" description={r.revisions.length > 12 ? `Son 12 / ${r.revisions.length}` : `${r.revisions.length} revizyon`}>
      {shown.length === 0 ? (
        <ListEmpty icon={Box} title="Revizyon yok" description="Proje KentOS’tan buluta kaydedilince revizyonlar burada görünür." />
      ) : (
        <ul className="divide-y">
          {shown.map((v) => (
            <li key={v.revision} className="flex items-center gap-3 px-5 py-3">
              <span className="bg-muted tabular flex size-8 shrink-0 items-center justify-center rounded-md text-xs font-semibold">{v.revision}</span>
              <div className="grid min-w-0 flex-1 leading-tight">
                <span className="truncate text-sm font-medium">{v.createdByName}</span>
                <span className="text-muted-foreground tabular text-xs">
                  {day(v.createdAt)} · {bytes(v.size)}
                  {v.objects ? ` · ${v.objects} nesne` : ''}
                </span>
              </div>
              {canDownload && (
                <Button variant="ghost" size="icon-sm" asChild aria-label={`${v.revision}. revizyonu indir`}>
                  <a href={cloud.revisionUrl(p.tenantId, p.id, v.revision)} download={`${p.name}-r${v.revision}.kcad`}>
                    <Download />
                  </a>
                </Button>
              )}
            </li>
          ))}
        </ul>
      )}
    </Section>
  );
}

function FileRevisionsCard({ p }: { p: ProjectSummary }) {
  const r = useSuspenseQuery(revisionsQuery(p.tenantId, p.id)).data;
  return <Revisions p={p} r={r} />;
}

function ObjectCount({ d }: { d: ProjectDetails }) {
  const p = d.project;
  if (p.storage !== 'file') return <span className="tabular">{d.featureCount}</span>;
  return <FileObjects p={p} />;
}

/** A file project's objects are in its revisions, not in the database: its newest revision says how many. */
function FileObjects({ p }: { p: ProjectSummary }) {
  const r = useSuspenseQuery(revisionsQuery(p.tenantId, p.id)).data;
  return <span className="tabular">{r.revisions[0]?.objects ?? '—'}</span>;
}

function ProjectPage() {
  const { tenant, project } = Route.useParams();
  const d = useSuspenseQuery(projectDetailsQuery(tenant, project)).data;
  const p = d.project;
  const where = p.tenantKind === 'personal' ? 'Kişisel alan' : p.tenantName;
  const StorageIcon = p.storage === 'file' ? Box : Database;
  const forms = throughForms(p.access);
  return (
    <Page>
      <PageHeader
        title={p.name}
        description={p.description || `${where}. ${p.storage === 'file' ? 'Dosya olarak saklanan proje.' : 'Nesneleri veritabanında saklanan proje.'}`}
        actions={
          // One who reads the records through forms alone (a Veri girişi) is not given the drawing.
          !forms && (
            <Button variant="outline" asChild>
              <a href={cloud.previewUrl(p.tenantId, p.id, 2400)} download={`${p.name}.svg`}>
                <Download /> Çizimi indir (SVG)
              </a>
            </Button>
          )
        }
      >
        <div className="mt-1 flex flex-wrap items-center gap-2">
          <Badge variant="outline" radius="full" className="gap-1">
            <StorageIcon className="size-3" />
            {p.storage === 'file' ? 'Dosya projesi' : 'Veritabanı projesi'}
          </Badge>
          {p.state !== 'active' && (
            <Badge variant="warning-light" radius="full">
              {p.state === 'archived' ? 'Arşivde' : 'Çöp kutusunda'}
            </Badge>
          )}
          {p.tags.map((t) => (
            <Badge key={t} variant="secondary" radius="full">
              {t}
            </Badge>
          ))}
        </div>
      </PageHeader>
      <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_360px]">
        <div className="flex min-w-0 flex-col gap-6">
          <Section title="Çizim">
            <Drawing p={p} />
          </Section>
          {p.storage === 'database' && <Records p={p} />}
          <Attachments d={d} />
        </div>
        <aside className="flex flex-col gap-6">
          <Section title="Künye" contentClassName="px-5 py-2">
            <dl className="divide-y">
              <Fact label="Çalışma alanı">{where}</Fact>
              <Fact label="Saklama">{p.storage === 'file' ? 'Dosya (KCAD revizyonları)' : 'Veritabanı'}</Fact>
              <Fact label="Nesne">
                <ObjectCount d={d} />
              </Fact>
              <Fact label="Katman">
                <span className="tabular">{d.layerCount}</span>
              </Fact>
              <Fact label="Koordinat sistemi">{p.srid ? <span className="tabular">EPSG:{p.srid}</span> : 'Yerel (atanmamış)'}</Fact>
              <Fact label="Son değişiklik">{moment(p.updatedAt)}</Fact>
              <Fact label="Sahibi">{p.ownerName || null}</Fact>
            </dl>
          </Section>
          <Section title="Erişiminiz" contentClassName="px-5 py-4">
            <AccessText access={p.access} />
          </Section>
          {p.storage === 'file' && <FileRevisionsCard p={p} />}
        </aside>
      </div>
    </Page>
  );
}
