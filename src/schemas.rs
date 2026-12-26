//! Locked JSON-schema contracts for the repo's JSON shapes.
//!
//! [`schema-seal`](https://crates.io/crates/schema-seal) [`TableSchema`]s
//! committed as unsigned rolling lockfiles (`schemas/<id>.schema.json`):
//! drift detection only, no keys, no signatures. `cargo test` fails if
//! code-derived canonical bytes differ from the file.
//!
//! Workflow:
//!
//! ```sh
//! # Dump code-derived specs after editing (writes schemas/*.schema.json).
//! # Ignored by default so it never runs inside a normal `cargo test`
//! # (it would rewrite the files the other tests are reading):
//! cargo test -p windows-headless --lib schemas::tests::dump_spec_json_for_cli -- --ignored --exact --nocapture
//! # Review the git diff, bump `version` in this file for the change,
//! # then re-dump (rolling mode rewrites the same file in place).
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
//! Rolling mode has no mechanical evolution gate: the accumulate-only
//! `assert_chain_compatible` panics on rolling files and is not run, so
//! a breaking in-place edit plus re-dump passes the match gate.
//! Compatibility across versions is not mechanically enforced
//! (no in-crate or CI gate in rolling mode); inspect the lockfile
//! git diff before re-dumping.
//!
//! `wim_images` is a `Vec<String>` in Rust, modeled as
//! `LogicalType::List { element: Utf8 }` (ordered JSON array, items required).

use schema_seal::Validate as _;
use schema_seal::{ColumnSpec, LogicalType, TableSchema};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Single source for lockfile naming mode, passed to the dump writer
/// and both test gates so they cannot disagree on file paths.
/// Test-only: every consumer (dump helper + gates) lives in `mod tests`.
#[cfg(test)]
const ROLLING_LOCKFILES: bool = true;

fn col(name: &str, logical_type: LogicalType, nullable: bool, description: &str) -> ColumnSpec {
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
        col(
            "file_name",
            LogicalType::Utf8,
            false,
            "User-supplied retail ISO file name.",
        ),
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
        col(
            "os",
            LogicalType::Utf8,
            false,
            "std::env::consts::OS of the build host.",
        ),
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
        col(
            "arch",
            LogicalType::Utf8,
            false,
            "Guest arch XML string (arm64/x64).",
        ),
        col(
            "username",
            LogicalType::Utf8,
            false,
            "Answer-file username (never the password).",
        ),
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
fn provenance_spec() -> TableSchema {
    TableSchema {
        id: "provenance".into(),
        version: "1".into(),
        description: Some("build-media provenance sidecar.".into()),
        // JSON objects are unordered (`serde_json` normalizes through
        // `BTreeMap`): field order carries no meaning on the wire.
        order_significant: false,
        columns: provenance_fields(),
    }
}

/// One `tested-isos.jsonl` line contract.
fn test_record_spec() -> TableSchema {
    TableSchema {
        id: "test_record".into(),
        version: "1".into(),
        description: Some("One tested-isos.jsonl line: ISO identity plus install outcome.".into()),
        // Same as `provenance_spec`: JSON objects are unordered.
        order_significant: false,
        columns: vec![
            col_with_attrs(
                "tested_at_epoch",
                LogicalType::UInt64,
                false,
                "UTC time the install outcome was recorded (seconds since epoch).",
                &[("format", "epoch_secs")],
            ),
            col(
                "outcome",
                LogicalType::Utf8,
                false,
                "Install outcome (\"ssh-banner\").",
            ),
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

// Cached compiled validators: schema-seal 0.5 compiles a `Validator`
// once per spec (and caches its fingerprint). Specs are built once
// into statics so validators can borrow them for `'static`.
static PROVENANCE_SPEC: OnceLock<TableSchema> = OnceLock::new();
static PROVENANCE_STRICT: OnceLock<schema_seal::Validator<'static>> = OnceLock::new();
static PROVENANCE_OPEN: OnceLock<schema_seal::Validator<'static>> = OnceLock::new();
static TEST_RECORD_SPEC: OnceLock<TableSchema> = OnceLock::new();
static TEST_RECORD_STRICT: OnceLock<schema_seal::Validator<'static>> = OnceLock::new();

fn provenance_validator_strict() -> &'static schema_seal::Validator<'static> {
    PROVENANCE_STRICT.get_or_init(|| {
        let spec = PROVENANCE_SPEC.get_or_init(provenance_spec);
        schema_seal::Validator::strict(spec).expect("compiled-in provenance schema must be valid")
    })
}

fn provenance_validator_open() -> &'static schema_seal::Validator<'static> {
    PROVENANCE_OPEN.get_or_init(|| {
        let spec = PROVENANCE_SPEC.get_or_init(provenance_spec);
        schema_seal::Validator::open(spec).expect("compiled-in provenance schema must be valid")
    })
}

fn test_record_validator_strict() -> &'static schema_seal::Validator<'static> {
    TEST_RECORD_STRICT.get_or_init(|| {
        let spec = TEST_RECORD_SPEC.get_or_init(test_record_spec);
        schema_seal::Validator::strict(spec).expect("compiled-in test_record schema must be valid")
    })
}

/// Strict (closed-world) validation of a provenance payload. A
/// failure to compile the cached validator panics as an internal
/// defect in the compiled-in spec; only payload failures return.
pub fn validate_provenance_strict(v: &serde_json::Value) -> anyhow::Result<()> {
    provenance_validator_strict()
        .validate(v)
        .map_err(anyhow::Error::from)
}

/// Open-world validation of a provenance payload (readers tolerate
/// extra fields from newer writers).
pub fn validate_provenance_open(v: &serde_json::Value) -> anyhow::Result<()> {
    provenance_validator_open()
        .validate(v)
        .map_err(anyhow::Error::from)
}

/// Strict (closed-world) validation of a test-record payload.
pub fn validate_test_record_strict(v: &serde_json::Value) -> anyhow::Result<()> {
    test_record_validator_strict()
        .validate(v)
        .map_err(anyhow::Error::from)
}

/// All locked specs, in commit order. Test-only: every caller lives in
/// `mod tests` (lockfile match/commit gates and the dump helper).
#[cfg(test)]
pub fn all_specs() -> Vec<TableSchema> {
    vec![provenance_spec(), test_record_spec()]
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
            eprintln!(
                "{} v{} fp {}",
                spec.id,
                spec.version,
                spec.fingerprint_hex()
            );
        }
        assert_eq!(provenance_spec().id, "provenance");
        assert_eq!(test_record_spec().id, "test_record");
    }

    /// Library-enforced, not copy-paste: `schema_seal::testing` owns the
    /// mechanics. Rolling mode reads the stable `<id>.schema.json`
    /// files and only proves code == committed lockfile.
    /// `assert_chain_compatible` is accumulate-only (it panics on
    /// rolling files), so cross-version compatibility is NOT
    /// test-enforced here; there is no CI gate either — review the diff.
    #[test]
    fn locked_schemas_match() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas");
        schema_seal::testing::assert_lockfiles_match(&all_specs(), &dir, ROLLING_LOCKFILES);
    }

    /// Real `Provenance` serializes clean against `provenance_spec()`.
    /// One call: upstream owns the strict recursion, this is the wiring
    /// that stops struct/spec drift (rename a serde field without updating
    /// the spec and this fails).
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
        schema_seal::testing::assert_struct_conforms(&provenance_spec(), &prov);
    }

    /// Every committed `tested-isos.jsonl` line validates raw against
    /// `test_record_spec()`: the file on disk is canonical v1 (no legacy
    /// aliases, no defaulted omissions), so external consumers reading the
    /// published schema see exactly what we ship. A synthetic struct
    /// roundtrip proves the writer side independently of history.
    #[test]
    fn test_record_struct_and_log_conform_to_spec() {
        use crate::provenance::TestRecord;
        let raw =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tested-isos.jsonl"))
                .expect("read tested-isos.jsonl");
        let mut lines = 0;
        for (i, line) in raw.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            // Raw first: no serde laundering. Legacy aliases or missing
            // non-nullable fields fail here, before any normalization.
            let raw_value: serde_json::Value = serde_json::from_str(line)
                .unwrap_or_else(|e| panic!("tested-isos.jsonl line {i} must parse: {e}"));
            validate_test_record_strict(&raw_value)
                .unwrap_or_else(|e| panic!("tested-isos.jsonl line {i} must conform raw: {e}"));
            let rec: TestRecord = serde_json::from_value(raw_value)
                .unwrap_or_else(|e| panic!("tested-isos.jsonl line {i} must parse: {e}"));
            // Then the `TestRecord` re-serialization roundtrip must conform
            // too: struct -> JSON must equal what the writer emits. (All
            // committed lines are canonical v1, so no alias resolution
            // fires here; the check guards the writer, not history.)
            let v = serde_json::to_value(&rec).expect("record serializes");
            validate_test_record_strict(&v)
                .unwrap_or_else(|e| panic!("tested-isos.jsonl line {i} must conform: {e}"));
            lines += 1;
        }
        assert!(lines > 0, "tested-isos.jsonl must not be empty");
        // Synthetic writer-side proof, independent of history.
        let rec = TestRecord {
            tested_at_epoch: 1_758_000_000,
            outcome: "ssh-banner".into(),
            ssh_banner: Some("SSH-2.0-test".into()),
            provenance: crate::provenance::Provenance {
                builder_version: "x".into(),
                build_commit: "y".into(),
                build_dirty: false,
                built_at_epoch: 1_758_000_000,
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
            },
        };
        schema_seal::testing::assert_struct_conforms(&test_record_spec(), &rec);
    }

    #[test]
    fn conformance_rejects_drift() {
        // Every mutation a careless struct edit can produce must fail the
        // strict validator, on both specs: missing fields, wrong types,
        // nulls, nested misses, bad list elements, and undeclared extras.
        for spec in all_specs() {
            let good = if spec.id == "provenance" {
                serde_json::to_value(crate::provenance::Provenance {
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
                .expect("serializes")
            } else {
                serde_json::json!({
                    "tested_at_epoch": 1,
                    "outcome": "ssh-banner",
                    "ssh_banner": serde_json::Value::Null,
                    "provenance": {
                        "builder_version": "x",
                        "build_commit": "y",
                        "build_dirty": false,
                        "built_at_epoch": 1,
                        "source_iso": {
                            "file_name": "f",
                            "size_bytes": 2,
                            "sha256": "s",
                            "pvd_creation": serde_json::Value::Null,
                            "wim_images": []
                        },
                        "host": {"os": "o", "os_version": "v", "arch": "a"},
                        "deps": {
                            "qemu_tag": "q",
                            "wimlib_tag": "w",
                            "virtio_iso_name": "v",
                            "virtio_sha256": serde_json::Value::Null,
                            "openssh_zip_name": "o",
                            "openssh_release_tag": "r"
                        },
                        "guest": {
                            "arch": "a",
                            "username": "u",
                            "locale": "l",
                            "accel": "hvf"
                        }
                    }
                })
            };
            // Route through the production wrappers so every `OnceLock`
            // initializer and strict/open binding is exercised here.
            // `test_record` has no open wrapper (production never reads
            // it open-world), so its open sanity check below builds a
            // throwaway open validator for this spec only.
            let strict = |v: &serde_json::Value| -> anyhow::Result<()> {
                match spec.id.as_str() {
                    "provenance" => validate_provenance_strict(v),
                    "test_record" => validate_test_record_strict(v),
                    other => panic!("unhandled spec id in fixture test: {other}"),
                }
            };
            let open = |v: &serde_json::Value| -> anyhow::Result<()> {
                match spec.id.as_str() {
                    "provenance" => validate_provenance_open(v),
                    "test_record" => schema_seal::Validator::open(&spec)
                        .expect("spec validates")
                        .validate(v)
                        .map_err(anyhow::Error::from),
                    other => panic!("unhandled spec id in fixture test: {other}"),
                }
            };
            strict(&good).unwrap_or_else(|e| panic!("{} fixture conforms: {e}", spec.id));
            // Drop a required top-level field.
            let top_key = if spec.id == "provenance" {
                "builder_version"
            } else {
                "outcome"
            };
            let mut missing = good.clone();
            missing.as_object_mut().unwrap().remove(top_key);
            assert!(
                strict(&missing).is_err(),
                "{}: missing {top_key} must fail",
                spec.id
            );
            // Wrong primitive type.
            let mut wrong_type = good.clone();
            if spec.id == "provenance" {
                wrong_type["built_at_epoch"] = serde_json::json!("not-a-number");
            } else {
                wrong_type["tested_at_epoch"] = serde_json::json!("not-a-number");
            }
            assert!(
                strict(&wrong_type).is_err(),
                "{}: wrong type must fail",
                spec.id
            );
            // Null in a non-nullable column.
            let mut nulled = good.clone();
            if spec.id == "provenance" {
                nulled["builder_version"] = serde_json::Value::Null;
            } else {
                nulled["outcome"] = serde_json::Value::Null;
            }
            assert!(strict(&nulled).is_err(), "{}: null must fail", spec.id);
            // Missing nested table field (serde defaults would mask this on
            // the read path, so the raw validator must catch it).
            let mut nested = good.clone();
            let guest = if spec.id == "provenance" {
                nested["guest"].as_object_mut().unwrap()
            } else {
                nested["provenance"]["guest"].as_object_mut().unwrap()
            };
            guest.remove("accel");
            assert!(
                strict(&nested).is_err(),
                "{}: missing nested accel must fail",
                spec.id
            );
            // Wrong element type inside `wim_images`.
            let mut bad_list = good.clone();
            let wim = if spec.id == "provenance" {
                bad_list["source_iso"]["wim_images"].as_array_mut().unwrap()
            } else {
                bad_list["provenance"]["source_iso"]["wim_images"]
                    .as_array_mut()
                    .unwrap()
            };
            wim.push(serde_json::json!(7));
            assert!(
                strict(&bad_list).is_err(),
                "{}: bad list element must fail",
                spec.id
            );
            // Undeclared extra field: the additive-drift tripwire, top level
            // and nested (strict recursion must catch both).
            let mut extra = good.clone();
            extra.as_object_mut().unwrap().insert(
                "brand_new_undocumented_field".into(),
                serde_json::json!("leak"),
            );
            assert!(
                strict(&extra).is_err(),
                "{}: extra field must fail",
                spec.id
            );
            let mut nested_extra = good.clone();
            let guest_obj = if spec.id == "provenance" {
                nested_extra["guest"].as_object_mut().unwrap()
            } else {
                nested_extra["provenance"]["guest"].as_object_mut().unwrap()
            };
            guest_obj.insert("sneaky".into(), serde_json::json!(1));
            assert!(
                strict(&nested_extra).is_err(),
                "{}: nested extra field must fail",
                spec.id
            );
            // Sanity: the open-world validator still allows the
            // extra field (proves the strict layer is what catches it).
            assert!(
                open(&extra).is_ok(),
                "{}: upstream must stay open-world",
                spec.id
            );
        }
    }

    /// Library-owned commit binding: fails on uncommitted lockfiles.
    /// Upstream skips cleanly where there is no git worktree (tarball and
    /// `.git`-less container builds), so this stays a plain call.
    #[test]
    fn lockfiles_are_committed_to_git() {
        schema_seal::testing::assert_specs_committed(
            &all_specs(),
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
            "schemas",
            ROLLING_LOCKFILES,
        );
    }

    /// Dump code-derived specs to `schemas/<id>.schema.json` (rolling).
    /// `#[ignore]`d so a plain `cargo test` never rewrites the lockfiles
    /// the sibling tests are concurrently reading; run explicitly.
    #[test]
    #[ignore]
    fn dump_spec_json_for_cli() {
        schema_seal::dump_specs_to_dir(
            &all_specs(),
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas"),
            ROLLING_LOCKFILES,
        )
        .expect("dump specs");
    }
}
