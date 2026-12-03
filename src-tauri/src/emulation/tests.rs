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

#[test]
fn jobs_reject_duplicates_cancel_and_allow_a_subsequent_operation() {
    use super::jobs::{Jobs, Phase};
    let jobs = std::sync::Arc::new(Jobs::default());
    let job = jobs.begin("fixture", "verification").unwrap();
    assert!(jobs.begin("second", "import").is_err());
    job.progress(4, Some(8), "reading");
    assert_eq!(jobs.status().completed_bytes, 4);
    jobs.cancel();
    assert!(job.check().is_err());
    job.finish(Err("Operation cancelled".into()));
    assert!(matches!(jobs.status().phase, Phase::Cancelled));
    let next = jobs.begin("second", "verification").unwrap();
    next.finish(Ok("done".into()));
    assert!(matches!(jobs.status().phase, Phase::Completed));
    drop(jobs.begin("third", "import").unwrap());
    assert!(matches!(jobs.status().phase, Phase::Failed));
}

#[test]
fn content_digests_match_copies_but_preserve_revisions_and_dependency_boundaries() {
    let directory = tempfile::tempdir().unwrap();
    let first = directory.path().join("first.iso");
    let copy = directory.path().join("copy.iso");
    stable_file(&first, "identical content");
    stable_file(&copy, "identical content");
    let jobs = std::sync::Arc::new(super::jobs::Jobs::default());
    let job = jobs.begin("fixture", "verification").unwrap();
    let original = super::verification::digest(&[first.clone()], &job).unwrap();
    assert_eq!(
        original,
        super::verification::digest(&[copy.clone()], &job).unwrap()
    );
    stable_file(&copy, "different revision");
    assert_ne!(
        original,
        super::verification::digest(&[copy.clone()], &job).unwrap()
    );
    stable_file(&first, "ab");
    stable_file(&copy, "c");
    let grouped = super::verification::digest(&[first.clone(), copy.clone()], &job).unwrap();
    stable_file(&first, "a");
    stable_file(&copy, "bc");
    assert_ne!(
        grouped,
        super::verification::digest(&[first, copy], &job).unwrap()
    );
    jobs.cancel();
    assert!(super::verification::digest(&[directory.path().join("copy.iso")], &job).is_err());
}

fn test_optical_disc(media_type: &str) -> super::optical::Disc {
    super::optical::Disc {
        device: "/dev/sr-test-fixture".into(),
        drive: "/org/freedesktop/UDisks2/drives/fixture".into(),
        label: TEST_TITLE.into(),
        media_detected_at: 42,
        media_type: media_type.into(),
        size_bytes: 4096,
        audio_tracks: 0,
    }
}

#[test]
fn imports_choose_track_preserving_cd_reads_and_reject_encrypted_or_unknown_routes() {
    use super::import::{self, Method};
    assert_eq!(
        import::method(&test_optical_disc("optical_cd"), "ps1").unwrap(),
        Method::RawCd
    );
    assert_eq!(
        import::method(&test_optical_disc("optical_dvd"), PS2_PLATFORM).unwrap(),
        Method::DataImage
    );
    assert!(import::method(&test_optical_disc("optical_bd"), "ps3").is_err());
    assert!(import::method(&test_optical_disc("optical_dvd"), "gamecube").is_err());
    assert!(import::method(&test_optical_disc("optical_cd"), "unknown").is_err());
}

#[test]
fn imports_require_an_existing_destination_inside_a_media_root_and_hide_staging() {
    let root = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let mut configuration = Configuration {
        roots: vec![root.path().into()],
        import_directory: Some(outside.path().into()),
        ..Configuration::default()
    };
    assert!(super::import::destination(&configuration).is_err());
    configuration.import_directory = Some(root.path().into());
    assert_eq!(
        super::import::destination(&configuration).unwrap(),
        root.path().canonicalize().unwrap()
    );
    let staging = root
        .path()
        .join(format!("{}fixture", media::IMPORT_STAGING_PREFIX));
    std::fs::create_dir(&staging).unwrap();
    stable_file(&staging.join("partial.iso"), "incomplete");
    assert!(media::candidates(&[root.path().into()]).0.is_empty());
    assert!(super::import::available_space(root.path()).unwrap() > 0);
}

#[test]
fn reader_cancellation_reaps_the_started_tool_and_reports_failure() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir().unwrap();
    let program = directory.path().join("reader");
    std::fs::write(&program, "#!/bin/sh\nexec /usr/bin/sleep 10\n").unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let jobs = std::sync::Arc::new(super::jobs::Jobs::default());
    let job = jobs.begin("fixture", "import").unwrap();
    let cancellation = jobs.clone();
    let thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        cancellation.cancel();
    });
    let started = std::time::Instant::now();
    let result = super::import::run_reader(
        program.to_str().unwrap(),
        &[],
        directory.path(),
        &directory.path().join("disc.iso"),
        None,
        &job,
    );
    thread.join().unwrap();
    assert!(result.unwrap_err().contains("cancelled"));
    assert!(started.elapsed() < Duration::from_secs(2));
    job.finish(Err("cancelled".into()));
}

#[test]
fn real_ddrescue_preserves_file_bytes_and_validates_completion_map() {
    if !PathBuf::from("/usr/bin/ddrescue").exists()
        || !PathBuf::from("/usr/bin/ddrescuelog").exists()
    {
        return;
    }
    let source_directory = tempfile::tempdir().unwrap();
    let output_directory = tempfile::tempdir().unwrap();
    let source = source_directory.path().join("fixture.iso");
    let payload = vec![0x5a; 8192];
    std::fs::write(&source, &payload).unwrap();
    let mut disc = test_optical_disc("optical_dvd");
    disc.device = source;
    disc.size_bytes = payload.len() as u64;
    let jobs = std::sync::Arc::new(super::jobs::Jobs::default());
    let job = jobs.begin("fixture", "import").unwrap();
    let imported = super::import::read_disc(
        &disc,
        super::import::Method::DataImage,
        output_directory.path(),
        &job,
    )
    .unwrap();
    assert_eq!(std::fs::read(imported).unwrap(), payload);
    assert!(output_directory.path().join("disc.map").exists());
}

#[test]
fn real_toc2cue_preserves_data_and_converts_audio_endianness() {
    let program =
        std::env::var("TOC2CUE_TEST_PROGRAM").unwrap_or_else(|_| "/usr/bin/toc2cue".into());
    if !PathBuf::from(&program).exists() {
        return;
    }
    const RAW_CD_SECTOR_BYTES: usize = 2352;
    let directory = tempfile::tempdir().unwrap();
    let mut payload = vec![0x5a; RAW_CD_SECTOR_BYTES];
    for _ in 0..RAW_CD_SECTOR_BYTES / 2 {
        payload.extend([0x12, 0x34]);
    }
    std::fs::write(directory.path().join("raw-disc.bin"), &payload).unwrap();
    std::fs::write(directory.path().join("disc.toc"), "CD_ROM_XA\nTRACK MODE2_RAW\nDATAFILE \"raw-disc.bin\" 00:00:01\nTRACK AUDIO\nDATAFILE \"raw-disc.bin\" #2352 00:00:01\n").unwrap();
    let jobs = std::sync::Arc::new(super::jobs::Jobs::default());
    let job = jobs.begin("fixture", "import").unwrap();
    let cue = super::import::convert_cd(&program, directory.path(), &job).unwrap();
    let inspected = media::inspect(&cue, directory.path()).unwrap();
    assert_eq!(
        inspected.dependencies,
        vec![directory.path().join("disc.bin")]
    );
    let converted = std::fs::read(directory.path().join("disc.bin")).unwrap();
    assert_eq!(
        &converted[..RAW_CD_SECTOR_BYTES],
        &payload[..RAW_CD_SECTOR_BYTES]
    );
    assert_eq!(
        &converted[RAW_CD_SECTOR_BYTES..RAW_CD_SECTOR_BYTES + 2],
        &[0x34, 0x12]
    );
    assert!(!directory.path().join("raw-disc.bin").exists());
}

#[test]
fn ps2_cd_import_uses_logical_iso_only_when_no_audio_tracks_are_reported() {
    let mut disc = test_optical_disc("optical_cd");
    assert_eq!(
        super::import::method(&disc, PS2_PLATFORM).unwrap(),
        super::import::Method::DataImage
    );
    disc.audio_tracks = 1;
    assert!(super::import::method(&disc, PS2_PLATFORM).is_err());
}

#[test]
fn raw_cd_routes_use_real_catalogue_identifiers() {
    for identifier in ["ps1", "segacd", "saturn", "pcenginecd", "3do"] {
        assert!(catalog::platform(identifier).is_some());
        assert_eq!(
            super::import::method(&test_optical_disc("optical_cd"), identifier).unwrap(),
            super::import::Method::RawCd
        );
    }
}
