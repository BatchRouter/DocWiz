use crate::catalog::Tool;
use std::fmt::Write as _;

const SPACE: &[(&str, &[(&str, &str)])] = &[
    (
        "Windows x64",
        &[
            ("Setup", "spacewiz-windows-x64-setup.exe"),
            ("ZIP", "spacewiz-x86_64-pc-windows-msvc.zip"),
        ],
    ),
    (
        "macOS Apple Silicon",
        &[
            ("DMG", "spacewiz-macos-apple-silicon.dmg"),
            ("Archive", "spacewiz-aarch64-apple-darwin.tar.gz"),
        ],
    ),
    (
        "macOS Intel",
        &[
            ("DMG", "spacewiz-macos-intel.dmg"),
            ("Archive", "spacewiz-x86_64-apple-darwin.tar.gz"),
        ],
    ),
    (
        "Linux x64",
        &[
            ("DEB", "spacewiz-linux-x64.deb"),
            ("RPM", "spacewiz-linux-x64.rpm"),
            ("Archive", "spacewiz-x86_64-unknown-linux-gnu.tar.gz"),
        ],
    ),
];

const SEARCH: &[(&str, &[(&str, &str)])] = &[
    (
        "Windows x64",
        &[
            ("Setup", "searchwiz-windows-x64-setup.exe"),
            ("ZIP", "searchwiz-windows-x64-portable.zip"),
        ],
    ),
    (
        "macOS Apple Silicon",
        &[
            ("DMG", "searchwiz-macos-apple-silicon.dmg"),
            ("Archive", "searchwiz-macos-apple-silicon.tar.gz"),
        ],
    ),
    (
        "macOS Intel",
        &[
            ("DMG", "searchwiz-macos-intel.dmg"),
            ("Archive", "searchwiz-macos-intel.tar.gz"),
        ],
    ),
    (
        "Linux x64",
        &[
            ("DEB", "searchwiz-linux-x64.deb"),
            ("RPM", "searchwiz-linux-x64.rpm"),
            ("Archive", "searchwiz-linux-x64.tar.gz"),
        ],
    ),
];

const COPY: &[(&str, &[(&str, &str)])] = &[
    (
        "Windows x64",
        &[
            ("Setup", "copywiz-windows-x64-setup.exe"),
            ("ZIP", "copywiz-windows-x64.zip"),
        ],
    ),
    (
        "Windows ARM64",
        &[
            ("Setup", "copywiz-windows-arm64-setup.exe"),
            ("ZIP", "copywiz-windows-arm64.zip"),
        ],
    ),
    (
        "macOS Universal",
        &[
            ("DMG", "copywiz-macos-universal.dmg"),
            ("PKG", "copywiz-macos-universal.pkg"),
            ("Archive", "copywiz-macos-universal.tar.gz"),
        ],
    ),
    (
        "Linux x64",
        &[
            ("DEB", "copywiz-linux-x64.deb"),
            ("RPM", "copywiz-linux-x64.rpm"),
            ("Archive", "copywiz-linux-x64.tar.gz"),
        ],
    ),
    (
        "Linux ARM64",
        &[
            ("DEB", "copywiz-linux-arm64.deb"),
            ("RPM", "copywiz-linux-arm64.rpm"),
            ("Archive", "copywiz-linux-arm64.tar.gz"),
        ],
    ),
];

const ZIP: &[(&str, &[(&str, &str)])] = &[
    (
        "Windows x64",
        &[
            ("Setup", "zipwiz-windows-x64-setup.exe"),
            ("Portable", "zipwiz-windows-x64-portable.zip"),
            ("CLI ZIP", "zipwiz-windows-x64-cli.zip"),
        ],
    ),
    (
        "Windows ARM64",
        &[
            ("Setup", "zipwiz-windows-arm64-setup.exe"),
            ("Portable", "zipwiz-windows-arm64-portable.zip"),
            ("CLI ZIP", "zipwiz-windows-arm64-cli.zip"),
        ],
    ),
    (
        "macOS Apple Silicon",
        &[
            ("DMG", "zipwiz-macos-apple-silicon.dmg"),
            ("Full archive", "zipwiz-macos-apple-silicon.tar.gz"),
            ("CLI archive", "zipwiz-macos-apple-silicon-cli.tar.gz"),
        ],
    ),
    (
        "macOS Intel",
        &[
            ("DMG", "zipwiz-macos-intel.dmg"),
            ("Full archive", "zipwiz-macos-intel.tar.gz"),
            ("CLI archive", "zipwiz-macos-intel-cli.tar.gz"),
        ],
    ),
    (
        "Linux x64",
        &[
            ("DEB", "zipwiz-linux-x64.deb"),
            ("RPM", "zipwiz-linux-x64.rpm"),
            ("Full archive", "zipwiz-linux-x64.tar.gz"),
            ("CLI archive", "zipwiz-linux-x64-cli.tar.gz"),
        ],
    ),
    (
        "Linux ARM64",
        &[
            ("DEB", "zipwiz-linux-arm64.deb"),
            ("RPM", "zipwiz-linux-arm64.rpm"),
            ("Full archive", "zipwiz-linux-arm64.tar.gz"),
            ("CLI archive", "zipwiz-linux-arm64-cli.tar.gz"),
        ],
    ),
];

const MCP: &[(&str, &[(&str, &str)])] = &[
    (
        "Windows x64",
        &[("ZIP", "mcpwiz-0.2.1-x86_64-pc-windows-msvc.zip")],
    ),
    (
        "Windows ARM64",
        &[("ZIP", "mcpwiz-0.2.1-aarch64-pc-windows-msvc.zip")],
    ),
    (
        "macOS Apple Silicon",
        &[("Archive", "mcpwiz-0.2.1-aarch64-apple-darwin.tar.gz")],
    ),
    (
        "macOS Intel",
        &[("Archive", "mcpwiz-0.2.1-x86_64-apple-darwin.tar.gz")],
    ),
    (
        "Linux x64",
        &[("Archive", "mcpwiz-0.2.1-x86_64-unknown-linux-gnu.tar.gz")],
    ),
    (
        "Linux ARM64",
        &[("Archive", "mcpwiz-0.2.1-aarch64-unknown-linux-gnu.tar.gz")],
    ),
    ("Claude Desktop", &[("MCP Bundle", "mcpwiz-0.2.1.mcpb")]),
];

pub fn online_installer(tool: &Tool) -> String {
    let details = match tool.slug {
        "startwiz" => {
            "The same setup file opens the StartWiz desktop picker on Windows, Linux and macOS (x64 and ARM64). Choose tools with a build for your system and confirm the install. ExeWiz Finder launch verification on macOS is pending."
        }
        "filewiz" | "keywiz" | "shellwiz" => {
            "StartWiz opens with this Windows 11 x64 preview selected for confirmation."
        }
        _ => {
            "StartWiz opens with this tool selected for confirmation on supported systems. The setup file is shared across platforms. Check the packages below for this tool's platform support."
        }
    };
    let name = tool.name;
    // StartWiz publishes every setup package beside its own checksum manifest.
    let setup = crate::catalog::TOOLS
        .iter()
        .find(|entry| entry.slug == "startwiz")
        .expect("StartWiz belongs in the installer catalog");
    let base = format!("{}/releases/download/{}", setup.source(), setup.release);
    format!(
        r#"<div class="online-installer">

<strong>Install with ExeWiz</strong>

This online installer requires [ExeWiz](https://github.com/BatchRouter/ExeWiz). [Get the native launcher kit](../exewiz/#install). {details}

<p class="actions">
  <a class="primary" href="{base}/{name}-Setup.ewz">Download {name} .ewz</a>
  <a href="{base}/SHA256SUMS">SHA-256 checksums</a>
</p>

</div>"#
    )
}

pub fn released(tool: &Tool) -> String {
    let (rows, mac_file, linux_file) = match tool.slug {
        "spacewiz" => (SPACE, SPACE[1].1[0].1, SPACE[3].1[0].1),
        "searchwiz" => (SEARCH, SEARCH[1].1[0].1, SEARCH[3].1[0].1),
        "copywiz" => (COPY, COPY[2].1[0].1, COPY[3].1[0].1),
        "zipwiz" => (ZIP, ZIP[2].1[0].1, ZIP[4].1[0].1),
        "mcpwiz" => (MCP, MCP[2].1[0].1, MCP[4].1[0].1),
        "shellwiz" | "filewiz" | "keywiz" => return windows_preview(tool),
        "designwiz" => return design_downloads(tool),
        "corewiz" | "startwiz" | "docwiz" | "exewiz" => return String::new(),
        _ => return portable(tool),
    };
    download_table(tool, rows, mac_file, linux_file)
}

fn windows_preview(tool: &Tool) -> String {
    let tag = tool.release;
    let source = tool.source();
    let base = format!("{source}/releases/download/{tag}");
    let archive = format!("{}-windows-x64.zip", tool.name);
    format!(
        "[Windows 11 x64 ZIP]({base}/{archive}) · [SHA-256 manifest]({base}/SHA256SUMS) · \
         [Preview notes]({source}/releases/tag/{tag})\n\n\
         In PowerShell, compare the result with the ZIP entry in the manifest, then extract the entire archive.\n\n\
         ```powershell\nGet-FileHash -Algorithm SHA256 -LiteralPath .\\{archive}\n```\n"
    )
}

fn design_downloads(tool: &Tool) -> String {
    let tag = tool.release;
    let version = tag.trim_start_matches('v');
    let source = tool.source();
    let base = format!("{source}/releases/download/{tag}");
    format!(
        "[Offline gallery ZIP]({base}/DesignWiz-gallery-{version}.zip) · \
         [npm package]({base}/batchrouter-designwiz-{version}.tgz) · \
         [Wiz Sunset icon pack]({base}/Wiz-Sunset-{version}.zip) · \
         [SHA-256 manifest]({base}/SHA256SUMS) · [Release notes]({source}/releases/tag/{tag})\n"
    )
}

fn download_table(
    tool: &Tool,
    rows: &[(&str, &[(&str, &str)])],
    mac_file: &str,
    linux_file: &str,
) -> String {
    let tag = tool.release;
    let source = tool.source();
    let base = format!("{source}/releases/download/{tag}");
    let windows_file = rows[0].1[0].1;
    let manifest = if tool.slug == "spacewiz" {
        "SHA256SUMS.txt"
    } else {
        "SHA256SUMS"
    };

    let mut markdown = format!(
        "[Release {tag}]({source}/releases/tag/{tag}) · [SHA-256 manifest]({base}/{manifest})\n\n\
         | Platform | Downloads |\n| --- | --- |\n"
    );
    for (platform, files) in rows {
        let links = files
            .iter()
            .map(|(name, file)| format!("[{name}]({base}/{file})"))
            .collect::<Vec<_>>();
        writeln!(markdown, "| {platform} | {} |", links.join(" · ")).expect("write to string");
    }
    write!(
        markdown,
        "\n### Verify a download {{#verify-download}}\n\n\
         Run the line for your OS in the download folder, using the filename you actually downloaded. Compare the full result with the entry for that filename in the manifest. Re-download any file whose checksum differs.\n\n\
         **Windows (PowerShell)**\n\n```powershell\nGet-FileHash -Algorithm SHA256 .\\{windows_file}\n```\n\n\
         **macOS**\n\n```sh\nshasum -a 256 ./{mac_file}\n```\n\n\
         **Linux**\n\n```sh\nsha256sum ./{linux_file}\n```\n"
    ).expect("write to string");
    markdown
}

fn portable(tool: &Tool) -> String {
    let command = tool.command;
    let name = tool.name;
    let tag = tool.release;
    let version = tag.trim_start_matches('v');
    let source = tool.source();
    let base = format!("{source}/releases/download/{tag}");
    let desktop = matches!(tool.slug, "diskwiz" | "apiwiz");
    let windows = format!("{command}-{version}-x86_64-pc-windows-msvc.zip");
    let linux = format!("{command}-{version}-x86_64-unknown-linux-gnu.tar.gz");
    let apple = format!("{command}-{version}-aarch64-apple-darwin.tar.gz");
    let intel = format!("{command}-{version}-x86_64-apple-darwin.tar.gz");
    let mac_label = if desktop { "App archive" } else { "Archive" };
    let rows: &[(&str, &[(&str, &str)])] = &[
        ("Windows x64", &[("Portable ZIP", &windows)]),
        ("macOS Apple Silicon", &[(mac_label, &apple)]),
        ("macOS Intel", &[(mac_label, &intel)]),
        ("Linux x64", &[("Portable archive", &linux)]),
    ];
    let mut markdown = format!(
        "The install scripts select a package for your system and verify its SHA-256. \
         Download [install.ps1]({base}/install.ps1) for Windows or [install.sh]({base}/install.sh) \
         for macOS and Linux. Compare the script's checksum with the release manifest before running it.\n\n\
         **Windows x64 (PowerShell)**\n\n\
         <div data-install-command data-wiz-product=\"{command}\" data-wiz-os=\"windows\" data-wiz-method=\"script\">\n\n```powershell\n.\\install.ps1 {tag}\n& \"$env:LOCALAPPDATA\\{name}\\{command}.exe\" --version\n$env:PATH = \"$env:LOCALAPPDATA\\{name};$env:PATH\"\n```\n\n</div>\n\n\
         **macOS or Linux (terminal)**\n\n\
         <div data-install-command data-wiz-product=\"{command}\" data-wiz-os=\"cross-platform\" data-wiz-method=\"script\">\n\n```sh\nsh ./install.sh {tag}\n\"${{XDG_BIN_HOME:-$HOME/.local/bin}}/{command}\" --version\nexport PATH=\"${{XDG_BIN_HOME:-$HOME/.local/bin}}:$PATH\"\n```\n\n</div>\n\n\
         The last line adds the installation directory to PATH for the current terminal. \
         You can also use the verified portable downloads below.\n\n"
    );
    if desktop {
        writeln!(
            markdown,
            "On macOS, extract the app archive for your processor and open `{name}.app` in Finder. \
             On Windows or Linux, launch `{command}` without arguments for the desktop app.\n"
        )
        .expect("write to string");
    }
    markdown.push_str(&download_table(tool, rows, &apple, &linux));
    markdown
}
