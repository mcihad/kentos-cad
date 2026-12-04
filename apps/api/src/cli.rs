//! Administration commands of `kentosd` (run as the owner role). Passwords
//! are read from standard input or a named environment variable, never from
//! the command line, where other users of the machine could see them.

use std::io::BufRead;
use std::time::Duration;

use kentos_application::admin;
use kentos_contracts::TenantRole;
use kentos_postgres::setup::{self, DEFAULT_DATABASE};
use kentos_postgres::{Db, env, migrate};

use crate::config::Config;

mod extension_catalog;

/// Words and `--flag value` / `--switch` options.
pub struct Args {
    pub words: Vec<String>,
    options: Vec<(String, Option<String>)>,
}

const SWITCHES: [&str; 2] = ["--seat", "--password-stdin"];

impl Args {
    pub fn parse(raw: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut words = Vec::new();
        let mut options = Vec::new();
        let mut raw = raw.peekable();
        while let Some(a) = raw.next() {
            // A bare `--` separates arguments, it is none itself: `pnpm kentosd -- migrate` passes it through.
            if a == "--" {
                continue;
            }
            if let Some(name) = a.strip_prefix("--") {
                if SWITCHES.contains(&a.as_str()) {
                    options.push((name.to_string(), None));
                } else {
                    let value = raw
                        .next()
                        .ok_or_else(|| format!("{a} bir değer bekliyor"))?;
                    options.push((name.to_string(), Some(value)));
                }
            } else {
                words.push(a);
            }
        }
        Ok(Self { words, options })
    }

    pub fn value(&self, name: &str) -> Option<&str> {
        self.options
            .iter()
            .find(|(n, _)| n == name)
            .and_then(|(_, v)| v.as_deref())
    }

    fn required(&self, name: &str) -> Result<&str, String> {
        self.value(name).ok_or_else(|| format!("--{name} gerekli"))
    }

    fn switch(&self, name: &str) -> bool {
        self.options.iter().any(|(n, v)| n == name && v.is_none())
    }
}

fn password(args: &Args) -> Result<String, String> {
    if let Some(var) = args.value("password-env") {
        return std::env::var(var).map_err(|_| format!("{var} ortam değişkeni tanımlı değil"));
    }
    if args.switch("password-stdin") {
        let mut line = String::new();
        std::io::stdin()
            .lock()
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        return Ok(line.trim_end_matches(['\r', '\n']).to_string());
    }
    Err("Parola --password-stdin ya da --password-env DEĞİŞKEN ile verilir (komut satırında görünmesin diye).".into())
}

fn on_off(name: &str, value: &str) -> Result<bool, String> {
    match value {
        "on" | "acik" | "açık" => Ok(true),
        "off" | "kapali" | "kapalı" => Ok(false),
        _ => Err(format!("--{name} on ya da off olmalı: {value}")),
    }
}

fn role(text: &str) -> Result<TenantRole, String> {
    kentos_application::tenancy::role_from_db(text).ok_or_else(|| {
        format!("Rol geçersiz: {text} (owner, admin, project_manager, editor, viewer)")
    })
}

async fn owner_pool(config: &Config) -> Result<sqlx::PgPool, String> {
    let url = config
        .owner_url
        .as_deref()
        .ok_or("KENTOS_DATABASE_OWNER_URL yok: önce `kentosd db-setup` çalıştırın.")?;
    Ok(Db::connect(url, 2, Duration::from_secs(10))
        .await
        .map_err(|e| format!("Veritabanına bağlanılamadı: {e}"))?
        .pool)
}

pub async fn run(config: &Config, args: &Args) -> Result<(), String> {
    let words: Vec<&str> = args.words.iter().map(String::as_str).collect();
    let fail = |e: kentos_application::AppError| e.to_string();
    match words.as_slice() {
        ["db-setup"] => {
            let admin_url = args
                .value("admin-url")
                .map(str::to_string)
                .or_else(|| std::env::var("KENTOS_ADMIN_URL").ok())
                .unwrap_or_else(|| "postgres://postgres:postgres@127.0.0.1:5432/postgres".into());
            let database = args.value("database").unwrap_or(DEFAULT_DATABASE);
            let report = setup::setup(&admin_url, database, &config.vars).await?;
            let mut vars = config.vars.clone();
            vars.extend(report.vars);
            env::write_file(
                &config.env_file,
                &vars,
                "KentOS yerel ayarları (kentosd db-setup yazar). Depoya girmez; parolalar içerir.",
            )
            .map_err(|e| format!("{} yazılamadı: {e}", config.env_file.display()))?;
            for r in &report.created_roles {
                println!("rol açıldı: {r}");
            }
            println!(
                "veritabanı {}: {database}",
                if report.created_database {
                    "açıldı"
                } else {
                    "hazır"
                }
            );
            println!("bağlantı bilgileri: {}", config.env_file.display());
        }
        ["migrate"] => {
            let pool = owner_pool(config).await?;
            migrate(&pool)
                .await
                .map_err(|e| format!("Migration uygulanamadı: {e}"))?;
            println!(
                "şema güncel ({} migration)",
                kentos_postgres::MIGRATOR.iter().count()
            );
            // The objects' geometry made by older rules is made anew (docs/adr/9407 decision 31).
            let done = kentos_application::projections::rebuild(&pool)
                .await
                .map_err(fail)?;
            if done.projects > 0 {
                println!(
                    "{} projede {} nesnenin izdüşümü yeniden kuruldu",
                    done.projects, done.features
                );
            }
        }
        ["tenant", "add"] => {
            let seats: i32 = args
                .required("seats")?
                .parse()
                .map_err(|_| "--seats bir sayı olmalı")?;
            let id = admin::create_tenant(
                &owner_pool(config).await?,
                args.required("slug")?,
                args.required("name")?,
                seats,
            )
            .await
            .map_err(fail)?;
            println!("kurum açıldı: {id}");
        }
        ["tenant", "list"] => {
            for t in admin::list_tenants(&owner_pool(config).await?)
                .await
                .map_err(fail)?
            {
                let kind = if t.kind == "personal" {
                    "kişisel"
                } else {
                    "kurum"
                };
                let admins = if t.kind == "personal" {
                    "-"
                } else if t.admins_access_all_projects {
                    "yöneticiler tüm projelerde"
                } else {
                    "yöneticiler yalnız paylaşılanlarda"
                };
                let download = if t.viewer_download {
                    "görüntüleyici indirir"
                } else {
                    "görüntüleyici indiremez"
                };
                let guests = if t.kind == "personal" {
                    "-"
                } else if t.allow_guests {
                    "misafir alır"
                } else {
                    "misafir almaz"
                };
                println!(
                    "{}\t{}\t{kind}\t{}/{} koltuk\t{} üye\t{admins}\t{download}\t{guests}",
                    t.slug, t.name, t.seats_used, t.seat_limit, t.members
                );
            }
        }
        ["tenant", "policy"] => {
            let pool = owner_pool(config).await?;
            let slug = args.required("slug")?;
            let admins = args
                .value("admins-access-all")
                .map(|v| on_off("admins-access-all", v))
                .transpose()?;
            let download = args
                .value("viewer-download")
                .map(|v| on_off("viewer-download", v))
                .transpose()?;
            let guests = args
                .value("guests")
                .map(|v| on_off("guests", v))
                .transpose()?;
            if admins.is_some() || download.is_some() || guests.is_none() {
                admin::set_tenant_policy(&pool, slug, admins, download)
                    .await
                    .map_err(fail)?;
            }
            if let Some(allow) = guests {
                admin::set_tenant_guests(&pool, slug, allow)
                    .await
                    .map_err(fail)?;
            }
            println!("kurum politikası kaydedildi");
        }
        ["user", "add"] => {
            let pool = owner_pool(config).await?;
            let id = admin::create_local_user(
                &pool,
                args.required("login")?,
                args.required("name")?,
                args.value("email"),
                &password(args)?,
            )
            .await
            .map_err(fail)?;
            println!("hesap açıldı: {id}");
        }
        ["user", "password"] => {
            admin::set_password(
                &owner_pool(config).await?,
                args.required("login")?,
                &password(args)?,
            )
            .await
            .map_err(fail)?;
            println!("parola değişti; hesabın açık oturumları kapatıldı");
        }
        ["platform-admin", verb @ ("add" | "remove")] => {
            let on = *verb == "add";
            let user =
                admin::set_platform_admin(&owner_pool(config).await?, args.required("user")?, on)
                    .await
                    .map_err(fail)?;
            println!(
                "{user}: {}",
                if on {
                    "sistem yöneticisi"
                } else {
                    "artık sistem yöneticisi değil"
                }
            );
        }
        ["platform-admin", "list"] => {
            for (login, name) in admin::platform_admins(&owner_pool(config).await?)
                .await
                .map_err(fail)?
            {
                println!("{login}\t{name}");
            }
        }
        ["member", "add"] => {
            let pool = owner_pool(config).await?;
            admin::set_membership(
                &pool,
                args.required("tenant")?,
                args.required("user")?,
                role(args.required("role")?)?,
                args.switch("seat"),
            )
            .await
            .map_err(fail)?;
            println!("üyelik kaydedildi");
        }
        ["member", "list"] => {
            for m in admin::list_members(&owner_pool(config).await?, args.required("tenant")?)
                .await
                .map_err(fail)?
            {
                println!(
                    "{}\t{}\t{:?}\t{}\t{}",
                    m.login.as_deref().unwrap_or("(OpenID)"),
                    m.name,
                    m.role,
                    if m.seat { "koltuk" } else { "koltuksuz" },
                    m.status
                );
            }
        }
        ["project", "deleted"] => {
            for p in admin::deleted_projects(&owner_pool(config).await?, args.required("tenant")?)
                .await
                .map_err(fail)?
            {
                let text = |t: time::OffsetDateTime| {
                    t.format(&time::format_description::well_known::Rfc3339)
                        .unwrap_or_default()
                };
                // When the trash's retention removes it for good; "-" for one deleted before it existed.
                let purge = p.purge_after.map(text).unwrap_or_else(|| "-".into());
                println!(
                    "{}\t{}\t{}\t{}\t{purge}",
                    p.id,
                    p.name,
                    text(p.deleted_at),
                    p.deleted_by
                );
            }
        }
        ["project", "restore"] => {
            let project = uuid::Uuid::parse_str(args.required("project")?)
                .map_err(|_| "--project bir proje kimliği (UUID) olmalı".to_string())?;
            let name = admin::restore_project(
                &owner_pool(config).await?,
                args.required("tenant")?,
                project,
            )
            .await
            .map_err(fail)?;
            println!("“{name}” geri getirildi; listelerde görünür ve açılır");
        }
        ["jobs"] => {
            let metrics = kentos_application::job_upkeep::metrics(&owner_pool(config).await?)
                .await
                .map_err(fail)?;
            print!("{}", jobs_report(&metrics));
        }
        ["backup"] if args.value("into").is_some() => {
            let url = config
                .owner_url
                .as_deref()
                .ok_or("KENTOS_DATABASE_OWNER_URL yok: önce `kentosd db-setup` çalıştırın.")?;
            let root = std::path::PathBuf::from(args.required("into")?);
            let keep = match args.value("keep") {
                None => 7,
                Some(k) => k
                    .trim()
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=1000).contains(n))
                    .ok_or_else(|| format!("--keep 1 ile 1000 arasında bir sayı olmalı: {k}"))?,
            };
            let blobs = config.blobs()?;
            let r = kentos_application::backup::take_into(url, &blobs, &root, keep).await?;
            println!(
                "yedek alındı: {} ({}, göç {}, {} nesne: {} bağlandı, {} kopyalandı; döküm {} bayt)",
                root.join(&r.name).display(),
                r.manifest.taken,
                r.manifest.migration,
                r.manifest.objects.len(),
                r.carried.linked,
                r.carried.copied,
                r.manifest.dump_size
            );
            for gone in &r.removed {
                println!("eski yedek silindi: {gone}");
            }
        }
        ["backup", "list"] => {
            let root = std::path::PathBuf::from(args.required("into")?);
            let found = kentos_application::backup::found_in(&root)?;
            if found.is_empty() {
                println!("{} altında yedek yok", root.display());
            }
            for f in &found {
                match &f.manifest {
                    Some(m) => println!(
                        "{}\ttam\t{}\tgöç {}\t{} nesne\tdöküm {} bayt",
                        f.name,
                        m.taken,
                        m.migration,
                        m.objects.len(),
                        m.dump_size
                    ),
                    None => println!("{}\tyarım\tkaydı yok: başarısız ya da sürüyor", f.name),
                }
            }
        }
        ["backup"] => {
            let url = config
                .owner_url
                .as_deref()
                .ok_or("KENTOS_DATABASE_OWNER_URL yok: önce `kentosd db-setup` çalıştırın.")?;
            let dir = std::path::PathBuf::from(args.required("dir")?);
            let blobs = config.blobs()?;
            let m = kentos_application::backup::take(url, &blobs, &dir).await?;
            println!(
                "yedek alındı: {} ({}, göç {}, {} nesne, döküm {} bayt)",
                dir.display(),
                m.taken,
                m.migration,
                m.objects.len(),
                m.dump_size
            );
            println!(
                "geri yüklenen sunucuyu `kentosd backup check` ile denetleyin; denenmemiş yedek yedek değildir"
            );
        }
        ["backup", "check"] => {
            let checked = match args.value("dir") {
                Some(dir) => kentos_application::backup::check_folder(std::path::Path::new(dir))?,
                None => {
                    let blobs = config.blobs()?;
                    kentos_application::backup::check(&owner_pool(config).await?, &blobs).await?
                }
            };
            print!("{}", backup_report(&checked));
            if !checked.sound() {
                return Err("Denetim geçmedi: eksik ya da farklı nesne var.".into());
            }
        }
        ["audit-env", "prepare"] => {
            let (extension, version) = crate::audit_env::release_of(args.required("release")?)?;
            let path = args.required("package")?;
            let bytes = std::fs::read(path).map_err(|e| format!("{path} okunamadı: {e}"))?;
            let digest = args.value("digest").map(str::to_owned);
            let settings = config.audit_envs.clone();
            let p = tokio::task::spawn_blocking(move || {
                crate::audit_env::prepare_release(
                    &settings,
                    &extension,
                    &version,
                    digest.as_deref(),
                    &bytes,
                )
            })
            .await
            .map_err(|e| format!("Ortam hazırlanırken iş durdu: {e}"))??;
            println!(
                "{} {}: {} ({}, {} paket, {:.1} sn)",
                p.release,
                if p.made {
                    "hazırlandı"
                } else {
                    "zaten hazır"
                },
                p.python.display(),
                p.digest,
                p.packages.len(),
                p.took.as_secs_f64()
            );
        }
        ["audit-env", "remove"] => {
            let (extension, version) = crate::audit_env::release_of(args.required("release")?)?;
            let gone = crate::audit_env::remove_release(&config.audit_envs, &extension, &version)?;
            println!("{extension}@{version}: {gone} ortam silindi, eşlemeden çıkarıldı");
        }
        ["audit-env", "list"] => {
            for (release, python, there) in crate::audit_env::listing(&config.audit_envs)? {
                println!(
                    "{release}\t{python}\t{}",
                    if there { "hazır" } else { "yorumlayıcı yok" }
                );
            }
        }
        ["extension-catalog", command] => extension_catalog::run(config, args, command).await?,
        ["dev-seed"] => dev_seed(config).await?,
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

/// A backup check as lines (docs/adr/0650): the counts, then each missing, changed and unnamed object by its key.
fn backup_report(c: &kentos_application::backup::Checked) -> String {
    let mut out = format!(
        "sağlam\t{}\neksik\t{}\nfarklı\t{}\nadlanmamış\t{}\n",
        c.sound,
        c.missing.len(),
        c.wrong.len(),
        c.unnamed.len()
    );
    if let Some(dump) = c.dump {
        out.push_str(if dump {
            "döküm\tsağlam\n"
        } else {
            "döküm\tfarklı\n"
        });
    }
    for n in &c.missing {
        out.push_str(&format!("eksik\t{}\t{}\n", n.table, n.key));
    }
    for n in &c.wrong {
        out.push_str(&format!("farklı\t{}\t{}\n", n.table, n.key));
    }
    for k in &c.unnamed {
        out.push_str(&format!("adlanmamış\t{k}\n"));
    }
    out
}

/// The queue's numbers as lines of `name<TAB>value` (docs/adr/0547): no job's content, only counts and ids of
/// organisations.
pub fn jobs_report(m: &kentos_application::job_upkeep::JobMetrics) -> String {
    let oldest = m
        .oldest_queued_seconds
        .map_or_else(|| "-".to_owned(), |s| format!("{:.0}", s.max(0.0)));
    let mut out = format!(
        "sırada\t{}\nçalışan\t{}\nson_24_saatte_düşen\t{}\nson_24_saatte_biten\t{}\nson_24_saatte_durdurulan\t{}\nen_eski_bekleyen_saniye\t{oldest}\n",
        m.queued, m.running, m.failed_24h, m.succeeded_24h, m.cancelled_24h
    );
    for (tenant, queued, running) in &m.tenants {
        out.push_str(&format!("kurum\t{tenant}\t{queued}\t{running}\n"));
    }
    // The result cache's gain (docs/adr/0744 §1): kind, built, taken, the averages, the bytes taken, the time saved.
    let seconds = |s: Option<f64>| s.map_or_else(|| "-".to_owned(), |s| format!("{s:.2}"));
    for c in &m.cache {
        out.push_str(&format!(
            "önbellek\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            c.kind,
            c.built,
            c.taken,
            seconds(c.built_seconds),
            seconds(c.taken_seconds),
            c.taken_bytes,
            seconds(c.saved_seconds())
        ));
    }
    out
}

/// Development data: tenant `ornek-buro` with three accounts: a project
/// manager and an editor (two-editor tests) and an admin (who may delete
/// projects). Their shared password is random and kept in `.env.local`
/// (`KENTOS_DEV_PASSWORD`). Safe to run again.
async fn dev_seed(config: &Config) -> Result<(), String> {
    let pool = owner_pool(config).await?;
    let tenants = admin::list_tenants(&pool)
        .await
        .map_err(|e| e.to_string())?;
    if !tenants.iter().any(|t| t.slug == "ornek-buro") {
        admin::create_tenant(&pool, "ornek-buro", "Örnek Harita Bürosu", 5)
            .await
            .map_err(|e| e.to_string())?;
    }
    let mut vars = config.vars.clone();
    let password = vars
        .get("KENTOS_DEV_PASSWORD")
        .cloned()
        .unwrap_or_else(|| format!("dev-{}", &setup::random_secret()[..20]));
    for (login, name, role) in [
        ("ayse", "Ayşe Yılmaz", TenantRole::ProjectManager),
        ("mehmet", "Mehmet Demir", TenantRole::Editor),
        ("zeynep", "Zeynep Kaya", TenantRole::Admin),
    ] {
        match admin::create_local_user(&pool, login, name, None, &password).await {
            Ok(_) => {}
            Err(kentos_application::AppError::Invalid { message: m, .. })
                if m.contains("zaten") =>
            {
                admin::set_password(&pool, login, &password)
                    .await
                    .map_err(|e| e.to_string())?;
            }
            Err(e) => return Err(e.to_string()),
        }
        admin::set_membership(&pool, "ornek-buro", login, role, true)
            .await
            .map_err(|e| e.to_string())?;
    }
    vars.insert("KENTOS_DEV_PASSWORD".into(), password);
    env::write_file(
        &config.env_file,
        &vars,
        "KentOS yerel ayarları (kentosd db-setup yazar). Depoya girmez; parolalar içerir.",
    )
    .map_err(|e| format!("{} yazılamadı: {e}", config.env_file.display()))?;
    println!(
        "kurum: ornek-buro; hesaplar: ayse (proje yöneticisi), mehmet (editör), zeynep (yönetici)"
    );
    println!(
        "parola: {} içinde KENTOS_DEV_PASSWORD",
        config.env_file.display()
    );
    Ok(())
}

pub const USAGE: &str = "kullanım:
  kentosd [serve]                             API'yi başlatır
  kentosd db-setup [--admin-url URL] [--database AD]
  kentosd migrate
  kentosd tenant add --slug KISA --name AD --seats N
  kentosd tenant list                         kurumlar ve kişisel alanlar, koltuklar, politikalar
  kentosd tenant policy --slug KISA [--admins-access-all on|off] [--viewer-download on|off] [--guests on|off]
  kentosd user add --login GİRİŞ --name AD [--email E] (--password-stdin | --password-env DEĞİŞKEN)
  kentosd user password --login GİRİŞ (--password-stdin | --password-env DEĞİŞKEN)
  kentosd member add --tenant KISA --user GİRİŞ|KİMLİK --role owner|admin|project_manager|editor|viewer [--seat]
  kentosd member list --tenant KISA
  kentosd platform-admin add|remove --user GİRİŞ|KİMLİK   portalın sistem yöneticisi (kurumların ve hesapların yönetimi)
  kentosd platform-admin list
  kentosd project deleted --tenant KISA       çöp kutusundakiler: kimlik, ad, silinme zamanı, silen, kalıcı silinme
  kentosd project restore --tenant KISA --project KİMLİK
  kentosd jobs                                sunucu işlerinin sayıları: sırada, çalışan, son 24 saatte düşen, en eski bekleyen
  kentosd worker                              yalnız sunucu işi işçileri (KENTOS_WORKERS)
  kentosd backup --dir KLASÖR                 veritabanının dökümü ve başvurduğu nesneler tek anda, yedek.json ile
  kentosd backup --into KÖK [--keep 7]        KÖK altında yeni bir yedek (değişmeyen nesneler öncekinden bağlanır), eskileri döndürür
  kentosd backup list --into KÖK              KÖK altındaki yedekler: tam ya da yarım, ne zaman, kaç nesne
  kentosd backup check [--dir KLASÖR]         yedeğin klasörünü ya da çalışan sunucunun nesnelerini SHA-256'yla denetler
  kentosd audit-env prepare --release KİMLİK@SÜRÜM --package PAKET.kek [--digest sha256:…]
                                              bulut denetimi için sürümün Python ortamı, kilidin tekerlekleriyle
  kentosd audit-env remove --release KİMLİK@SÜRÜM   sürümün ortamı ve eşlemedeki yeri
  kentosd audit-env list                      hazırlanmış ortamların yorumlayıcıları
  kentosd extension-catalog grant --catalog every|public|tenant:KISA --user GİRİŞ|KİMLİK
                                              --role publisher|reviewer|catalogAdmin|scanner   eklenti kataloğunda rol
  kentosd extension-catalog revoke --catalog every|public|tenant:KISA --user GİRİŞ|KİMLİK --role ROL
  kentosd extension-catalog publisher --publisher KİMLİK [--name AD] [--user GİRİŞ|KİMLİK [--member on|off]]
                                              yayımcıyı açar ya da adlandırır; hesabı üye yapar ya da çıkarır
  kentosd extension-catalog trust --catalog public|tenant:KISA --publisher KİMLİK [--trusted on|off]
  kentosd extension-catalog list              katalog rolleri, yayımcılar ve üyeleri, güvenilen yayımcılar
  kentosd dev-seed                            geliştirme kurumu ve üç hesap (ayse, mehmet, zeynep)";

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Args {
        Args::parse(list.iter().map(|s| s.to_string())).unwrap()
    }

    #[test]
    fn a_bare_double_dash_is_not_a_command_or_an_option() {
        let a = args(&["--", "migrate"]);
        assert_eq!(a.words, ["migrate"]);
        let a = args(&["project", "--", "restore", "--tenant", "buro", "--seat"]);
        assert_eq!(a.words, ["project", "restore"]);
        assert_eq!((a.value("tenant"), a.switch("seat")), (Some("buro"), true));
        assert!(Args::parse(["--tenant".to_string()].into_iter()).is_err());
    }

    #[test]
    fn the_jobs_report_has_counts_and_ids_only() {
        use kentos_application::job_upkeep::{CacheGain, JobMetrics};
        let tenant = uuid::Uuid::nil();
        let report = jobs_report(&JobMetrics {
            queued: 3,
            running: 1,
            failed_24h: 2,
            succeeded_24h: 9,
            cancelled_24h: 0,
            oldest_queued_seconds: Some(41.6),
            tenants: vec![(tenant, 3, 1)],
            cache: vec![CacheGain {
                kind: "project.export".into(),
                built: 2,
                taken: 5,
                built_seconds: Some(4.5),
                taken_seconds: Some(0.25),
                taken_bytes: 5_000_000,
            }],
        });
        assert_eq!(
            report,
            format!(
                "sırada\t3\nçalışan\t1\nson_24_saatte_düşen\t2\nson_24_saatte_biten\t9\nson_24_saatte_durdurulan\t0\nen_eski_bekleyen_saniye\t42\nkurum\t{tenant}\t3\t1\nönbellek\tproject.export\t2\t5\t4.50\t0.25\t5000000\t21.25\n"
            )
        );
        let empty = jobs_report(&JobMetrics {
            queued: 0,
            running: 0,
            failed_24h: 0,
            succeeded_24h: 0,
            cancelled_24h: 0,
            oldest_queued_seconds: None,
            tenants: vec![],
            cache: vec![],
        });
        assert!(empty.contains("en_eski_bekleyen_saniye\t-\n"));
    }
}
