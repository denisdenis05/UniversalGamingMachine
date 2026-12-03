use super::{
    catalog,
    configuration::{Configuration, Engine},
    detector,
    discovery::{self, Fingerprint, Scanner},
    media, tool,
};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    time::{Duration, SystemTime},
};

const OLD_FILE_AGE_SECONDS: u64 = 10;
const TEST_TITLE: &str = "Research fixture";
const PS2_PLATFORM: &str = "ps2";
const TEST_PROGRAM: &str = "/usr/bin/true";
fn stable_file(path: &std::path::Path, contents: &str) {
    std::fs::write(path, contents).unwrap();
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(OLD_FILE_AGE_SECONDS))
        .unwrap();
}
fn output(system: &str, file_type: &str) -> String {
    serde_json::json!([{"system":system,"filetype":file_type,"fields":[{"type":"STRING","desc":{"name":"Title"},"data":TEST_TITLE}]}]).to_string()
}
#[test]
fn detector_uses_structured_system_instead_of_filename_or_extension() {
    let detected = detector::parse(&output("Sony PlayStation 2", "Disc Image")).unwrap();
    assert_eq!(detected.platform.as_deref(), Some(PS2_PLATFORM));
    assert_eq!(detected.title.as_deref(), Some(TEST_TITLE));
    assert_eq!(
        detector::parse(&output("Sony PlayStation", "Disc Image"))
            .unwrap()
            .platform
            .as_deref(),
        Some("ps1")
    );
    assert!(detector::parse(&output("ISO 9660", "Disc Image"))
        .unwrap()
        .platform
        .is_none());
}
#[test]
fn save_data_firmware_and_error_documents_never_become_games() {
    assert!(detector::parse(&output("Sony PlayStation 2", "Save File"))
        .unwrap()
        .platform
        .is_none());
    assert!(detector::parse(&output("Sony PlayStation 2", "BIOS ROM"))
        .unwrap()
        .platform
        .is_none());
    assert!(detector::parse("[{\"error\":\"Unknown format\"}]").is_err());
    assert!(detector::parse("{}").is_err());
    assert!(detector::parse("[]").is_err());
}
#[test]
fn iso_fallback_requires_real_boot_target_and_distinguishes_ps1_ps2() {
    let listing = "/SYSTEM.CNF;1\n/SLUS_123.45;1\n";
    assert_eq!(
        detector::iso_layout(listing, "BOOT2 = cdrom0:\\SLUS_123.45;1")
            .platform
            .as_deref(),
        Some(PS2_PLATFORM)
    );
    assert_eq!(
        detector::iso_layout(listing, "BOOT = cdrom:\\SLUS_123.45;1")
            .platform
            .as_deref(),
        Some("ps1")
    );
    assert!(detector::iso_layout(listing, "BOOT2 = cdrom0:\\MISSING;1")
        .platform
        .is_none());
    assert!(detector::iso_layout(listing, "").platform.is_none());
}
#[test]
fn psp_and_ps3_layouts_require_multiple_platform_markers() {
    assert_eq!(
        detector::iso_layout(
            "/UMD_DATA.BIN;1\n/PSP_GAME/PARAM.SFO;1\n/PSP_GAME/SYSDIR/EBOOT.BIN;1",
            ""
        )
        .platform
        .as_deref(),
        Some("psp")
    );
    assert_eq!(
        detector::iso_layout(
            "/PS3_DISC.SFB;1\n/PS3_GAME/PARAM.SFO;1\n/PS3_GAME/USRDIR/EBOOT.BIN;1",
            ""
        )
        .platform
        .as_deref(),
        Some("ps3")
    );
    assert!(detector::iso_layout("/PS3_GAME/PARAM.SFO;1", "")
        .platform
        .is_none());
}
#[test]
fn cue_files_group_tracks_and_keep_cue_as_launch_content() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let track = root.join("Data track.bin");
    stable_file(&track, "fixture");
    let cue = root.join("Disc.cue");
    stable_file(
        &cue,
        "FILE \"Data track.bin\" BINARY\n TRACK 01 MODE2/2352\n INDEX 01 00:00:00\n",
    );
    let inspected = media::inspect(&cue, &root).unwrap();
    assert_eq!(inspected.probe, track);
    assert_eq!(inspected.path, cue);
    let (candidates, _) = media::candidates(&[root]);
    assert_eq!(candidates.len(), 1);
}
#[test]
fn malicious_or_missing_cue_references_cannot_be_overridden_to_launch() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let cue = root.join("unsafe.cue");
    for reference in ["/etc/passwd", "../outside.bin", "missing.bin"] {
        stable_file(
            &cue,
            &format!("FILE \"{reference}\" BINARY\n TRACK 01 MODE2/2352\n INDEX 01 00:00:00\n"),
        );
        assert!(media::inspect(&cue, &root).is_err());
    }
}
#[test]
fn playlists_group_discs_and_reject_recursion() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    stable_file(&root.join("disc1.iso"), "first");
    stable_file(&root.join("disc2.iso"), "second");
    let playlist = root.join("game.m3u");
    stable_file(&playlist, "disc1.iso\ndisc2.iso\n");
    assert_eq!(
        media::inspect(&playlist, &root).unwrap().dependencies.len(),
        2
    );
    assert_eq!(media::candidates(&[root.clone()]).0.len(), 1);
    stable_file(&playlist, "game.m3u\n");
    assert!(media::inspect(&playlist, &root).is_err());
}
#[test]
fn recently_written_and_changed_files_invalidate_identification() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("game.iso");
    std::fs::write(&path, "partial").unwrap();
    assert!(Fingerprint::read(&[path.clone()]).is_err());
    stable_file(&path, "complete");
    let first = Fingerprint::read(&[path.clone()]).unwrap();
    stable_file(&path, "different complete image");
    assert_ne!(first, Fingerprint::read(&[path]).unwrap());
}
#[test]
fn engine_configuration_rejects_unknown_platform_relative_roots_and_missing_placeholder() {
    let mut configuration = Configuration::default();
    configuration.roots = vec![PathBuf::from("relative")];
    assert!(configuration.validate().is_err());
    let mut configuration = Configuration::default();
    configuration
        .engines
        .insert("not-a-system".into(), Engine::default());
    assert!(configuration.validate().is_err());
    let mut configuration = Configuration::default();
    configuration.engines.insert(
        PS2_PLATFORM.into(),
        Engine {
            program: TEST_PROGRAM.into(),
            arguments: vec!["--fullscreen".into()],
            ..Engine::default()
        },
    );
    assert!(configuration.validate().is_err());
}
#[test]
fn every_catalogue_identifier_is_unique_and_has_a_launch_placeholder() {
    let mut identifiers = std::collections::HashSet::new();
    for platform in catalog::PLATFORMS {
        assert!(identifiers.insert(platform.id));
        assert!(platform.arguments.contains(&catalog::CONTENT_PLACEHOLDER));
    }
}
#[test]
fn executable_checks_reject_relative_paths_and_nonexecutable_content() {
    assert!(discovery::executable_exists(TEST_PROGRAM, &BTreeMap::new()));
    assert!(!discovery::executable_exists("./true", &BTreeMap::new()));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("data");
    stable_file(&path, "not executable");
    assert!(!discovery::executable_exists(
        path.to_str().unwrap(),
        &BTreeMap::new()
    ));
}
#[test]
fn bounded_tool_preserves_literal_arguments_and_stops_hung_processes() {
    let literal = "$(touch forbidden)";
    assert_eq!(
        tool::output(
            "/usr/bin/printf",
            &["%s".into(), literal.into()],
            Duration::from_secs(1)
        )
        .unwrap(),
        literal
    );
    assert!(
        tool::output("/usr/bin/sleep", &["10".into()], Duration::from_millis(10))
            .unwrap_err()
            .contains("time limit")
    );
}
#[test]
fn real_isoinfo_inspects_generated_ps2_image_with_misleading_name() {
    if !PathBuf::from("/usr/bin/genisoimage").exists()
        || !PathBuf::from("/usr/bin/isoinfo").exists()
    {
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    let contents = directory.path().join("contents");
    std::fs::create_dir(&contents).unwrap();
    stable_file(
        &contents.join("SYSTEM.CNF"),
        "BOOT2 = cdrom0:\\SLUS_123.45;1\nVER = 1.00\nVMODE = NTSC\n",
    );
    stable_file(
        &contents.join("SLUS_123.45"),
        "synthetic executable fixture",
    );
    let image = directory.path().join("looks-like-xbox.iso");
    let status = std::process::Command::new("/usr/bin/genisoimage")
        .args(["-quiet", "-o"])
        .arg(&image)
        .arg(&contents)
        .status()
        .unwrap();
    assert!(status.success());
    let configuration = Configuration {
        detector: "/missing-test-detector".into(),
        ..Configuration::default()
    };
    assert_eq!(
        detector::detect(&image, &configuration)
            .unwrap()
            .platform
            .as_deref(),
        Some(PS2_PLATFORM)
    );
}

#[test]
fn optical_enumeration_uses_object_paths_and_present_optical_media_only() {
    use std::collections::HashMap;
    use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
    fn value(value: Value<'_>) -> OwnedValue {
        value.try_to_owned().unwrap()
    }
    let drive_path = OwnedObjectPath::try_from("/org/freedesktop/UDisks2/drives/fixture").unwrap();
    let block_path =
        OwnedObjectPath::try_from("/org/freedesktop/UDisks2/block_devices/sr0").unwrap();
    let mut drive = HashMap::from([
        ("Optical".into(), OwnedValue::from(true)),
        ("MediaAvailable".into(), OwnedValue::from(true)),
        ("TimeMediaDetected".into(), OwnedValue::from(42_u64)),
    ]);
    let block = HashMap::from([
        ("Drive".into(), value(Value::from(drive_path.clone()))),
        (
            "PreferredDevice".into(),
            value(Value::from(b"/dev/sr0\0".to_vec())),
        ),
        ("IdLabel".into(), value(Value::from("TEST DISC"))),
    ]);
    let mut objects = HashMap::from([
        (
            drive_path.clone(),
            HashMap::from([("org.freedesktop.UDisks2.Drive".into(), drive)]),
        ),
        (
            block_path,
            HashMap::from([("org.freedesktop.UDisks2.Block".into(), block)]),
        ),
    ]);
    let discs = super::optical::parse_objects(&objects);
    assert_eq!(discs.len(), 1);
    assert_eq!(discs[0].device, PathBuf::from("/dev/sr0"));
    assert_eq!(discs[0].media_detected_at, 42);
    drive = objects
        .get_mut(&drive_path)
        .unwrap()
        .remove("org.freedesktop.UDisks2.Drive")
        .unwrap();
    drive.insert("MediaAvailable".into(), OwnedValue::from(false));
    objects
        .get_mut(&drive_path)
        .unwrap()
        .insert("org.freedesktop.UDisks2.Drive".into(), drive);
    assert!(super::optical::parse_objects(&objects).is_empty());
}

#[test]
fn shared_gpu_environment_is_inherited_and_engine_override_wins() {
    let mut configuration = Configuration::default();
    configuration
        .environment
        .insert("DRI_PRIME".into(), "intel-default".into());
    let platform = catalog::platform(PS2_PLATFORM).unwrap();
    assert_eq!(
        configuration.engine(platform).environment["DRI_PRIME"],
        "intel-default"
    );
    let mut engine = Engine::for_platform(platform);
    engine
        .environment
        .insert("DRI_PRIME".into(), "specific-device".into());
    configuration.engines.insert(PS2_PLATFORM.into(), engine);
    assert_eq!(
        configuration.engine(platform).environment["DRI_PRIME"],
        "specific-device"
    );
}

#[test]
fn scan_reconciles_removed_files_and_keeps_malformed_media_unlaunchable() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("unsafe.cue");
    stable_file(
        &path,
        "FILE \"/etc/passwd\" BINARY\n TRACK 01 MODE2/2352\n INDEX 01 00:00:00\n",
    );
    let configuration = Configuration {
        roots: vec![directory.path().into()],
        optical_discs: false,
        detector: "/missing-test-detector".into(),
        iso_inspector: "/missing-test-inspector".into(),
        ..Configuration::default()
    };
    let mut scanner = Scanner::default();
    let snapshot = scanner.scan(&configuration, Ok(Vec::new()));
    assert_eq!(snapshot.games.len(), 1);
    assert!(!snapshot.games[0].available);
    assert!(snapshot.games[0].unsafe_manifest);
    assert!(discovery::save_override(&snapshot.games[0], Some(PS2_PLATFORM)).is_err());
    std::fs::remove_file(path).unwrap();
    assert!(scanner
        .scan(&configuration, Ok(Vec::new()))
        .games
        .is_empty());
}

#[test]
fn ps3_folders_group_their_contents_into_one_launchable_title() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let folder = root.join("PS3 game");
    std::fs::create_dir_all(folder.join("PS3_GAME/USRDIR")).unwrap();
    for marker in super::media::PS3_MARKERS {
        stable_file(&folder.join(marker), "synthetic marker");
    }
    let (candidates, _) = media::candidates(&[root]);
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].0, folder);
    assert_eq!(
        detector::detect(&folder, &Configuration::default())
            .unwrap()
            .platform
            .as_deref(),
        Some("ps3")
    );
}

#[test]
fn experimental_and_machine_specific_profiles_require_explicit_configuration() {
    for identifier in ["ps4", "vita", "xbox360", "switch", "arcade", "dos", "amiga"] {
        let platform = catalog::platform(identifier).unwrap();
        assert!(!Engine::for_platform(platform).enabled);
    }
    assert!(Engine::for_platform(catalog::platform(PS2_PLATFORM).unwrap()).enabled);
}

#[test]
fn shipped_emulator_configuration_is_valid() {
    let configuration: Configuration =
        toml::from_str(include_str!("../../../config/emulators.toml")).unwrap();
    let configuration = configuration.validate().unwrap();
    assert!(configuration
        .engine(catalog::platform(PS2_PLATFORM).unwrap())
        .disc_arguments
        .is_some());
}

#[test]
fn multiple_cue_files_preserve_audio_and_reject_external_text_references() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    stable_file(&root.join("data.bin"), "data");
    stable_file(&root.join("audio.bin"), "audio");
    let cue = root.join("game.cue");
    let contents = "FILE \"data.bin\" BINARY\n TRACK 01 MODE2/2352\n INDEX 01 00:00:00\nFILE \"audio.bin\" BINARY\n TRACK 02 AUDIO\n INDEX 01 00:00:00\n";
    stable_file(&cue, contents);
    let inspected = media::inspect(&cue, &root).unwrap();
    assert_eq!(inspected.dependencies.len(), 2);
    assert_eq!(inspected.probe, root.join("data.bin"));
    stable_file(&cue, &format!("CDTEXTFILE \"/etc/passwd\"\n{contents}"));
    assert!(media::inspect(&cue, &root).is_err());
}

#[test]
fn physical_ps1_selects_a_disc_capable_backend_independently_of_file_backend() {
    let engine = Engine::for_platform(catalog::platform("ps1").unwrap());
    assert_eq!(engine.program_for(false), "retroarch");
    assert_eq!(engine.program_for(true), "duckstation-qt");
    assert!(engine
        .disc_arguments
        .unwrap()
        .contains(&catalog::DEVICE_PLACEHOLDER.to_string()));
}

#[test]
fn gdi_groups_quoted_tracks_and_rejects_mismatched_counts_and_unsafe_paths() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    stable_file(&root.join("Data track.bin"), "synthetic track");
    let descriptor = root.join("game.gdi");
    stable_file(&descriptor, "1\n1 0 4 2352 \"Data track.bin\" 0\n");
    let inspected = media::inspect(&descriptor, &root).unwrap();
    assert_eq!(inspected.probe, descriptor);
    assert_eq!(inspected.dependencies, vec![root.join("Data track.bin")]);
    assert_eq!(media::candidates(&[root.clone()]).0.len(), 1);
    stable_file(&descriptor, "2\n1 0 4 2352 \"Data track.bin\" 0\n");
    assert!(media::inspect(&descriptor, &root).is_err());
    stable_file(&descriptor, "1\n1 0 4 2352 /etc/passwd 0\n");
    assert!(media::inspect(&descriptor, &root).is_err());
}

#[test]
fn per_game_engine_replaces_platform_defaults_and_keeps_shared_environment() {
    let mut configuration = Configuration::default();
    let identifier = discovery::identifier(std::path::Path::new("/Games/fixture.iso"));
    let platform = catalog::platform(PS2_PLATFORM).unwrap();
    let mut engine = Engine::for_platform(platform);
    engine.program = TEST_PROGRAM.into();
    configuration.games.insert(identifier.clone(), engine);
    configuration
        .environment
        .insert("DRI_PRIME".into(), "test-arc".into());
    let configuration = configuration.validate().unwrap();
    assert_eq!(
        configuration.engine_for(platform, &identifier).program,
        TEST_PROGRAM
    );
    assert_eq!(
        configuration.engine_for(platform, &identifier).environment["DRI_PRIME"],
        "test-arc"
    );
    assert_ne!(
        configuration.engine_for(platform, "different").program,
        TEST_PROGRAM
    );
}

#[test]
fn split_wbfs_tracks_parts_and_rejects_gaps() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let image = root.join("game.wbfs");
    stable_file(&image, "main image");
    stable_file(&image.with_extension("wbf1"), "first part");
    let inspected = media::inspect(&image, &root).unwrap();
    assert_eq!(inspected.dependencies, vec![image.with_extension("wbf1")]);
    stable_file(&image.with_extension("wbf3"), "third part");
    assert!(media::inspect(&image, &root).is_err());
}

#[test]
fn playlist_detects_every_disc_and_rejects_cross_platform_and_unknown_members() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let first = root.join("first.iso");
    let second = root.join("second.iso");
    stable_file(&first, "fixture");
    stable_file(&second, "fixture");
    let playlist = root.join("collection.m3u");
    stable_file(&playlist, "first.iso\nsecond.iso\n");
    let program = root.join("detector");
    let detector_output = |second_system: &str| {
        format!("#!/bin/sh\ncase \"$2\" in *first.iso) printf '%s' '{}' ;; *) printf '%s' '{}' ;; esac\n", output("Sony PlayStation 2", "Disc Image"), output(second_system, "Disc Image"))
    };
    std::fs::write(&program, detector_output("Sony PlayStation")).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let configuration = Configuration {
        detector: program.display().to_string(),
        iso_inspector: "/missing-inspector".into(),
        ..Configuration::default()
    };
    let inspected = media::inspect(&playlist, &root).unwrap();
    assert!(detector::detect_media(&inspected, &configuration)
        .unwrap_err()
        .contains("different platforms"));
    std::fs::write(&program, detector_output("ISO 9660")).unwrap();
    assert!(detector::detect_media(&inspected, &configuration).is_err());
    std::fs::write(&program, detector_output("Sony PlayStation 2")).unwrap();
    assert_eq!(
        detector::detect_media(&inspected, &configuration)
            .unwrap()
            .platform
            .as_deref(),
        Some(PS2_PLATFORM)
    );
}

#[test]
fn readiness_reports_missing_firmware_and_bounded_opt_in_versions() {
    let platform = catalog::platform(PS2_PLATFORM).unwrap();
    let mut engine = Engine::for_platform(platform);
    engine.program = "/usr/bin/printf".into();
    engine.version_arguments = Some(vec!["%s".into(), "test version".into()]);
    engine.requires = vec!["/missing-test-firmware".into()];
    let mut configuration = Configuration::default();
    configuration.engines.insert(PS2_PLATFORM.into(), engine);
    let report = super::readiness::reports(&configuration)
        .into_iter()
        .find(|report| report.platform == PS2_PLATFORM)
        .unwrap();
    assert!(report.executable);
    assert_eq!(report.version.as_deref(), Some("test version"));
    assert_eq!(report.missing_requirements, vec!["/missing-test-firmware"]);
}
