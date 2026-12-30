use crate::catalog::Tool;
use std::fmt::Write as _;

/// The systems with their files: a label and a file name each.
type Files = Vec<(&'static str, Vec<(&'static str, String)>)>;

/// The files BuildWiz makes for an app. `archive` names the ZIP or tar archive
/// of a system, because some apps had other names before.
fn built_files(name: &str, archive: impl Fn(&str, &str) -> String) -> Files {
    let file = |end: &str| format!("{}-{end}", name.to_lowercase());
    let zip = |system, target| ("ZIP", format!("{}.zip", archive(system, target)));
    let tar = |label, system, target| (label, format!("{}.tar.gz", archive(system, target)));
    vec![
        ewz(name),
        (
            "Windows x64",
            vec![
                ("Setup", file("windows-x64-setup.exe")),
                zip("windows-x64", "x86_64-pc-windows-msvc"),
            ],
        ),
        (
            "Windows ARM64",
            vec![
                ("Setup", file("windows-arm64-setup.exe")),
                zip("windows-arm64", "aarch64-pc-windows-msvc"),
            ],
        ),
        (
            "macOS",
            vec![
                ("DMG", file("macos-universal.dmg")),
                ("PKG", file("macos-universal.pkg")),
                tar(
                    "Apple silicon archive",
                    "macos-apple-silicon",
                    "aarch64-apple-darwin",
                ),
                tar("Intel archive", "macos-intel", "x86_64-apple-darwin"),
            ],
        ),
        (
            "Linux x64",
            vec![
                ("DEB", file("linux-x64.deb")),
                ("RPM", file("linux-x64.rpm")),
                ("AppImage", file("linux-x64.AppImage")),
                tar("Archive", "linux-x64", "x86_64-unknown-linux-gnu"),
            ],
        ),
        (
            "Linux ARM64",
            vec![
                ("DEB", file("linux-arm64.deb")),
                ("RPM", file("linux-arm64.rpm")),
                ("AppImage", file("linux-arm64.AppImage")),
                tar("Archive", "linux-arm64", "aarch64-unknown-linux-gnu"),
            ],
        ),
    ]
}

fn ewz(name: &str) -> (&'static str, Vec<(&'static str, String)>) {
    let platform = match name {
        "ShellWiz" => "Windows 11 x64 preview with [ExeWiz](../exewiz/#install)",
        "FileWiz" | "KeyWiz" => {
            "Windows 11 x64 or ARM64 and Linux x64 with [ExeWiz](../exewiz/#install)"
        }
        _ => "Supported systems with [ExeWiz](../exewiz/#install)",
    };
    (platform, vec![("Setup .ewz", format!("{name}-Setup.ewz"))])
}

fn manifest_name(tool: &Tool) -> &'static str {
    if tool.slug == "spacewiz" {
        "SHA256SUMS.txt"
    } else {
        "SHA256SUMS"
    }
}

/// ZipWiz also has the command alone, and calls its Windows ZIP portable.
fn zipwiz_files() -> Files {
    let mut files = built_files("ZipWiz", |system, _| match system.strip_prefix("windows") {
        Some(_) => format!("zipwiz-{system}-portable"),
        None => format!("zipwiz-{system}"),
    });
    for (platform, list) in &mut files {
        let systems: &[(&str, &str)] = match *platform {
            "Windows x64" => &[("CLI ZIP", "windows-x64-cli.zip")],
            "Windows ARM64" => &[("CLI ZIP", "windows-arm64-cli.zip")],
            "macOS" => &[
                ("Apple silicon CLI", "macos-apple-silicon-cli.tar.gz"),
                ("Intel CLI", "macos-intel-cli.tar.gz"),
            ],
            "Linux x64" => &[("CLI archive", "linux-x64-cli.tar.gz")],
            "Linux ARM64" => &[("CLI archive", "linux-arm64-cli.tar.gz")],
            _ => &[],
        };
        list.extend(
            systems
                .iter()
                .map(|(label, end)| (*label, format!("zipwiz-{end}"))),
        );
    }
    files
}

pub fn online_installer(tool: &Tool) -> String {
    // StartWiz is a web directory. Its own package contains an archived picker.
    let directory = tool.slug == "startwiz";
    let setup = if directory {
        crate::catalog::TOOLS
            .iter()
            .find(|entry| entry.slug == "storewiz")
            .expect("StoreWiz belongs in the installer catalog")
    } else {
        tool
    };
    let name = setup.name;
    let base = format!("{}/releases/download/{}", setup.source(), setup.release);
    let manifest = manifest_name(setup);
    let details = match tool.slug {
        "startwiz" => {
            "Use the [native StoreWiz installer](../storewiz/#install) on a new computer. StoreWiz needs internet access to install the apps you select."
        }
        "shellwiz" => {
            "The package opens an offline preview on Windows 11 x64 only. Use the Windows ZIP for Setup or choose a Linux package below."
        }
        "filewiz" | "keywiz" => {
            "Choose a package for Windows 11 x64 or ARM64, or Linux x64. See the table below for native downloads."
        }
        _ => {
            "For a native installer or portable archive, choose your operating system and processor below."
        }
    };
    let alternative = match tool.slug {
        "startwiz" | "shellwiz" => "",
        "mailwiz" | "keywiz" => {
            " To install several apps, enable previews in [StoreWiz](../storewiz/#quick-start) and review the selection."
        }
        _ => " To install several apps, use [StoreWiz](../storewiz/#quick-start).",
    };
    format!(
        r#"<div class="online-installer">

<strong>Get {name} {version}</strong>

{details}{alternative}

Compare the checksum for `{name}-Setup.ewz` with the manifest, then open the package in [ExeWiz](../exewiz/#install).

<p class="actions">
  <a class="primary" href="{base}/{name}-Setup.ewz">Download {name} Setup .ewz</a>
  <a href="{base}/{manifest}">{name} SHA-256 manifest</a>
</p>

</div>"#,
        version = setup.status()
    )
}

pub fn released(tool: &Tool) -> String {
    let version = tool.release.trim_start_matches('v');
    let files = match tool.slug {
        "spacewiz" => built_files(tool.name, |_, target| format!("spacewiz-{target}")),
        "searchwiz" => built_files(tool.name, |system, _| {
            let portable = if system.starts_with("windows") {
                "-portable"
            } else {
                ""
            };
            format!("searchwiz-{system}{portable}")
        }),
        "zipwiz" => zipwiz_files(),
        "contextwiz" => vec![
            ewz(tool.name),
            (
                "Windows x64",
                vec![("Portable ZIP", "contextwiz-windows-x64.zip".into())],
            ),
            (
                "macOS 12 or later",
                vec![
                    (
                        "Apple silicon archive",
                        "contextwiz-macos-apple-silicon.tar.gz".into(),
                    ),
                    ("Intel archive", "contextwiz-macos-intel.tar.gz".into()),
                ],
            ),
            (
                "Linux x64",
                vec![("Archive", "contextwiz-linux-x64.tar.gz".into())],
            ),
            (
                "Developers",
                vec![
                    ("Rust crate", format!("contextwiz-{version}.crate")),
                    ("Product icons", format!("contextwiz-icons-{version}.zip")),
                ],
            ),
        ],
        "notewiz" | "termwiz" | "mailwiz" => {
            let archive = if tool.slug == "mailwiz" {
                tool.name
            } else {
                tool.slug
            };
            let mut files = built_files(tool.name, |system, _| format!("{archive}-{system}"));
            files.push((
                "Windows PowerShell",
                vec![("install.ps1", "install.ps1".into())],
            ));
            files.push((
                "macOS and Linux shell",
                vec![("install.sh", "install.sh".into())],
            ));
            files
        }
        "mcpwiz" => {
            let mut files =
                built_files(tool.name, |_, target| format!("mcpwiz-{version}-{target}"));
            files.push((
                "Claude Desktop",
                vec![("MCP Bundle", format!("mcpwiz-{version}.mcpb"))],
            ));
            files
        }
        "copywiz" | "storewiz" | "sortwiz" | "bootwiz" => {
            built_files(tool.name, |system, _| format!("{}-{system}", tool.slug))
        }
        "shellwiz" | "filewiz" | "keywiz" => return desktop_packages(tool),
        "designwiz" => return design_downloads(tool),
        "loginwiz" | "buildwiz" | "corewiz" | "startwiz" | "docwiz" | "exewiz" => {
            return String::new();
        }
        _ => return with_commands(tool),
    };
    download_table(tool, &files)
}

fn desktop_packages(tool: &Tool) -> String {
    let tag = tool.release;
    let source = tool.source();
    let base = format!("{source}/releases/download/{tag}");
    let name = tool.name;
    let slug = tool.slug;
    let archive = format!("{name}-windows-x64.zip");
    let mut files = vec![ewz(name)];
    if slug == "shellwiz" {
        files.push(("Windows 11 x64", vec![("ZIP", archive.clone())]));
        files.push((
            "Linux x64",
            vec![
                ("DEB", "shellwiz-linux-x64.deb".into()),
                ("RPM", "shellwiz-linux-x64.rpm".into()),
                ("Arch Linux", "shellwiz-linux-x64.pkg.tar.zst".into()),
            ],
        ));
    } else {
        for (platform, cpu) in [("Windows 11 x64", "x64"), ("Windows 11 ARM64", "arm64")] {
            files.push((
                platform,
                vec![
                    ("Setup", format!("{slug}-windows-{cpu}-setup.exe")),
                    ("ZIP", format!("{name}-windows-{cpu}.zip")),
                ],
            ));
        }
        files.push((
            "Linux x64",
            vec![
                ("DEB", format!("{slug}-linux-x64.deb")),
                ("RPM", format!("{slug}-linux-x64.rpm")),
                ("AppImage", format!("{slug}-linux-x64.AppImage")),
                ("Archive", format!("{name}-linux-x64.tar.gz")),
            ],
        ));
    }
    let label = if slug == "keywiz" {
        "Preview"
    } else {
        "Release"
    };
    let table = table(&base, &files);
    format!(
        "[{label} {tag}]({source}/releases/tag/{tag}) · [SHA-256 manifest]({base}/SHA256SUMS)\n\n{table}\n\
         On Linux, use `sha256sum` with the downloaded filename. On Windows, compare the PowerShell result with the entry for your file in the manifest. Extract the entire ZIP.\n\n\
         ```powershell\nGet-FileHash -Algorithm SHA256 -LiteralPath .\\{archive}\n```\n"
    )
}

fn design_downloads(tool: &Tool) -> String {
    let tag = tool.release;
    let version = tag.trim_start_matches('v');
    let source = tool.source();
    let base = format!("{source}/releases/download/{tag}");
    format!(
        "[Setup with ExeWiz]({base}/DesignWiz-Setup.ewz) · [Offline gallery ZIP]({base}/DesignWiz-gallery-{version}.zip) · \
         [npm package]({base}/batchrouter-designwiz-{version}.tgz) · \
         [Wiz Sunset icon pack]({base}/Wiz-Sunset-{version}.zip) · \
         [SHA-256 manifest]({base}/SHA256SUMS) · [Release notes]({source}/releases/tag/{tag})\n"
    )
}

fn table(base: &str, files: &Files) -> String {
    let mut markdown = "| Platform | Downloads |\n| --- | --- |\n".to_owned();
    for (platform, files) in files {
        let links = files
            .iter()
            .map(|(name, file)| format!("[{name}]({base}/{file})"))
            .collect::<Vec<_>>();
        writeln!(markdown, "| {platform} | {} |", links.join(" · ")).expect("write to string");
    }
    markdown
}

fn download_table(tool: &Tool, files: &Files) -> String {
    let tag = tool.release;
    let source = tool.source();
    let base = format!("{source}/releases/download/{tag}");
    let first = |system: &str| {
        let row = files
            .iter()
            .find(|(platform, _)| platform.starts_with(system));
        &row.expect("every app here has files for this system").1[0].1
    };
    let (windows_file, mac_file, linux_file) = (first("Windows"), first("macOS"), first("Linux"));
    let manifest = manifest_name(tool);
    let table = table(&base, files);
    format!(
        "[Release {tag}]({source}/releases/tag/{tag}) · [SHA-256 manifest]({base}/{manifest})\n\n\
         {table}\n### Verify a download {{#verify-download}}\n\n\
         Run the line for your OS in the download folder, using the filename you actually downloaded. Compare the full result with the entry for that filename in the manifest. Re-download any file whose checksum differs.\n\n\
         **Windows (PowerShell)**\n\n```powershell\nGet-FileHash -Algorithm SHA256 .\\{windows_file}\n```\n\n\
         **macOS**\n\n```sh\nshasum -a 256 ./{mac_file}\n```\n\n\
         **Linux**\n\n```sh\nsha256sum ./{linux_file}\n```\n"
    )
}

/// The apps whose main use is a command, with the script that installs only that.
fn with_commands(tool: &Tool) -> String {
    let command = tool.command;
    let name = tool.name;
    let slug = tool.slug;
    let tag = tool.release;
    let version = tag.trim_start_matches('v');
    let base = format!("{}/releases/download/{tag}", tool.source());
    let mut files = built_files(name, |_, target| format!("{slug}-{version}-{target}"));
    if slug == "apiwiz" {
        // An installed AppImage looks for updates under the name it had from the start.
        for (label, file) in files.iter_mut().flat_map(|(_, list)| list) {
            if *label == "AppImage" {
                let cpu = if file.contains("arm64") {
                    "aarch64"
                } else {
                    "x86_64"
                };
                *file = format!("apiwiz-{version}-{cpu}-unknown-linux-gnu.AppImage");
            }
        }
    }
    let table = download_table(tool, &files);
    // Only these two have the app in their archive for macOS.
    let mac_archive = if matches!(slug, "diskwiz" | "apiwiz") {
        format!("The archives have `{name}.app` with the commands inside.")
    } else {
        "The archives have the commands only.".to_owned()
    };
    format!(
        "The Windows setup, DEB and RPM put {name} in the app menu and `{command}` on your PATH. \
         On macOS, the disk image and the package have the app, and the package also puts the commands on your PATH. {mac_archive}\n\n\
         To install only the commands, use a script. It selects the files for your system and verifies their SHA-256. \
         Download [install.ps1]({base}/install.ps1) for Windows or [install.sh]({base}/install.sh) \
         for macOS and Linux. Compare the script's checksum with the release manifest before running it.\n\n\
         **Windows (PowerShell)**\n\n\
         <div data-install-command data-wiz-product=\"{slug}\" data-wiz-os=\"windows\" data-wiz-method=\"script\">\n\n```powershell\npowershell -NoProfile -ExecutionPolicy Bypass -File .\\install.ps1 {tag}\n& \"$env:LOCALAPPDATA\\{name}\\{command}.exe\" --version\n$env:PATH = \"$env:LOCALAPPDATA\\{name};$env:PATH\"\n```\n\n</div>\n\n\
         **macOS or Linux (terminal)**\n\n\
         <div data-install-command data-wiz-product=\"{slug}\" data-wiz-os=\"cross-platform\" data-wiz-method=\"script\">\n\n```sh\nsh ./install.sh {tag}\n\"${{XDG_BIN_HOME:-$HOME/.local/bin}}/{command}\" --version\nexport PATH=\"${{XDG_BIN_HOME:-$HOME/.local/bin}}:$PATH\"\n```\n\n</div>\n\n\
         The last line adds the installation directory to PATH for the current terminal.\n\n\
         Launch `{command} desktop` from a graphical session. Keep companion files with the executable when using an archive.\n\n{table}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::TOOLS;
    use std::fs;

    #[test]
    fn guides_offer_the_matching_setup_and_manifest_for_supported_apps() {
        let installable = [
            "spacewiz",
            "searchwiz",
            "copywiz",
            "zipwiz",
            "grepwiz",
            "hashwiz",
            "watchwiz",
            "benchwiz",
            "taskwiz",
            "diskwiz",
            "bootwiz",
            "contextwiz",
            "notewiz",
            "sortwiz",
            "apiwiz",
            "mcpwiz",
            "shellwiz",
            "filewiz",
            "keywiz",
            "termwiz",
            "mailwiz",
        ];
        let store = TOOLS.iter().find(|t| t.slug == "storewiz").unwrap();
        for tool in TOOLS {
            let guide = fs::read_to_string(format!("guides/{}.md", tool.slug)).unwrap();
            let online = tool.slug == "startwiz" || installable.contains(&tool.slug);
            assert_eq!(
                guide.contains("{{online-installer}}"),
                online,
                "{}",
                tool.name
            );
            if online {
                let installer = online_installer(tool);
                assert_eq!(installer.matches(".ewz\"").count(), 1);
                let expected = if tool.slug == "startwiz" { store } else { tool };
                let base = format!(
                    "{}/releases/download/{}",
                    expected.source(),
                    expected.release
                );
                let name = expected.name;
                let manifest = if name == "SpaceWiz" {
                    "SHA256SUMS.txt"
                } else {
                    "SHA256SUMS"
                };
                for file in [format!("{name}-Setup.ewz"), manifest.to_owned()] {
                    let url = format!("{base}/{file}");
                    assert!(installer.contains(&format!(r#"href="{url}""#)), "{url}");
                    assert!(released(expected).contains(&url), "{url}");
                }
                assert!(!installer.contains("StartWiz-Setup"));
                if tool.slug == "shellwiz" {
                    assert!(installer.contains("Windows 11 x64 only"));
                    assert!(released(tool).contains("Windows 11 x64 preview"));
                }
                assert!(!released(expected).contains("Every system"));
            }
        }
    }

    #[test]
    fn contextwiz_lists_the_portable_editor_and_developer_files() {
        let tool = TOOLS.iter().find(|tool| tool.slug == "contextwiz").unwrap();
        let packages = released(tool);
        let base = "https://github.com/BatchRouter/ContextWiz/releases/download/v0.2.3/";
        let files = packages
            .split(base)
            .skip(1)
            .map(|rest| rest.split(')').next().unwrap())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            files.into_iter().collect::<Vec<_>>(),
            [
                "ContextWiz-Setup.ewz",
                "SHA256SUMS",
                "contextwiz-0.2.3.crate",
                "contextwiz-icons-0.2.3.zip",
                "contextwiz-linux-x64.tar.gz",
                "contextwiz-macos-apple-silicon.tar.gz",
                "contextwiz-macos-intel.tar.gz",
                "contextwiz-windows-x64.zip",
            ]
        );
    }

    #[test]
    fn mailwiz_keeps_preview_archives_and_excludes_internal_update_files() {
        let tool = TOOLS.iter().find(|t| t.slug == "mailwiz").unwrap();
        let packages = released(tool);
        assert!(tool.status().contains("preview"));
        for file in [
            "MailWiz-windows-arm64.zip",
            "MailWiz-linux-x64.tar.gz",
            "mailwiz-macos-universal.pkg",
            "MailWiz-Setup.ewz",
            "install.ps1",
            "install.sh",
        ] {
            assert!(
                packages.contains(&format!("/{}/{file}", tool.release)),
                "{file}"
            );
        }
        assert!(!packages.contains(".zsync"));
    }

    #[test]
    fn termwiz_offers_only_its_published_files() {
        let tool = TOOLS.iter().find(|tool| tool.slug == "termwiz").unwrap();
        let packages = released(tool);
        let base = "https://github.com/BatchRouter/TermWiz/releases/download/v0.1.5/";
        let files = packages
            .split(base)
            .skip(1)
            .map(|rest| rest.split(')').next().unwrap())
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            files.into_iter().collect::<Vec<_>>(),
            [
                "SHA256SUMS",
                "TermWiz-Setup.ewz",
                "install.ps1",
                "install.sh",
                "termwiz-linux-arm64.AppImage",
                "termwiz-linux-arm64.deb",
                "termwiz-linux-arm64.rpm",
                "termwiz-linux-arm64.tar.gz",
                "termwiz-linux-x64.AppImage",
                "termwiz-linux-x64.deb",
                "termwiz-linux-x64.rpm",
                "termwiz-linux-x64.tar.gz",
                "termwiz-macos-apple-silicon.tar.gz",
                "termwiz-macos-intel.tar.gz",
                "termwiz-macos-universal.dmg",
                "termwiz-macos-universal.pkg",
                "termwiz-windows-arm64-setup.exe",
                "termwiz-windows-arm64.zip",
                "termwiz-windows-x64-setup.exe",
                "termwiz-windows-x64.zip",
            ]
        );
    }

    #[test]
    fn short_commands_keep_the_published_archive_names() {
        for (slug, version) in [
            ("benchwiz", "0.5.4"),
            ("taskwiz", "0.3.4"),
            ("diskwiz", "0.4.1"),
            ("grepwiz", "0.3.4"),
            ("hashwiz", "0.3.4"),
            ("watchwiz", "0.3.4"),
            ("apiwiz", "0.3.4"),
        ] {
            let tool = TOOLS.iter().find(|tool| tool.slug == slug).unwrap();
            let packages = released(tool);
            for archive in [
                "x86_64-pc-windows-msvc.zip",
                "aarch64-pc-windows-msvc.zip",
                "x86_64-unknown-linux-gnu.tar.gz",
                "aarch64-unknown-linux-gnu.tar.gz",
                "aarch64-apple-darwin.tar.gz",
                "x86_64-apple-darwin.tar.gz",
            ] {
                assert!(packages.contains(&format!("/{slug}-{version}-{archive}")));
            }
            assert!(packages.contains(&format!("\\{}.exe\" --version", tool.command)));
            assert!(packages.contains(&format!("`{} desktop`", tool.command)));
        }
    }
}
