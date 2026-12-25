//! What a file command does when it runs: its input read, the file made, and (for an execute) written, the answer
//! with its warnings and the file's row for the journal.

use super::*;

/// A refusal as the protocol answers it: a conflict for a code of that kind (`pin_mismatch`, `source_changed`).
pub(crate) fn refused_result(error: CommandError) -> CommandResult<Value> {
    let conflict = codes::info(&error.code).is_some_and(|c| c.kind == codes::CodeKind::Conflict);
    if conflict {
        CommandResult::Conflict { error }
    } else {
        CommandResult::Failed { error }
    }
}

/// Whether the DWG was written in a release that loses what the file's report says (R14).
fn typed_version_loss(command: &str, output: &Value) -> bool {
    command == kentos_commands::FILE_EXPORT_DWG
        && output["report"]["codec"]["targetVersion"] == "AC1014"
}

/// Runs `op` of the file command `command`; its answer, and the file it
/// wrote (execute).
pub(super) fn run_typed(
    doc: &Document,
    command: &str,
    op: CallOp,
    input: Value,
) -> Result<(CommandResult<Value>, Option<FileEffect>), String> {
    run_typed_with_progress(doc, command, op, input, None)
}

/// [`run_typed`], a job's `progress` told and its stop heard.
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
        // A validate makes no open file: they are made for a plan and an execute (docs/adr/2780).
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
    match command {
        FILE_EXPORT_DXF => go!(ExportDxf, dxf),
        kentos_commands::FILE_EXPORT_DWG => go!(kentos_commands::ExportDwg, dwg),
        FILE_EXPORT_PDF => go!(ExportPdf, pdf),
        FILE_EXPORT_BLOCK => go!(ExportBlock, block_file),
        other => Err(format!("“{other}” bir dosya komutu değil.")),
    }
}
