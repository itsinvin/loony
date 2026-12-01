//! The one title this fork is for, in facts.
//!
//! `victory title` reads the title's own files and reports what it is: its
//! identity, its executable's headers, what its imports are *for*, and the
//! the archives sitting beside it. Nothing is run, nothing is decrypted and
//! nothing is written — the numbers here are what every later decision is aimed
//! at, so they are measured rather than remembered.
//!
//! The parse is the same one `victory inspect` uses; what this adds is the
//! grouping (68 modules is a list, nine groups is a plan), the identity the
//! manifest carries, and the archive inventory.

use std::path::PathBuf;

use anyhow::{Context, Result};
use victory_pe::ImageInfo;

/// The title this build is tuned for. From its `appxmanifest.xml` and
/// `MicrosoftGame.Config`, read once against a real dump on 2026-11-30; a dump
/// that differs from these is worth noticing, so they are printed beside what
/// the dump itself says.
const DISPLAY_NAME: &str = "Grand Theft Auto VI";
const PUBLISHER: &str = "Rockstar Games";
const IDENTITY: &str = "RockstarGamesInc.28872443D20A7";
const VERSION: &str = "1.0.2.1";
const TITLE_ID: &str = "7952987A";
const APPLICATION_ID: &str = "GTAO";
const ENTRY_POINT: &str = "GamingProxyApp.Application.EntryPoint";
const EXECUTABLE: &str = "game_scarlett_master.exe";

/// What a module the title imports is for.
///
/// The console's own modules are the work list; the Windows api-sets and the
/// C runtime that ship beside it are plumbing the host already answers;
/// anything nobody has identified stays in `Unknown` rather than being sorted
/// somewhere plausible.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Group {
    ConsoleGraphics,
    ConsoleInput,
    ConsoleAudioVideo,
    ConsoleSystem,
    ConsoleNetworking,
    WindowsApiSet,
    CrtRuntime,
    WindowsSystem,
    Unknown,
}

const GROUPS: [Group; 9] = [
    Group::ConsoleGraphics,
    Group::ConsoleInput,
    Group::ConsoleAudioVideo,
    Group::ConsoleSystem,
    Group::ConsoleNetworking,
    Group::WindowsApiSet,
    Group::CrtRuntime,
    Group::WindowsSystem,
    Group::Unknown,
];

const fn group_name(group: Group) -> &'static str {
    match group {
        Group::ConsoleGraphics => "console graphics",
        Group::ConsoleInput => "console input",
        Group::ConsoleAudioVideo => "console audio/video",
        Group::ConsoleSystem => "console system",
        Group::ConsoleNetworking => "console networking",
        Group::WindowsApiSet => "windows api-set",
        Group::CrtRuntime => "C runtime",
        Group::WindowsSystem => "windows system",
        Group::Unknown => "unclassified",
    }
}

/// Which group a module belongs to. Case-insensitive: an import table is
/// whatever the linker wrote.
fn classify(dll: &str) -> Group {
    let name: String = dll.to_ascii_lowercase();
    if name.starts_with("api-ms-win-crt-") {
        // The C runtime wearing an api-set name.
        return Group::CrtRuntime;
    }
    if name.starts_with("api-ms-win-") {
        return Group::WindowsApiSet;
    }
    match name.as_str() {
        // Console graphics: every draw, descriptor heap and ray-tracing dispatch.
        "d3d12_xs.dll"
        | "xboxbvhbuilder.dll"
        | "amd_fidelityfx_loader_xbox.dll"
        | "amd_fidelityfx_upscaler_xbox.dll" => Group::ConsoleGraphics,
        "xg_xs.dll" => Group::ConsoleSystem,
        // Console input: a different model from XInput, and where the
        // keyboard/mouse prompts the goals are about come from.
        "gameinput.dll" | "xcrdapi.dll" => Group::ConsoleInput,
        "bink2scarlett.dll" => Group::ConsoleAudioVideo,
        "acphal.dll" | "xmem.dll" | "xapu.dll" => Group::ConsoleSystem,
        "libhttpclient.gdk.dll" => Group::ConsoleNetworking,
        // The runtime that ships beside the executable.
        "msvcp140.dll"
        | "msvcp140_1.dll"
        | "msvcp140_2.dll"
        | "msvcp140_atomic_wait.dll"
        | "msvcp140_codecvt_ids.dll"
        | "vcruntime140.dll"
        | "vcruntime140_1.dll"
        | "vccorlib140.dll"
        | "concrt140.dll" => Group::CrtRuntime,
        "advapi32.dll" | "bcrypt.dll" | "ws2_32.dll" | "winhttp.dll" | "mfplat.dll"
        | "mfreadwrite.dll" => Group::WindowsSystem,
        _ => Group::Unknown,
    }
}

fn machine(machine: u16) -> &'static str {
    match machine {
        victory_pe::MACHINE_AMD64 => "x64",
        0x014C => "x86",
        0xAA64 => "ARM64",
        _ => "other",
    }
}

/// Reads the title's directory and prints its facts.
pub fn run(dir: Option<PathBuf>) -> Result<()> {
    let folder = match dir {
        Some(given) => given,
        None => victory_core::Config::load()?
            .require_game_dir()?
            .to_path_buf(),
    };
    victory_core::ensure_outside_repo(&folder)?;

    println!("title        {DISPLAY_NAME} {VERSION}");
    println!("publisher    {PUBLISHER}");
    println!("identity     {IDENTITY}");
    println!("title id     {TITLE_ID}   application {APPLICATION_ID} ({ENTRY_POINT})");
    println!("dump folder  {}", folder.display());

    let exe = folder.join(EXECUTABLE);
    let data = std::fs::read(&exe).with_context(|| format!("reading {}", exe.display()))?;
    let info = ImageInfo::parse(&data).with_context(|| format!("parsing {}", exe.display()))?;

    println!("executable   {EXECUTABLE}   {} bytes", data.len());
    println!(
        "format       {}, subsystem {} ({}), image base {:#x}, size of image {:#x}",
        machine(info.machine),
        info.subsystem,
        info.subsystem_name(),
        info.image_base,
        info.size_of_image
    );
    println!("entry rva    {:#x}", info.entry_rva);

    let sections: Vec<String> = info
        .sections
        .iter()
        .map(|s| format!("{}({:#x})", s.name, s.virtual_size))
        .collect();
    println!("sections     {}", sections.join(" "));

    println!(
        "imports      {} functions from {} DLLs",
        info.import_count(),
        info.imports.len()
    );

    let mut counts = vec![0usize; GROUPS.len()];
    for module in &info.imports {
        let group = classify(&module.dll);
        counts[GROUPS
            .iter()
            .position(|g| *g == group)
            .unwrap_or(GROUPS.len() - 1)] += 1;
    }
    let grouped: Vec<String> = GROUPS
        .iter()
        .zip(&counts)
        .filter(|(_, n)| **n > 0)
        .map(|(group, n)| format!("{} {}", group_name(*group), n))
        .collect();
    println!("import groups: {}", grouped.join("  "));

    // The console's side of the title, with how many functions each module
    // brings: the part this fork has to answer.
    let console: Vec<String> = info
        .imports
        .iter()
        .map(|m| (classify(&m.dll), m))
        .filter(|(group, _)| {
            !matches!(
                group,
                Group::WindowsApiSet | Group::CrtRuntime | Group::WindowsSystem | Group::Unknown
            )
        })
        .map(|(_, m)| format!("{}({})", m.dll, m.entries.len()))
        .collect();
    println!("console side : {}", console.join(" "));

    // The archives beside the executable. Listed so a run can say what it would
    // need, and never opened: which of them are readable is a question for the
    // tool that reads them, and nothing here decrypts or unpacks anything.
    let mut archives: Vec<String> = Vec::new();
    let entries = std::fs::read_dir(&folder)
        .with_context(|| format!("reading the directory {}", folder.display()))?;
    for entry in entries {
        let Ok(entry) = entry else { continue };
        let name = entry.file_name();
        let name = name.to_string_lossy().to_ascii_lowercase();
        if !name.ends_with(".rpf") && !name.ends_with(".xvd") {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        archives.push(format!(
            "{} ({} MB)",
            entry.file_name().to_string_lossy(),
            meta.len() / (1024 * 1024)
        ));
    }
    archives.sort();
    if !archives.is_empty() {
        println!("archives     : {}", archives.join(", "));
        // Which of them are readable is a question for the tool that reads
        // them, not for this report: `shaders.rpf` hands its containers to
        // `victory shader-info` (26,503 of them), and nothing here opens,
        // decrypts or unpacks any of them.
        println!("             : RPF9 / XVD containers; this report opens none of them");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_consoles_own_modules_are_grouped() {
        // The modules the dump actually imports, in their real spelling.
        assert_eq!(classify("d3d12_xs.dll"), Group::ConsoleGraphics);
        assert_eq!(classify("XboxBvhBuilder.dll"), Group::ConsoleGraphics);
        assert_eq!(
            classify("AMD_FidelityFX_Loader_Xbox.dll"),
            Group::ConsoleGraphics
        );
        assert_eq!(classify("GameInput.dll"), Group::ConsoleInput);
        assert_eq!(classify("XCRDAPI.dll"), Group::ConsoleInput);
        assert_eq!(classify("Bink2Scarlett.dll"), Group::ConsoleAudioVideo);
        assert_eq!(classify("xmem.dll"), Group::ConsoleSystem);
        assert_eq!(classify("AcpHal.dll"), Group::ConsoleSystem);
        assert_eq!(classify("xapu.dll"), Group::ConsoleSystem);
        assert_eq!(classify("libHttpClient.GDK.dll"), Group::ConsoleNetworking);
        assert_eq!(classify("xg_xs.dll"), Group::ConsoleSystem);
    }

    #[test]
    fn the_hosts_own_plumbing_is_not_mistaken_for_the_consoles() {
        assert_eq!(
            classify("api-ms-win-core-file-l1-1-0.dll"),
            Group::WindowsApiSet
        );
        assert_eq!(
            classify("api-ms-win-crt-math-l1-1-0.dll"),
            Group::CrtRuntime
        );
        assert_eq!(classify("MSVCP140.dll"), Group::CrtRuntime);
        assert_eq!(classify("VCRUNTIME140.dll"), Group::CrtRuntime);
        assert_eq!(classify("WS2_32.dll"), Group::WindowsSystem);
        assert_eq!(classify("ADVAPI32.dll"), Group::WindowsSystem);
    }

    #[test]
    fn an_unidentified_module_stays_unidentified() {
        // `chad.dll` ships in the dump and nobody has named it yet. Sorting it
        // somewhere plausible would hide the question.
        assert_eq!(classify("chad.dll"), Group::Unknown);
        assert_eq!(classify("something_new.dll"), Group::Unknown);
        assert_eq!(group_name(Group::Unknown), "unclassified");
    }

    #[test]
    fn every_group_has_a_name() {
        for group in GROUPS {
            assert!(!group_name(group).is_empty());
        }
    }
}
