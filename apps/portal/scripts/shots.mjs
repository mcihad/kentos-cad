// Screenshots of the cloud portal (docs/adr/9000 §9, docs/adr/9005), each person signed in through the sign-in page
// with the keyboard as they would: the platform administrator, a municipality's owner, an architect (who also owns an
// office) and a professional waiting for the check. Every page of their places, the windows a page opens (opened,
// never sent: the tour changes nothing, so it can run again), the dark theme and a phone's width. Run after
// scripts/seed.mjs:
//
//   PORTAL_URL=http://127.0.0.1:5180/ PORTAL_ADMIN_PASSWORD=… PORTAL_DEMO_PASSWORD=… node scripts/shots.mjs [name…]
//
// A name (or a part of one) takes only those pictures. The pictures go to .run/gui-evidence/portal/ (CLAUDE.md: GUI
// evidence, never in Git). The KentOS İmza address is pointed at a closed port first: the tour never calls the
// signing service of the computer it runs on.
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { launch, sleep } from './cdp.mjs';

const PORTAL = process.env.PORTAL_URL ?? 'http://127.0.0.1:5180/';
const PASSWORD = process.env.PORTAL_DEMO_PASSWORD;
const ADMIN_PASSWORD = process.env.PORTAL_ADMIN_PASSWORD;
if (!PASSWORD || !ADMIN_PASSWORD) throw new Error('PORTAL_DEMO_PASSWORD ve PORTAL_ADMIN_PASSWORD gerekli.');
const OUT = join(new URL('.', import.meta.url).pathname, '../../../.run/gui-evidence/portal');
mkdirSync(OUT, { recursive: true });
const only = process.argv.slice(2);
const shots = [];

const DESKTOP = { width: 1440, height: 900 };
const PHONE = { width: 390, height: 844 };

async function signIn(login, password = PASSWORD, size = DESKTOP) {
  const b = await launch(`${PORTAL}#/giris`, { ...size, args: ['--lang=tr-TR', '--accept-lang=tr-TR,tr'] });
  await b.waitFor(`!!document.querySelector('input[name=login]')`, 20000);
  await b.eval(`localStorage.setItem('kentos.imza.base', 'http://127.0.0.1:9'); true`);
  if (login === 'sistem') {
    await shot(b, '00-giris');
    await b.eval(`location.hash = '#/kayit'; true`);
    await sleep(1500);
    await shot(b, '00-kayit');
    await b.eval(`location.hash = '#/giris'; true`);
    await b.waitFor(`!!document.querySelector('input[name=login]')`, 20000);
  }
  await b.eval(`document.querySelector('input[name=login]').focus()`);
  await b.type(login);
  await b.eval(`document.querySelector('input[name=password]').focus()`);
  await b.type(password);
  await b.key('Enter');
  await b.waitFor(`!!document.querySelector('[data-slot=page]')`, 20000);
  await sleep(600);
  return b;
}

/** Opens `path` and waits for its page: the address taken and a page drawn. */
async function open(b, path) {
  await b.eval(`location.hash = ${JSON.stringify(`#${path}`)}; true`);
  await b.waitFor(`location.hash.split('?')[0] === ${JSON.stringify(`#${path.split('?')[0]}`)} && !!document.querySelector('[data-slot=page]')`, 20000);
  await sleep(1200);
}

async function shot(b, name) {
  if (only.length && !only.some((o) => name.includes(o))) return;
  shots.push(await b.shot(name, null, OUT));
}

/** Clicks the button (or tab, or link) whose words are `text`, then lets its window open. */
async function press(b, text) {
  const found = await b.eval(
    `(() => { const el = [...document.querySelectorAll('button,[role=tab],a')].find((e) => e.textContent.trim() === ${JSON.stringify(text)}); if (el) el.click(); return !!el; })()`,
  );
  if (!found) throw new Error(`“${text}” bulunamadı`);
  await sleep(700);
}

async function closeWindow(b) {
  await b.key('Escape');
  await sleep(300);
}

/** The API through the page's session: the ids the pictures need. */
const api = (b, path) => b.eval(`fetch(${JSON.stringify(path)}).then((r) => r.json())`);

// The platform administrator.
{
  const b = await signIn('sistem', ADMIN_PASSWORD);
  try {
    const tenants = await api(b, '/v1/platform/tenants');
    const municipality = tenants.find((t) => t.category === 'municipality');
    for (const [path, name] of [
      ['/sistem', '01-sistem-genel'],
      ['/sistem/kurumlar', '02-sistem-kurumlar'],
      [`/sistem/kurumlar/${municipality.id}`, '03-sistem-kurum'],
      ['/sistem/meslek-mensuplari', '04-sistem-meslek-mensuplari'],
      ['/sistem/hesaplar', '05-sistem-hesaplar'],
      ['/sistem/kayit', '06-sistem-denetim-kaydi'],
      ['/sistem/ayarlar', '07-sistem-ayarlar'],
    ]) {
      await open(b, path);
      await shot(b, name);
    }
    await open(b, '/sistem/kurumlar');
    await press(b, 'Yeni kurum');
    await shot(b, '08-sistem-yeni-kurum');
    await closeWindow(b);
    await open(b, '/sistem/meslek-mensuplari');
    await press(b, 'İncele');
    await shot(b, '09-sistem-kayit-inceleme');
    await closeWindow(b);
  } finally {
    b.close();
  }
}

// A municipality's owner.
{
  const b = await signIn('mehmet.kaya');
  try {
    const me = await api(b, '/v1/portal/me');
    const org = me.organizations.find((o) => o.category === 'municipality');
    const slug = org.tenantSlug;
    const list = await api(b, `/v1/tenants/${org.tenantId}/dossiers?limit=50`);
    const review = list.items.find((d) => d.status === 'in_review') ?? list.items[0];
    const schedules = await api(b, `/v1/tenants/${org.tenantId}/fees/schedules`);
    const draft = schedules.find((s) => s.state === 'draft') ?? schedules[0];
    const projects = await api(b, `/v1/me/catalog?view=organization&tenant=${org.tenantId}&limit=10`);
    const project = projects.projects?.[0];
    const pages = [
      [`/kurum/${slug}`, '10-belediye-genel'],
      [`/kurum/${slug}/basvurular`, '11-belediye-basvurular'],
      [`/kurum/${slug}/aktarimlar`, '12-belediye-aktarimlar'],
      [`/kurum/${slug}/aktarimlar/yeni`, '13-belediye-yeni-aktarim'],
      [`/kurum/${slug}/dosya/${review.id}`, '14-belediye-dosya'],
      [`/kurum/${slug}/dosya/${review.id}?sekme=harc`, '15-belediye-dosya-harc'],
      [`/kurum/${slug}/dosya/${review.id}?sekme=gecmis`, '16-belediye-dosya-gecmis'],
      [`/kurum/${slug}/meslek-mensuplari`, '17-belediye-meslek-mensuplari'],
      [`/kurum/${slug}/istatistik`, '18-belediye-istatistik'],
      [`/kurum/${slug}/harclar`, '19-belediye-harclar'],
      [`/kurum/${slug}/harclar/${draft.id}`, '20-belediye-tarife'],
      [`/kurum/${slug}/uyeler`, '21-belediye-uyeler'],
      [`/kurum/${slug}/ayarlar`, '22-belediye-ayarlar'],
      [`/kurum/${slug}/projeler`, '23-belediye-projeler'],
      ['/bildirimler', '24-bildirimler'],
      ['/hesabim', '25-hesabim'],
      ['/hesabim?bolum=anahtarlar', '26-hesabim-anahtarlar'],
      ['/hesabim?bolum=e-imza', '27-hesabim-e-imza'],
    ];
    if (project) pages.push([`/proje/${project.tenantId}/${project.id}`, '28-proje']);
    for (const [path, name] of pages) {
      await open(b, path);
      await shot(b, name);
    }
    await open(b, `/kurum/${slug}/dosya/${review.id}`);
    await press(b, 'Düzeltme iste');
    await shot(b, '29-belediye-duzeltme-iste');
    await closeWindow(b);
    await open(b, `/kurum/${slug}/harclar/${draft.id}`);
    await press(b, 'Kalem ekle');
    await shot(b, '30-belediye-tarife-kalem');
    await closeWindow(b);
    await open(b, `/kurum/${slug}/istatistik`);
    await b.eval(`document.querySelector('[aria-label=Başlangıç]').click(); true`);
    await sleep(500);
    await shot(b, '31-belediye-tarih-secici');
    await closeWindow(b);
    await open(b, `/kurum/${slug}`);
    await b.key('k', { ctrl: true });
    await sleep(500);
    await shot(b, '32-komut-paleti');
    await closeWindow(b);
    // The dark theme, chosen as a person would.
    await b.eval(`document.querySelector('[aria-label="Koyu tema"]').click(); true`);
    for (const [path, name] of [
      [`/kurum/${slug}`, '33-karanlik-genel'],
      [`/kurum/${slug}/dosya/${review.id}`, '34-karanlik-dosya'],
      [`/kurum/${slug}/istatistik`, '35-karanlik-istatistik'],
    ]) {
      await open(b, path);
      await shot(b, name);
    }
    await b.eval(`document.querySelector('[aria-label="Açık tema"]').click(); true`);
  } finally {
    b.close();
  }
}

// An architect, who also owns an office; on a desktop, then on a phone.
for (const [size, prefix] of [
  [DESKTOP, ''],
  [PHONE, 'telefon-'],
]) {
  const b = await signIn('ayse.yilmaz', PASSWORD, size);
  try {
    const me = await api(b, '/v1/portal/me');
    const list = await api(b, '/v1/me/dossiers?limit=50');
    const changes = list.items.find((d) => d.status === 'changes_requested') ?? list.items[0];
    const office = me.organizations.find((o) => o.category === 'office');
    const pages = [
      ['/mesleki', '40-mesleki-genel'],
      ['/mesleki/basvurular', '41-mesleki-basvurular'],
      ['/mesleki/basvurular/yeni', '42-mesleki-yeni-basvuru'],
      ['/mesleki/isler', '43-mesleki-isler'],
      [`/mesleki/dosya/${changes.id}`, '44-mesleki-dosya'],
      [`/mesleki/dosya/${changes.id}?sekme=yazisma`, '45-mesleki-dosya-yazisma'],
      ['/mesleki/projeler', '46-mesleki-projeler'],
      ['/mesleki/profil', '47-mesleki-profil'],
    ];
    if (office) pages.push([`/kurum/${office.tenantSlug}`, '48-buro-genel'], [`/kurum/${office.tenantSlug}/basvurular`, '49-buro-basvurular']);
    for (const [path, name] of pages) {
      await open(b, path);
      await shot(b, `${prefix}${name}`);
    }
    if (size === PHONE) {
      await open(b, '/mesleki');
      await b.eval(`document.querySelector('[data-slot=sidebar-trigger]').click(); true`);
      await sleep(600);
      await shot(b, 'telefon-50-menu');
    }
  } finally {
    b.close();
  }
}

// A professional waiting for the chamber check.
{
  const b = await signIn('elif.sahin');
  try {
    await open(b, '/mesleki');
    await shot(b, '51-dogrulama-bekleyen');
    await open(b, '/mesleki/basvurular/yeni');
    await shot(b, '52-dogrulama-bekleyen-basvuru');
  } finally {
    b.close();
  }
}

for (const s of shots) console.log(s);
console.log(`${shots.length} görüntü`);
