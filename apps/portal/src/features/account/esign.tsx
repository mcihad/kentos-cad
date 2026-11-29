// Hesabım › E-imza (docs/adr/9004): whether KentOS İmza runs on this computer, where this browser reaches it, and
// what to write into its settings so that it trusts this server's requests (the server's public key, its names and
// this portal's address as an allowed origin).
import { useQuery } from '@tanstack/react-query';
import { Copy, RefreshCw, TriangleAlert } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';
import { signingTrustQuery } from '@/api/queries';
import { Fact, Section } from '@/components/page';
import { StatusBadge } from '@/components/status-badge';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { DEFAULT_BASE, imza, imzaBase, setImzaBase } from '@/lib/imza';
import { messageOf } from '@/lib/errors';

function Status({ base }: { base: string }) {
  const check = useQuery({
    queryKey: ['imza', base],
    queryFn: async () => {
      const [health, info] = await Promise.all([imza.health(), imza.info()]);
      return { health, info };
    },
    retry: false,
    staleTime: 0,
  });
  if (check.isPending) return <Skeleton className="h-24 w-full" />;
  if (check.isError) {
    return (
      <div className="flex flex-col gap-2">
        <div className="flex items-center gap-2">
          <StatusBadge tone="danger">Ulaşılamadı</StatusBadge>
          <span className="text-muted-foreground font-mono text-xs">{base}</span>
        </div>
        <p className="text-muted-foreground text-sm">{messageOf(check.error)}</p>
        <div>
          <Button variant="outline" size="sm" onClick={() => void check.refetch()}>
            <RefreshCw /> Yeniden dene
          </Button>
        </div>
      </div>
    );
  }
  const { health, info } = check.data;
  return (
    <div className="flex flex-col gap-3">
      <div className="flex items-center gap-2">
        <StatusBadge tone="success">Çalışıyor</StatusBadge>
        <span className="text-sm">KentOS İmza {health.version}</span>
      </div>
      <dl className="divide-y">
        <Fact label="PIN penceresi">{health.interactiveAgent ? 'Açık' : 'Kapalı: KentOS İmza uygulamasını başlatın'}</Fact>
        <Fact label="Takılı kart">{String(health.devices)}</Fact>
        <Fact label="PIN girişi">{info.pinEntry === 'NATIVE' ? 'KentOS İmza penceresinde (PIN tarayıcıya gelmez)' : 'Tarayıcıda (geliştirme kipi, güvensiz)'}</Fact>
        <Fact label="Sunucu anahtarı">{info.trustConfigured ? 'Yazılmış' : 'Yazılmamış: aşağıdaki satırları ekleyin'}</Fact>
        {info.mockToken && <Fact label="Kart">Deneme kartı (gerçek değil)</Fact>}
      </dl>
      {info.insecurePinEntry && (
        <Alert className="border-warning/30 bg-warning/5">
          <TriangleAlert className="text-warning-foreground" />
          <AlertTitle>PIN tarayıcıdan geçiyor.</AlertTitle>
          <AlertDescription>Bu kip yalnız geliştirme içindir; KENTOS_IMZA_PIN_ENTRY ayarını kaldırın.</AlertDescription>
        </Alert>
      )}
    </div>
  );
}

function Setup() {
  const trust = useQuery({ ...signingTrustQuery, retry: false });
  if (trust.isPending) return <Skeleton className="h-28 w-full" />;
  if (trust.isError) {
    return (
      <Alert>
        <AlertTitle>Bu sunucuda e-imza açık değil.</AlertTitle>
        <AlertDescription>{messageOf(trust.error)}</AlertDescription>
      </Alert>
    );
  }
  const t = trust.data;
  const lines = [
    `KENTOS_IMZA_TRUST_KEY=${t.publicKey}`,
    `KENTOS_IMZA_TRUST_ISSUER=${t.issuer}`,
    `KENTOS_IMZA_TRUST_AUDIENCE=${t.audience}`,
    `KENTOS_IMZA_ORIGINS=${location.origin}`,
  ].join('\n');
  return (
    <div className="flex flex-col gap-3">
      <p className="text-muted-foreground text-sm">
        KentOS İmza yalnız bu sunucunun imzaladığı istekleri kabul eder ve yalnız izin verilen sayfalarla konuşur. Bu satırları KentOS İmza’nın ayar dosyasına
        yazın (Linux’ta <code className="bg-muted rounded px-1 font-mono text-xs">~/.config/kentos-cad/imza.env</code>) ve servisi yeniden başlatın:
      </p>
      <pre className="bg-muted overflow-x-auto rounded-lg p-3 font-mono text-xs leading-relaxed">{lines}</pre>
      <div>
        <Button
          variant="outline"
          size="sm"
          onClick={async () => {
            try {
              await navigator.clipboard.writeText(lines);
              toast.success('Ayar satırları kopyalandı.');
            } catch {
              toast.error('Pano kullanılamıyor; satırları seçip kopyalayın.');
            }
          }}
        >
          <Copy /> Satırları kopyala
        </Button>
      </div>
    </div>
  );
}

export function ESign() {
  const [base, setBase] = useState(imzaBase());
  const [text, setText] = useState(base);
  return (
    <div className="flex flex-col gap-6">
      <Section
        title="E-imza"
        description="Dosyalardaki belgeleri nitelikli elektronik sertifikanızla imzalamak için bilgisayarınızda KentOS İmza çalışmalı. Kart ve PIN yalnız onun penceresinde istenir."
        contentClassName="flex flex-col gap-6 p-5"
      >
        <Status base={base} />
        <Field className="max-w-xl">
          <FieldLabel htmlFor="imza-base">KentOS İmza adresi (bu tarayıcı)</FieldLabel>
          <div className="flex gap-2">
            <Input id="imza-base" value={text} onChange={(e) => setText(e.target.value)} spellCheck={false} className="font-mono text-sm" />
            <Button
              variant="secondary"
              onClick={() => {
                setImzaBase(text);
                const saved = imzaBase();
                setText(saved);
                setBase(saved);
                toast.success('Adres bu tarayıcıda saklandı.');
              }}
            >
              Kaydet
            </Button>
          </div>
          <FieldDescription>Varsayılan {DEFAULT_BASE}; yalnız bu bilgisayardaki servis.</FieldDescription>
        </Field>
      </Section>
      <Section title="Kurulum" contentClassName="p-5">
        <Setup />
      </Section>
    </div>
  );
}
