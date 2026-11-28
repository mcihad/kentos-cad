//! An extension package's problems with its İşlemler tools' descriptors added (docs/adr/8057 §10, §74): the agent's
//! verification and the command line say what the desktop's install review refuses.

#[cfg(feature = "mod-gis")]
use serde_json::Value;

/// The problems found, and the İşlemler tools' descriptors as KentOS's processing makes them (docs/adr/8057 §10):
/// what the desktop's install review refuses is said by the agent's verification too. An agent's package passed
/// `extension.verify` and was refused at Kur for a features output without `sinkParameter` (15 November 2026). The
/// same code and words as the extension host's check; a descriptor the package check already flagged is not said
/// twice. The command line's `kentos kek verify` and `kek test` say it too (docs/adr/8057 §74).
pub fn with_tool_problems(
    manifest: Option<&kentos_extensions::Manifest>,
    files: &std::collections::BTreeMap<String, Vec<u8>>,
    found: &[kentos_extensions::Problem],
) -> Vec<kentos_extensions::Problem> {
    // The processing tools are checked in a build with CBS; without it the problems found are all there is.
    #[cfg_attr(not(feature = "mod-gis"), allow(unused_mut))]
    let mut out = found.to_vec();
    #[cfg(feature = "mod-gis")]
    if let Some(manifest) = manifest {
        for tool in &manifest.entrypoints.processing {
            let flagged = found
                .iter()
                .any(|p| p.file.as_deref() == Some(tool.descriptor.as_str()));
            let Some(value) = files
                .get(&tool.descriptor)
                .and_then(|b| serde_json::from_slice::<Value>(b).ok())
                .filter(|_| !flagged)
            else {
                continue;
            };
            let modules: Vec<&str> = manifest.modules.iter().map(|m| m.id()).collect();
            if let Err(why) = kentos_processing::external::from_descriptor(
                &manifest.id,
                &manifest.name,
                &manifest.version.to_string(),
                &tool.id,
                &modules,
                &value,
            ) {
                out.push(
                    kentos_extensions::Problem::new(
                        "tool_descriptor",
                        format!("“{}” aracı: {why}", tool.id),
                    )
                    .file(tool.descriptor.clone()),
                );
            }
        }
    }
    #[cfg(not(feature = "mod-gis"))]
    let _ = (manifest, files);
    out
}
