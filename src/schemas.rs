//! Locked JSON-schema contracts for the repo's JSON shapes.
//!
//! [`schema-seal`](https://crates.io/crates/schema-seal) [`TableSchema`]s
//! committed as unsigned lockfiles (`schemas/<id>.v<version>.json`):
//! drift detection only, no keys, no signatures. `cargo test` fails if
//! code-derived canonical bytes differ from the file.
//!
//! Workflow:
//!
//! ```sh
//! # Dump code-derived specs after editing (writes schemas/*.json):
//! SCHEMA_SEAL_DUMP=1 cargo test -p windows-headless schemas -- --nocapture
//! # Review the git diff, bump `version` in this file for the change,
//! # then re-dump.
//! # Breaking changes (rename / type / tighten) start a new `id`
//! # (e.g. `provenance_v2`), never an in-place edit.
//! ```
//! Shapes covered:
//! - `provenance` — the `build-media` sidecar (`<image>.json`,
//!   see [`crate::provenance::Provenance`]).
//! - `test_record` — one line of the committed `tested-isos.jsonl` log
//!   (see [`crate::provenance::TestRecord`]).
//!
//! The specs below are hand-written from the same field names the writers
//! use (schema-seal does not derive from the Rust AST). Field renames,
//! type changes, or nullability tightenings therefore require a new `id`
//! (e.g. `provenance_v2`); backward-compatible additions bump `version`.
//!
//! `wim_images` is a `Vec<String>` in Rust, modeled as
//! `LogicalType::List { element: Utf8 }` (ordered JSON array, items required).

use schema_seal::{ColumnSpec, LogicalType, TableSchema};
use std::collections::BTreeMap;

fn col(
    name: &str,
    logical_type: LogicalType,
    nullable: bool,
    description: &str,
) -> ColumnSpec {
    ColumnSpec {
        name: name.into(),
        logical_type,
        nullable,
        description: Some(description.into()),
        attrs: BTreeMap::new(),
    }
}

fn col_with_attrs(
    name: &str,
    logical_type: LogicalType,
    nullable: bool,
    description: &str,
    attrs: &[(&str, &str)],
) -> ColumnSpec {
    let mut c = col(name, logical_type, nullable, description);
    for (k, v) in attrs {
        c.attrs.insert((*k).into(), (*v).into());
    }
    c
}

/// `IsoIdentity` fields (`Provenance::source_iso`).
fn iso_identity_fields() -> Vec<ColumnSpec> {
    vec![
        col("file_name", LogicalType::Utf8, false, "User-supplied retail ISO file name."),
        col_with_attrs(
            "size_bytes",
            LogicalType::UInt64,
            false,
            "ISO size in bytes (dedup/parse guard).",
            &[("unit", "bytes")],
        ),
        col_with_attrs(
            "sha256",
            LogicalType::Utf8,
            false,
            "SHA-256 hex of the full ISO (dedup key).",
            &[("format", "sha256hex")],
        ),
        col(
            "pvd_creation",
            LogicalType::Utf8,
            true,
            "ISO9660 PVD volume creation stamp; null on UDF-only images.",
        ),
        col(
            "wim_images",
            LogicalType::List {
                element: Box::new(LogicalType::Utf8),
            },
            false,
            "install.wim image names (best-effort).",
        ),
    ]
}

/// `HostSpecs` fields (`Provenance::host`).
fn host_fields() -> Vec<ColumnSpec> {
    vec![
        col("os", LogicalType::Utf8, false, "std::env::consts::OS of the build host."),
        col(
            "os_version",
            LogicalType::Utf8,
            false,
            "Host OS version (sw_vers / PRETTY_NAME), or \"unknown\".",
        ),
        col("arch", LogicalType::Utf8, false, "Host architecture."),
    ]
}

/// `DependencyPins` fields (`Provenance::deps`).
fn dependency_pins_fields() -> Vec<ColumnSpec> {
    vec![
        col(
            "qemu_tag",
            LogicalType::Utf8,
            false,
            "Full portable QEMU release tag (never a bare version).",
        ),
        col(
            "wimlib_tag",
            LogicalType::Utf8,
            false,
            "Full portable wimlib release tag (never a bare version).",
        ),
        col(
            "virtio_iso_name",
            LogicalType::Utf8,
            false,
            "VirtIO ISO file name, or \"<drivers-dir>\" for --drivers-dir builds.",
        ),
        col(
            "virtio_sha256",
            LogicalType::Utf8,
            true,
            "SHA-256 hex of the VirtIO ISO; null for --drivers-dir builds.",
        ),
        col(
            "openssh_zip_name",
            LogicalType::Utf8,
            false,
            "Per-arch OpenSSH zip file name.",
        ),
        col(
            "openssh_release_tag",
            LogicalType::Utf8,
            false,
            "Pinned OpenSSH release tag.",
        ),
    ]
}

/// `GuestParams` fields (`Provenance::guest`).
fn guest_params_fields() -> Vec<ColumnSpec> {
    vec![
        col("arch", LogicalType::Utf8, false, "Guest arch XML string (arm64/x64)."),
        col("username", LogicalType::Utf8, false, "Answer-file username (never the password)."),
        col("locale", LogicalType::Utf8, false, "Answer-file locale."),
        col(
            "accel",
            LogicalType::Utf8,
            false,
            "QEMU accelerator used (hvf/kvm/tcg); \"unknown\" for pre-accel log lines.",
        ),
    ]
}

/// Shared `Provenance` column list (sidecar body + nested `TestRecord.provenance`).
fn provenance_fields() -> Vec<ColumnSpec> {
    vec![
        col(
            "builder_version",
            LogicalType::Utf8,
            false,
            "This crate's version (CARGO_PKG_VERSION at compile time).",
        ),
        col(
            "build_commit",
            LogicalType::Utf8,
            false,
            "Git commit the binary was built from (\"unknown\" for tarballs).",
        ),
        col(
            "build_dirty",
            LogicalType::Boolean,
            false,
            "Uncommitted changes present at compile time.",
        ),
        col_with_attrs(
            "built_at_epoch",
            LogicalType::UInt64,
            false,
            "UTC build timestamp (seconds since epoch).",
            &[("format", "epoch_secs")],
        ),
        ColumnSpec {
            name: "source_iso".into(),
            logical_type: LogicalType::Table {
                fields: iso_identity_fields(),
            },
            nullable: false,
            description: Some("Identity of the user-supplied retail Windows ISO.".into()),
            attrs: BTreeMap::new(),
        },
        ColumnSpec {
            name: "host".into(),
            logical_type: LogicalType::Table {
                fields: host_fields(),
            },
            nullable: false,
            description: Some("Machine that ran the build.".into()),
            attrs: BTreeMap::new(),
        },
        ColumnSpec {
            name: "deps".into(),
            logical_type: LogicalType::Table {
                fields: dependency_pins_fields(),
            },
            nullable: false,
            description: Some("Every external input that isn't the ISO.".into()),
            attrs: BTreeMap::new(),
        },
        ColumnSpec {
            name: "guest".into(),
            logical_type: LogicalType::Table {
                fields: guest_params_fields(),
            },
            nullable: false,
            description: Some("Answer-file parameters (usernames/locales only).".into()),
            attrs: BTreeMap::new(),
        },
    ]
}

/// `build-media` sidecar contract (`<image>.json`).
pub fn provenance_spec() -> TableSchema {
    TableSchema {
        id: "provenance".into(),
        version: "1".into(),
        description: Some("build-media provenance sidecar.".into()),
        order_significant: true,
        columns: provenance_fields(),
    }
}

/// One `tested-isos.jsonl` line contract.
pub fn test_record_spec() -> TableSchema {
    TableSchema {
        id: "test_record".into(),
        version: "1".into(),
        description: Some("One tested-isos.jsonl line: ISO identity plus install outcome.".into()),
        order_significant: true,
        columns: vec![
            col_with_attrs(
                "tested_at_epoch",
                LogicalType::UInt64,
                false,
                "UTC time the install outcome was recorded (seconds since epoch).",
                &[("format", "epoch_secs")],
            ),
            col("outcome", LogicalType::Utf8, false, "Install outcome (\"ssh-banner\")."),
            col(
                "ssh_banner",
                LogicalType::Utf8,
                true,
                "Trimmed SSH banner proving the landed shell.",
            ),
            ColumnSpec {
                name: "provenance".into(),
                logical_type: LogicalType::Table {
                    fields: provenance_fields(),
                },
                nullable: false,
                description: Some("Provenance of the tested image.".into()),
                attrs: BTreeMap::new(),
            },
        ],
    }
}

/// All locked specs, in commit order.
pub fn all_specs() -> Vec<TableSchema> {
    vec![provenance_spec(), test_record_spec()]
}

/// Validate a runtime JSON value against a spec via the shared upstream
/// validator (`schema_seal::validate`, one implementation for every repo).
/// Extra object fields are allowed (serde aliases like `qemu_version` and
/// future additions must not fail old data).
pub fn validate_json_against_spec(
    spec: &TableSchema,
    value: &serde_json::Value,
) -> Result<(), schema_seal::validate::ValidationFailure> {
    schema_seal::validate::validate_json_against_schema(spec, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specs_validate_and_fingerprint_stable() {
        // schema-seal validates at seal() time; constructing the specs must
        // already satisfy clean ids/versions/names. Fingerprints are the
        // drift detectors — print them on failure for lockfile comparison.
        for spec in all_specs() {
            assert!(!spec.id.is_empty(), "empty spec id");
            assert!(!spec.columns.is_empty(), "empty columns for {}", spec.id);
            eprintln!("{} v{} fp {}", spec.id, spec.version, spec.fingerprint_hex());
        }
        assert_eq!(provenance_spec().id, "provenance");
        assert_eq!(test_record_spec().id, "test_record");
    }

    /// Library-enforced, not copy-paste: `schema_seal::testing` owns the
    /// mechanics (match + append-only + chain). This test is three lines.
    #[test]
    fn locked_schemas_match_and_evolve_cleanly() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas");
        schema_seal::testing::assert_lockfiles_match(&all_specs(), &dir);
        schema_seal::testing::assert_chain_compatible(&dir);
    }

    /// Real `Provenance` serializes clean against `provenance_spec()`.
    /// This is the wiring that stops struct/spec drift: rename a serde
    /// field without updating the spec and this fails.
    #[test]
    fn provenance_struct_conforms_to_spec() {
        use crate::provenance::{DependencyPins, GuestParams, HostSpecs, IsoIdentity, Provenance};
        let prov = Provenance {
            builder_version: "0.3.8-alpha".into(),
            build_commit: "abc123".into(),
            build_dirty: false,
            built_at_epoch: 1_758_000_000,
            source_iso: IsoIdentity {
                file_name: "Win11.iso".into(),
                size_bytes: 7_000_000_000,
                sha256: "abc".into(),
                pvd_creation: None,
                wim_images: vec!["Windows 11 Pro".into()],
            },
            host: HostSpecs {
                os: "macos".into(),
                os_version: "26.0".into(),
                arch: "aarch64".into(),
            },
            deps: DependencyPins {
                qemu_tag: "qemu-v11.1.1-57".into(),
                wimlib_tag: "wimlib-v1.14.5-27".into(),
                virtio_iso_name: "virtio-win.iso".into(),
                virtio_sha256: None,
                openssh_zip_name: "OpenSSH-ARM64.zip".into(),
                openssh_release_tag: "10.0.0.0p2-Preview".into(),
            },
            guest: GuestParams {
                arch: "arm64".into(),
                username: "AdminUser".into(),
                locale: "en-US".into(),
                accel: "hvf".into(),
            },
        };
        let v = serde_json::to_value(&prov).expect("provenance serializes");
        validate_json_against_spec(&provenance_spec(), &v)
            .expect("real Provenance must conform to provenance_spec");
    }

    /// Real `TestRecord` serializes clean, and every committed
    /// `tested-isos.jsonl` line parses *and* conforms after its serde
    /// aliases normalize (`qemu_version` -> `qemu_tag`, etc.).
    #[test]
    fn test_record_struct_and_log_conform_to_spec() {
        use crate::provenance::TestRecord;
        let raw = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tested-isos.jsonl"
        ))
        .expect("read tested-isos.jsonl");
        let spec = test_record_spec();
        let mut lines = 0;
        for (i, line) in raw.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let rec: TestRecord = serde_json::from_str(line)
                .unwrap_or_else(|e| panic!("tested-isos.jsonl line {i} must parse: {e}"));
            // Validate the normalized struct JSON (aliases resolved), not the
            // raw line: old lines legitimately carry `qemu_version`.
            let v = serde_json::to_value(&rec).expect("record serializes");
            validate_json_against_spec(&spec, &v)
                .unwrap_or_else(|e| panic!("tested-isos.jsonl line {i} must conform: {e}"));
            lines += 1;
        }
        assert!(lines > 0, "tested-isos.jsonl must not be empty");
    }

    #[test]
    fn conformance_rejects_drift() {
        // Missing non-nullable field and wrong JSON type both fail, so a
        // struct rename or type change without a spec bump is caught.
        let spec = provenance_spec();
        let mut good = serde_json::to_value(crate::provenance::Provenance {
            builder_version: "x".into(),
            build_commit: "y".into(),
            build_dirty: false,
            built_at_epoch: 1,
            source_iso: crate::provenance::IsoIdentity {
                file_name: "f".into(),
                size_bytes: 2,
                sha256: "s".into(),
                pvd_creation: None,
                wim_images: vec![],
            },
            host: crate::provenance::HostSpecs {
                os: "o".into(),
                os_version: "v".into(),
                arch: "a".into(),
            },
            deps: crate::provenance::DependencyPins {
                qemu_tag: "q".into(),
                wimlib_tag: "w".into(),
                virtio_iso_name: "v".into(),
                virtio_sha256: None,
                openssh_zip_name: "o".into(),
                openssh_release_tag: "r".into(),
            },
            guest: crate::provenance::GuestParams {
                arch: "a".into(),
                username: "u".into(),
                locale: "l".into(),
                accel: "hvf".into(),
            },
        })
        .expect("serializes");
        validate_json_against_spec(&spec, &good).expect("fixture conforms");
        // Drop a required field.
        good.as_object_mut().unwrap().remove("builder_version");
        assert!(validate_json_against_spec(&spec, &good).is_err());
    }

    /// Library-owned commit binding: fails on uncommitted lockfiles.
    #[test]
    fn lockfiles_are_committed_to_git() {
        schema_seal::testing::assert_specs_committed(
            &all_specs(),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
            "schemas",
        );
    }

    /// Dump code-derived specs to `schemas/<id>.v<version>.json`.
    /// Opt-in: only runs with `SCHEMA_SEAL_DUMP=1`.
    #[test]
    fn dump_spec_json_for_cli() {
        if std::env::var("SCHEMA_SEAL_DUMP").as_deref() != Ok("1") {
            return;
        }
        schema_seal::testing::dump_specs_to_dir(
            &all_specs(),
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas"),
        )
        .expect("dump specs");
    }
}
