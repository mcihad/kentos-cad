// The frame of the pages before signing in: the form on one side, what the portal is for on the other.
import { FileSignature, Inbox, Send } from 'lucide-react';
import type { ReactNode } from 'react';
import { Brand } from '@/components/brand';

const POINTS = [
  { icon: Inbox, title: 'Başvurular', text: 'Mimar ve mühendisler belediyelere başvurusunu paketleriyle gönderir, yazışır, düzeltir.' },
  { icon: Send, title: 'Proje aktarımları', text: 'Belediye bir işi meslek mensubuna aktarır; teslim de onay da aynı dosyada kalır.' },
  { icon: FileSignature, title: 'E-imza ve harç', text: 'Paketler KentOS İmza ile imzalanır, harçlar tarifeden hesaplanır.' },
];

export function AuthLayout({ children, wide = false }: { children: ReactNode; wide?: boolean }) {
  return (
    <div className="grid min-h-svh lg:grid-cols-[minmax(0,1fr)_minmax(0,0.9fr)]">
      <div className="flex flex-col gap-4 p-6 md:p-10">
        <Brand />
        <div className="flex flex-1 items-center justify-center py-8">
          <div data-slot="auth-card" className={wide ? 'w-full max-w-2xl' : 'w-full max-w-sm'}>
            {children}
          </div>
        </div>
        <p className="text-muted-foreground text-center text-xs lg:text-left">
          KentOS Bulut · Belediyeler ve meslek mensupları için dosya yönetimi
        </p>
      </div>
      <aside className="relative hidden overflow-hidden bg-[#13305f] text-white lg:flex">
        <div
          aria-hidden="true"
          className="absolute inset-0 opacity-[0.14]"
          style={{
            backgroundImage:
              'linear-gradient(rgba(255,255,255,.55) 1px, transparent 1px), linear-gradient(90deg, rgba(255,255,255,.55) 1px, transparent 1px)',
            backgroundSize: '44px 44px',
          }}
        />
        <div aria-hidden="true" className="absolute -top-40 -right-40 size-[520px] rounded-full bg-[#3a6ccc]/40 blur-3xl" />
        <div aria-hidden="true" className="absolute -bottom-48 -left-24 size-[460px] rounded-full bg-[#f2b632]/20 blur-3xl" />
        <div className="relative z-10 flex flex-1 flex-col justify-between p-12">
          <span className="w-fit rounded-full border border-white/20 bg-white/10 px-3 py-1 text-xs font-medium backdrop-blur">
            Belediye · Mimar · Mühendis
          </span>
          <div className="flex max-w-md flex-col gap-8">
            <h2 className="text-3xl leading-tight font-semibold tracking-tight text-balance">
              İmar dosyaları tek yerde, iki taraf da aynı ekrana bakar.
            </h2>
            <ul className="flex flex-col gap-5">
              {POINTS.map(({ icon: Icon, title, text }) => (
                <li key={title} className="flex gap-3">
                  <span className="flex size-9 shrink-0 items-center justify-center rounded-lg bg-white/10 ring-1 ring-white/15">
                    <Icon className="size-4.5" />
                  </span>
                  <div>
                    <p className="font-medium">{title}</p>
                    <p className="text-sm text-white/70">{text}</p>
                  </div>
                </li>
              ))}
            </ul>
          </div>
          <p className="text-xs text-white/50">Yasal süreler İmar Kanunu m.22 ve m.30'a göre resmî tatiller düşülerek sayılır.</p>
        </div>
      </aside>
    </div>
  );
}
