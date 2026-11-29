//! Crash reports, retries and the bisection of the extensions (registry.rs's Registry).

use super::*;

impl Registry {
    /// An activation or a run crashed. At [`CRASHES_TO_FAIL`] in a row the extension stops for good, with the reason;
    /// a report of a lease no longer running is ignored.
    pub fn report_crash(&mut self, lease: &ExtensionLease, reason: &str) -> Result<Crash, Problem> {
        if !self.is_current(lease) {
            return Ok(Crash::Ignored);
        }
        let owner = lease.extension.clone();
        let reason = reason.to_owned();
        let reason_now = reason.clone();
        let (count, failed) = self.change(move |file| {
            let Some(entry) = file.extensions.get_mut(&owner) else {
                return Ok((0, false));
            };
            entry.crashes += 1;
            let count = entry.crashes;
            let failed = count >= CRASHES_TO_FAIL;
            if failed {
                entry.failure = Some(Failure::Crashed {
                    reason: format!("Art arda {count} kez çöktü; son neden: {reason}."),
                });
            }
            Ok((count, failed))
        })?;
        let id = lease.extension.clone();
        self.log(
            &id,
            Record::error("crashed", format!("Çöktü ({count}. kez art arda)."))
                .part("çalışma")
                .detail(reason_now),
        );
        if failed {
            self.stop(&id);
            self.log(
                &id,
                Record::error(
                    "failed",
                    format!(
                        "Art arda {count} kez çöktüğü için durduruldu; açılışta denenmeyecek. Yayımcısına bildirin, \
                         sonra Yeniden dene."
                    ),
                )
                .part("bekçi"),
            );
            Ok(Crash::Failed)
        } else {
            Ok(Crash::Counted(count))
        }
    }

    /// An activation or a run went well: the crash count starts again.
    pub fn report_healthy(&mut self, lease: &ExtensionLease) -> Result<(), Problem> {
        if !self.is_current(lease)
            || self
                .file
                .extensions
                .get(&lease.extension)
                .is_none_or(|e| e.crashes == 0)
        {
            return Ok(());
        }
        let owner = lease.extension.clone();
        self.change(move |file| {
            if let Some(entry) = file.extensions.get_mut(&owner) {
                entry.crashes = 0;
            }
            Ok(())
        })
    }

    /// Records a run's measures (the Python process's memory and count, ADIM 19).
    pub fn record_metrics(
        &mut self,
        lease: &ExtensionLease,
        memory_bytes: u64,
        processes: u32,
    ) -> Result<(), Problem> {
        if !self.is_current(lease) {
            return Ok(());
        }
        let owner = lease.extension.clone();
        self.change(move |file| {
            if let Some(entry) = file.extensions.get_mut(&owner) {
                let mut metrics = entry.metrics.unwrap_or_default();
                metrics.memory_bytes = memory_bytes;
                metrics.processes = processes;
                entry.metrics = Some(metrics);
            }
            Ok(())
        })
    }

    /// The user retries a failed extension: the error and the count are cleared and it starts once more.
    pub fn retry(&mut self, id: &str) -> Result<Option<Activation>, Problem> {
        let owner = id.to_owned();
        let found = self.change(move |file| {
            Ok(file.extensions.get_mut(&owner).map(|entry| {
                entry.failure = None;
                entry.crashes = 0;
            }))
        })?;
        if found.is_none() {
            return Err(not_installed(id));
        }
        self.log(id, Record::info("retried", "Kullanıcı yeniden denedi."));
        match self.state(id) {
            Some(State::Ready) if !self.options.safe_mode => Ok(Some(self.activate(id)?)),
            _ => Ok(None),
        }
    }

    /// The bisection going on, if one.
    pub fn bisection(&self) -> Option<&Bisection> {
        self.bisect.as_ref()
    }

    /// Starts finding the extension behind a problem the user sees: the running extensions are the suspects; the
    /// first round runs none of them. The user's choices stay as they are: a round only holds extensions off
    /// ([`State::Held`]), the end brings every one back.
    pub fn start_bisection(&mut self) -> Result<Finding, Problem> {
        let suspects: Vec<String> = self
            .order()
            .into_iter()
            .filter(|id| self.leases.contains_key(id))
            .collect();
        if suspects.is_empty() {
            return Err(problem(
                "bisect_nothing",
                "Çalışan eklenti yok: aranacak bir eklenti de yok.",
            ));
        }
        let b = Bisection::new(suspects.clone());
        self.save_bisection(Some(&b))?;
        self.journal.write(
            Record::info(
                "bisect_started",
                format!(
                    "Sorunlu eklentiyi bulma başladı: {} eklenti ({}), en çok {} tur.",
                    suspects.len(),
                    suspects.join(", "),
                    Bisection::most_rounds(suspects.len())
                ),
            )
            .part("sorun bulma"),
        );
        let finding = b.finding();
        self.bisect = Some(b);
        self.apply_round();
        Ok(finding)
    }

    /// The user's answer for the round: whether the problem was still there. The next round runs, or the extension is
    /// named (in its log, as an error), or the problem is no extension's; at the end every extension is back.
    pub fn answer_bisection(&mut self, problem_seen: bool) -> Result<Finding, Problem> {
        let Some(mut b) = self.bisect.clone() else {
            return Err(problem("bisect_none", "Süren bir sorun bulma yok."));
        };
        b.answer(problem_seen);
        let finding = b.finding();
        let rounds = b.rounds();
        match &finding {
            Finding::Testing(_) => {
                self.save_bisection(Some(&b))?;
                self.bisect = Some(b);
                self.apply_round();
            }
            Finding::Found(id) => {
                self.finish_bisection()?;
                self.log(
                    id,
                    Record::error(
                        "bisect_found",
                        format!(
                            "Sorunlu eklentiyi bulma bu eklentiyi gösterdi ({rounds} turda): sorun yalnız o açıkken \
                             görüldü. Devre dışı bırakın ya da güncelleyin; sürerse yayımcısına bildirin."
                        ),
                    )
                    .part("sorun bulma"),
                );
            }
            Finding::NotAnExtension => {
                self.finish_bisection()?;
                self.journal.write(
                    Record::info(
                        "bisect_not_extension",
                        "Sorun hiçbir eklenti açık değilken de görüldü: eklentilerden değil.",
                    )
                    .part("sorun bulma"),
                );
            }
        }
        Ok(finding)
    }

    /// The user leaves the bisection: every extension back as it was.
    pub fn stop_bisection(&mut self) -> Result<(), Problem> {
        if self.bisect.is_none() {
            return Ok(());
        }
        self.finish_bisection()?;
        self.journal.write(
            Record::info(
                "bisect_stopped",
                "Sorunlu eklentiyi bulma bırakıldı; eklentiler eskisi gibi.",
            )
            .part("sorun bulma"),
        );
        Ok(())
    }

    pub(super) fn finish_bisection(&mut self) -> Result<(), Problem> {
        self.save_bisection(None)?;
        self.bisect = None;
        self.apply_round();
        Ok(())
    }

    /// Runs what the round runs: the held extensions' leases go, the others that are ready start in order (every
    /// enabled one when no bisection goes on).
    pub(super) fn apply_round(&mut self) {
        let held: Vec<ExtensionLease> = self
            .leases
            .iter()
            .filter(|(id, _)| self.state_of_entry(id) == Some(State::Held))
            .map(|(_, lease)| lease.clone())
            .collect();
        for lease in held {
            self.revoke_lease(&lease);
        }
        if self.options.safe_mode {
            return;
        }
        for id in self.order() {
            if self.state(&id) == Some(State::Ready) {
                let _ = self.activate(&id);
            }
        }
    }

    /// The state an extension would have without its lease: what a round decides by.
    pub(super) fn state_of_entry(&self, id: &str) -> Option<State> {
        let entry = self.file.extensions.get(id)?;
        if !entry.enabled {
            return Some(State::Disabled);
        }
        self.bisect
            .as_ref()
            .is_some_and(|b| !b.testing().iter().any(|t| t == id))
            .then_some(State::Held)
    }

    pub(super) fn save_bisection(&self, b: Option<&Bisection>) -> Result<(), Problem> {
        let path = self.layout.bisect();
        match b {
            Some(b) => {
                let file = BisectFile {
                    format: BISECT_FORMAT.to_owned(),
                    schema_version: 1,
                    bisection: b.clone(),
                };
                let text = serde_json::to_string_pretty(&file).unwrap_or_default();
                store::write_atomic(&path, text.as_bytes())
            }
            None => match fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(store::io("Sorun bulma dosyası silinemedi", &path, &e)),
            },
        }
    }
}
