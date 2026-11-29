//! Atlas pages and the commands run with their progress (file_commands.rs re-exports it).

use super::*;

/// The atlas's planned pages, its pin and — unless `bytes` is false — its PDF (docs/adr/0534): the file's path,
/// whether it replaces one, the bytes, the answer and the warnings; the refusal otherwise.
pub(super) fn atlas(
    doc: &Document,
    input: &kentos_commands::ExportAtlas,
    bytes: bool,
) -> Result<AtlasMade, Refused> {
    let (path, exists) = target(&input.path, input.overwrite)?;
    // Docs/adr/4400: only the changed pages are told from a previous record.
    if input.changed_only && input.previous.is_none() {
        return Err(refuse(
            codes::NO_PREVIOUS,
            "Yalnız değişen sayfaları yazmak için önceki atlasın kaydını (previous, PDF'in yanındaki .kaynaklar.json) verin.".to_owned(),
            "previous",
        ));
    }
    // Docs/adr/4000: the previous atlas's record, read before any page is made.
    let previous = input
        .previous
        .as_deref()
        .map(|p| previous_record(p, &input.sheet))
        .transpose()?;
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default();
    let date = kentos_plot::book::today();
    let asked = kentos_plot::atlas::AtlasInput {
        sheet: &input.sheet,
        fields: input.fields.as_deref(),
        theme: input.theme.as_deref(),
        time: input.time.as_deref(),
        crs: input.crs,
        pin: input.pin.as_ref(),
        coverage: input.coverage,
        user: &user,
        date: &date,
    };
    let at = |e: kentos_plot::atlas::AtlasError| refuse(&e.code, e.message, &e.path);
    let mut planned = kentos_plot::atlas::plan(doc, &asked).map_err(at)?;
    let made_pages = bytes;
    // Docs/adr/3600: each page's sources on its own ground, the listed objects' digests (ADR 1320 §2); before the PDF,
    // so an update (docs/adr/4400) makes only its pages.
    let mut pages = planned.pages.clone();
    let reaches = if made_pages {
        planned.page_grounds(doc).map_err(at)?
    } else {
        Vec::new()
    };
    if made_pages && reaches.len() == pages.len() {
        #[allow(clippy::type_complexity)]
        let asked: Vec<(Vec<(String, [f64; 4])>, String)> = reaches
            .into_iter()
            .zip(&pages)
            .map(|(r, p)| (r, p.feature.clone()))
            .collect();
        if let Ok(listed) = kentos_native_application::sheets_sources::atlas_page_sources(
            doc,
            planned.sheet(),
            &asked,
        ) {
            for (page, sources) in pages.iter_mut().zip(listed) {
                page.sources = sources.unwrap_or_default();
            }
        }
    }
    let objects = kentos_native_application::sheets_sources::object_digests(
        doc,
        pages.iter().flat_map(|p| p.sources.iter()),
    );
    let changes = previous
        .as_ref()
        .filter(|_| made_pages)
        .map(|r| atlas_changes(r, &pages, &objects, &planned.pin));
    // Docs/adr/4400: the update's pages, the changed and the new, by their index; none is no update.
    let written: Vec<u32> = match (&changes, input.changed_only) {
        (Some(c), true) => c
            .pages
            .iter()
            .filter(|p| {
                matches!(
                    p.state,
                    kentos_commands::AtlasPageState::Changed | kentos_commands::AtlasPageState::New
                )
            })
            .map(|p| p.index)
            .collect(),
        _ => Vec::new(),
    };
    if input.changed_only && made_pages {
        if written.is_empty() {
            return Err(refuse(
                codes::ATLAS_UNCHANGED,
                "Önceki atlastan beri değişen ya da yeni sayfa yok; güncelleme PDF'i yazılmadı."
                    .to_owned(),
                "changedOnly",
            ));
        }
        planned.keep_pages(&written.iter().copied().collect());
    }
    let (bytes, findings, notes, read, looks) = if bytes {
        let made = planned.pdf_at(doc, input.drawing.as_deref()).map_err(at)?;
        (made.bytes, made.findings, made.notes, made.read, made.looks)
    } else {
        (
            Vec::new(),
            Vec::new(),
            planned.notes.clone(),
            planned.read.clone(),
            Vec::new(),
        )
    };
    // Docs/adr/4820: each page's look, made now; a page an update did not make keeps the previous record's.
    let made_look = |feature: &str| {
        looks
            .iter()
            .find(|(f, _)| f == feature)
            .map(|(_, l)| l.clone())
    };
    let then_look = |feature: &str| {
        previous
            .as_ref()
            .and_then(|r| r.pages.iter().find(|q| q.feature == feature))
            .and_then(|q| q.look.clone())
    };
    for p in pages.iter_mut() {
        p.look =
            made_look(&p.feature).or_else(|| then_look(&p.feature).filter(|_| !written.is_empty()));
    }
    // A changed page's look against the previous atlas's, when this run made it and the record knew it.
    let mut changes = changes;
    if let Some(c) = changes.as_mut() {
        for ch in c
            .pages
            .iter_mut()
            .filter(|ch| ch.state == kentos_commands::AtlasPageState::Changed)
        {
            if let (Some(now), Some(then)) = (made_look(&ch.feature), then_look(&ch.feature)) {
                ch.look = Some(if now == then {
                    kentos_commands::AtlasLook::Same
                } else {
                    kentos_commands::AtlasLook::Changed
                });
            }
        }
    }
    let output = kentos_commands::AtlasExported {
        path: path.display().to_string(),
        bytes: bytes.len() as u64,
        sha256: sha256_hex(&bytes),
        replaced: exists,
        sheet: planned.sheet().to_owned(),
        pages,
        pin: planned.pin.clone(),
        bindings: planned.bindings.clone(),
        fields: planned.fields.clone(),
        withheld: planned.withheld.clone(),
        filtered_out: planned.filtered_out,
        findings: serde_json::to_value(&findings).unwrap_or(Value::Null),
        notes,
        read,
        changes,
        record: made_pages.then(|| kentos_commands::atlas_record_path(&path.display().to_string())),
        objects,
        written,
    };
    let warnings = planned
        .warnings
        .iter()
        .map(|w| CommandWarning {
            code: w.code.clone(),
            message: w.message.clone(),
            path: Some(w.path.clone()),
        })
        .collect();
    Ok((path, bytes, output, warnings))
}

pub(super) type AtlasMade = (
    PathBuf,
    Vec<u8>,
    kentos_commands::AtlasExported,
    Vec<CommandWarning>,
);

/// A refusal as the protocol answers it: a conflict for a code of that kind (`pin_mismatch`, `source_changed`).
pub(crate) fn refused_result(error: CommandError) -> CommandResult<Value> {
    let conflict = codes::info(&error.code).is_some_and(|c| c.kind == codes::CodeKind::Conflict);
    if conflict {
        CommandResult::Conflict { error }
    } else {
        CommandResult::Failed { error }
    }
}

/// Runs `op` of the file command `command`; its answer, and the file it
/// wrote (execute).
pub(super) fn typed_version_loss(command: &str, output: &Value) -> bool {
    command == kentos_commands::FILE_EXPORT_DWG
        && output["report"]["codec"]["targetVersion"] == "AC1014"
}

pub(super) fn run_typed(
    doc: &Document,
    command: &str,
    op: CallOp,
    input: Value,
) -> Result<(CommandResult<Value>, Option<FileEffect>), String> {
    crate::package_data::typed_with_rows(doc, command, op, input, None)
}
pub(crate) fn run_typed_with_progress(
    doc: &Document,
    command: &str,
    op: CallOp,
    input: Value,
    progress: Option<&kentos_native_application::jobs::Progress>,
) -> Result<(CommandResult<Value>, Option<FileEffect>), String> {
    if command == kentos_commands::FILE_PREFLIGHT_SHEETS {
        let typed: kentos_commands::PreflightSheets =
            serde_json::from_value(input).map_err(|e| e.to_string())?;
        return Ok((
            crate::sheet_preflight::run(doc, &typed, op, progress)?,
            None,
        ));
    }
    if command == kentos_commands::FILE_PUBLISH_SHEETS {
        let typed: kentos_commands::PublishSheets =
            serde_json::from_value(input).map_err(|e| e.to_string())?;
        return Ok(crate::publish::run(doc, &typed, op, progress));
    }
    if command == kentos_commands::FILE_EXCHANGE_CHECK {
        // Dışa aktarma kaybı denetimi (docs/adr/1660): a round trip through a temporary file; the open drawing is not changed.
        let typed: kentos_commands::ExchangeCheck =
            serde_json::from_value(input).map_err(|e| e.to_string())?;
        return Ok((crate::exchange_check::run(doc, &typed, op), None));
    }
    if command == kentos_commands::FILE_EXCHANGE_MATRIX {
        // Destek matrisi (docs/adr/1880): the check's trip through each format, its answers read aspect by aspect.
        let typed: kentos_commands::ExchangeMatrix =
            serde_json::from_value(input).map_err(|e| e.to_string())?;
        return Ok((crate::exchange_matrix::run(doc, &typed, op), None));
    }
    if command == kentos_commands::FILE_RECOVER {
        // Kurtar (docs/adr/1013): from file to file; the open drawing is not read or written.
        let typed: kentos_commands::RecoverKcad =
            serde_json::from_value(input).map_err(|e| e.to_string())?;
        return Ok((crate::recover::run(&typed, op), None));
    }
    if command == kentos_commands::FILE_PUBLISH_STATUS {
        let typed: kentos_commands::PublishStatus =
            serde_json::from_value(input).map_err(|e| e.to_string())?;
        return Ok((crate::publish_status::run(doc, &typed, op, progress), None));
    }
    #[cfg(feature = "mod-arch")]
    if command == kentos_commands::FILE_REVIEW_PACKAGE {
        // Gelen paketi incele (docs/adr/8104): files read, the drawing neither read nor written.
        let typed: kentos_commands::ReviewPackage =
            serde_json::from_value(input).map_err(|e| e.to_string())?;
        return Ok((crate::package_review::run(&typed, op), None));
    }
    macro_rules! go {
        ($input:ty, $make:ident) => {{
            let typed: $input = serde_json::from_value(input).map_err(|e| {
                format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
            })?;
            let made = $make(doc, &typed);
            let done = match made {
                Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
                Ok((path, _, bytes, output)) => match op {
                    CallOp::Validate => Done {
                        output: Value::Null,
                        effect: None,
                    },
                    CallOp::Plan => Done {
                        output: serde_json::to_value(&output).unwrap_or(Value::Null),
                        effect: None,
                    },
                    CallOp::Execute => {
                        let written=if matches!(command,FILE_EXPORT_DXF|kentos_commands::FILE_EXPORT_DWG) {
                            write_cad_bytes(doc,&path,&bytes,typed.overwrite)
                        } else {write_guarded(&path,&bytes,typed.overwrite)};
                        if let Err(refused) = written {
                            return Ok((CommandResult::Failed { error: *refused }, None));
                        }
                        Done {
                            effect: Some(FileEffect {
                                path: output.path.clone(),
                                bytes: output.bytes,
                                sha256: output.sha256.clone(),
                            }),
                            output: serde_json::to_value(&output).unwrap_or(Value::Null),
                        }
                    }
                },
            };
            let missing_shape=done.output["report"]["shapeResources"].as_array().is_some_and(|a|a.iter().any(|s|s["available"]==false));
            let warnings = if missing_shape {
                vec![CommandWarning {code:codes::EXPORT_LOSSES.into(),message:"Bazı SHX kaynakları projeye eklenmemiş; CAD aktarımı bu kaynakları içermez. Ayrıntılar report.shapeResources alanında.".into(),path:Some("report.shapeResources".into())}]
            } else if command == kentos_commands::FILE_EXPORT_DWG
                && (done.output["report"]["skipped"].as_array().is_some_and(|a| !a.is_empty())
                    || typed_version_loss(command, &done.output)) {
                vec![CommandWarning { code: codes::EXPORT_LOSSES.into(),
                    message: "DWG aktarımında kayıp var; yazılanlar ve sürüm kayıpları için report alanına bakın.".into(),
                    path: Some("report".into()) }]
            } else { Vec::new() };
            Ok((
                CommandResult::Completed {
                    output: done.output,
                    warnings,
                },
                done.effect,
            ))
        }};
    }
    if command == FILE_PACKAGE {
        let typed: PackageProject = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        // A validate reads no database: a table's copy is made for a plan and an execute (docs/adr/0596 §2).
        let planned = match crate::package::plan_reading(doc, &typed, op != CallOp::Validate) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(p) => p,
        };
        let value = serde_json::to_value(&planned.output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings: planned.warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = crate::package::write(&planned) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                let effect = FileEffect {
                    path: planned.output.project.clone(),
                    bytes: planned.output.project_bytes,
                    sha256: planned.output.project_sha256.clone(),
                };
                (
                    CommandResult::Completed {
                        output: value,
                        warnings: planned.warnings,
                    },
                    Some(effect),
                )
            }
        });
    }
    if command == FILE_EXPORT_ATLAS {
        let typed: kentos_commands::ExportAtlas = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        // A validate plans the pages and the pin; a PDF is made only for a plan and an execute.
        let made = match atlas(doc, &typed, !matches!(op, CallOp::Validate)) {
            Err(refused) => return Ok((refused_result(*refused), None)),
            Ok(made) => made,
        };
        let (path, bytes, output, warnings) = made;
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                // Docs/adr/4000: the record first (nothing written when it cannot be), then the PDF.
                if let Err(refused) = write_atlas_record(&output) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                if let Err(refused) = write(&path, &bytes) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: output.bytes,
                        sha256: output.sha256.clone(),
                    }),
                )
            }
        });
    }
    if command == FILE_EXPORT_CSV {
        let typed: kentos_commands::ExportCsv = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        let (files, output, warnings) = match csv(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                for (p, b) in files.iter().rev() {
                    if let Err(refused) = write(p, b) {
                        return Ok((CommandResult::Failed { error: *refused }, None));
                    }
                }
                let csv = &output.files[0];
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: csv.bytes,
                        sha256: csv.sha256.clone(),
                    }),
                )
            }
        });
    }
    if command == kentos_commands::FILE_EXPORT_GIS {
        let typed: kentos_commands::ExportGis = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        // A database's tables are made by the provider, not written as a file (docs/adr/0634 §3).
        if typed.format == kentos_commands::GisFormat::PostGis {
            let made = crate::gis_export::to_database(doc, &typed, op == CallOp::Execute);
            return Ok(match made {
                Err(refused) => (CommandResult::Failed { error: *refused }, None),
                Ok(_) if op == CallOp::Validate => (
                    CommandResult::Completed {
                        output: Value::Null,
                        warnings: Vec::new(),
                    },
                    None,
                ),
                Ok((output, warnings)) => (
                    CommandResult::Completed {
                        output: serde_json::to_value(&output).unwrap_or(Value::Null),
                        warnings,
                    },
                    None,
                ),
            });
        }
        let (path, bytes, output, warnings) = match crate::gis_export::make(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = write(&path, &bytes) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: output.bytes,
                        sha256: output.sha256.clone(),
                    }),
                )
            }
        });
    }
    if command == kentos_commands::FILE_EXPORT_FGB {
        let typed: kentos_commands::ExportFgb = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        let (path, bytes, output, warnings) = match fgb(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = write(&path, &bytes) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: output.bytes,
                        sha256: output.sha256.clone(),
                    }),
                )
            }
        });
    }
    if command == kentos_commands::FILE_EXPORT_PARQUET {
        let typed: kentos_commands::ExportParquet = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        let (path, bytes, output, warnings) = match parquet(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = write(&path, &bytes) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: output.bytes,
                        sha256: output.sha256.clone(),
                    }),
                )
            }
        });
    }
    if command == kentos_commands::FILE_EXPORT_GML {
        let typed: kentos_commands::ExportGml = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        let (files, output, warnings) = match gml(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                for (p, b) in &files {
                    if let Err(refused) = write(p, b) {
                        return Ok((CommandResult::Failed { error: *refused }, None));
                    }
                }
                let main = &output.files[0];
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: main.bytes,
                        sha256: main.sha256.clone(),
                    }),
                )
            }
        });
    }
    if command == kentos_commands::FILE_EXPORT_TABLE {
        let typed: kentos_commands::ExportTable = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        let (path, bytes, output, warnings) = match table(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = write(&path, &bytes) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: output.bytes,
                        sha256: sha256_hex(&bytes),
                    }),
                )
            }
        });
    }
    if command == kentos_commands::FILE_EXPORT_XYZ {
        let typed: kentos_commands::ExportXyz = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        let (path, bytes, output, warnings) = match xyz(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = write(&path, &bytes) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: output.bytes,
                        sha256: output.sha256.clone(),
                    }),
                )
            }
        });
    }
    if command == FILE_EXPORT_SLD {
        let typed: kentos_commands::ExportSld = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        let (path, bytes, output, warnings) = match sld(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = write(&path, &bytes) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: output.bytes,
                        sha256: output.sha256.clone(),
                    }),
                )
            }
        });
    }
    if command == kentos_commands::FILE_EXPORT_MAPLIBRE {
        let typed: kentos_commands::ExportMaplibre =
            serde_json::from_value(input).map_err(|e| {
                format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
            })?;
        let made = match crate::maplibre_export::make(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&made.output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings: made.warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = crate::maplibre_export::write(&made) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                (
                    CommandResult::Completed {
                        output: value,
                        warnings: made.warnings,
                    },
                    Some(FileEffect {
                        path: made.output.path.clone(),
                        bytes: made.output.bytes,
                        sha256: made.output.sha256.clone(),
                    }),
                )
            }
        });
    }
    if command == kentos_commands::FILE_EXPORT_QML {
        let typed: kentos_commands::ExportQml = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        let (path, bytes, output, warnings) = match qml(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = write(&path, &bytes) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: output.bytes,
                        sha256: output.sha256.clone(),
                    }),
                )
            }
        });
    }
    if command == FILE_EXPORT_SHP {
        let typed: ExportShp = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        let made = match crate::shp_export::make(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&made.output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings: made.warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = crate::shp_export::write(&made) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                let (path, bytes, sha256) = crate::shp_export::effect(&made);
                (
                    CommandResult::Completed {
                        output: value,
                        warnings: made.warnings,
                    },
                    Some(FileEffect {
                        path,
                        bytes,
                        sha256,
                    }),
                )
            }
        });
    }
    if command == FILE_EXPORT_GPKG {
        let typed: ExportGpkg = serde_json::from_value(input).map_err(|e| {
            format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
        })?;
        let (path, _, bytes, output, warnings) = match gpkg(doc, &typed) {
            Err(refused) => return Ok((CommandResult::Failed { error: *refused }, None)),
            Ok(made) => made,
        };
        let value = serde_json::to_value(&output).unwrap_or(Value::Null);
        return Ok(match op {
            CallOp::Validate => (
                CommandResult::Completed {
                    output: Value::Null,
                    warnings: Vec::new(),
                },
                None,
            ),
            CallOp::Plan => (
                CommandResult::Completed {
                    output: value,
                    warnings,
                },
                None,
            ),
            CallOp::Execute => {
                if let Err(refused) = write(&path, &bytes) {
                    return Ok((CommandResult::Failed { error: *refused }, None));
                }
                (
                    CommandResult::Completed {
                        output: value,
                        warnings,
                    },
                    Some(FileEffect {
                        path: output.path.clone(),
                        bytes: output.bytes,
                        sha256: output.sha256.clone(),
                    }),
                )
            }
        });
    }
    match command {
        FILE_EXPORT_DXF => go!(ExportDxf, dxf),
        kentos_commands::FILE_EXPORT_DWG => go!(kentos_commands::ExportDwg, dwg),
        FILE_EXPORT_PDF => go!(ExportPdf, pdf),
        FILE_EXPORT_BLOCK => go!(ExportBlock, block_file),
        other => Err(format!("“{other}” bir dosya komutu değil.")),
    }
}
