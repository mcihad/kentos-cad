// A professional's chamber check while it is not done (docs/adr/9000 §4): pending, refused or suspended, and what
// that means for their work.
import { Hourglass, ShieldAlert } from 'lucide-react';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { useMe } from '@/hooks/use-session';

export function ChamberCheck() {
  const p = useMe().professional;
  if (!p || p.status === 'verified') return null;
  // The server refuses a pending, refused or suspended professional's application, its draft too.
  const words = {
    pending: {
      title: 'Oda kaydınız doğrulama bekliyor',
      text: 'Platform yöneticisi oda sicil numaranızı odanın kayıtlarıyla karşılaştırınca başvuru açabilir ve iş alabilirsiniz. Sonucu bildirimlerinizde görürsünüz.',
    },
    rejected: { title: 'Oda kaydınız doğrulanamadı', text: 'Başvuru açamaz ve iş alamazsınız. Ayrıntı için platform yöneticisine başvurun.' },
    suspended: { title: 'Hesabınız askıya alındı', text: 'Başvuru açamaz ve iş alamazsınız. Ayrıntı için platform yöneticisine başvurun.' },
  }[p.status];
  return (
    <Alert variant={p.status === 'pending' ? 'default' : 'destructive'} className={p.status === 'pending' ? 'border-warning/30 bg-warning/5' : undefined}>
      {p.status === 'pending' ? <Hourglass className="text-warning-foreground" /> : <ShieldAlert />}
      <AlertTitle>{words.title}</AlertTitle>
      <AlertDescription>
        {words.text}
        {p.statusNote && <span className="mt-1 block font-medium">Yönetici notu: {p.statusNote}</span>}
      </AlertDescription>
    </Alert>
  );
}
