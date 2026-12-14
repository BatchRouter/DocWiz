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
        &[("ZIP", "mcpwiz-0.1.1-x86_64-pc-windows-msvc.zip")],
    ),
    (
        "Windows ARM64",
        &[("ZIP", "mcpwiz-0.1.1-aarch64-pc-windows-msvc.zip")],
    ),
    (
        "macOS Apple Silicon",
        &[("Archive", "mcpwiz-0.1.1-aarch64-apple-darwin.tar.gz")],
    ),
    (
        "macOS Intel",
        &[("Archive", "mcpwiz-0.1.1-x86_64-apple-darwin.tar.gz")],
    ),
    (
        "Linux x64",
        &[("Archive", "mcpwiz-0.1.1-x86_64-unknown-linux-gnu.tar.gz")],
    ),
    (
        "Linux ARM64",
        &[("Archive", "mcpwiz-0.1.1-aarch64-unknown-linux-gnu.tar.gz")],
    ),
    ("Claude Desktop", &[("MCP Bundle", "mcpwiz-0.1.1.mcpb")]),
];

pub fn released(tool: &Tool) -> String {
    let (rows, mac_file, linux_file) = match tool.slug {
        "spacewiz" => (SPACE, SPACE[1].1[0].1, SPACE[3].1[0].1),
        "searchwiz" => (SEARCH, SEARCH[1].1[0].1, SEARCH[3].1[0].1),
        "copywiz" => (COPY, COPY[2].1[0].1, COPY[3].1[0].1),
        "zipwiz" => (ZIP, ZIP[2].1[0].1, ZIP[4].1[0].1),
        "mcpwiz" => (MCP, MCP[2].1[0].1, MCP[4].1[0].1),
        _ => return String::new(),
    };
    let tag = tool.release.expect("release assets require a tag");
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

pub fn development(tool: &Tool) -> String {
    if tool.release.is_some() {
        return String::new();
    }
    let source = tool.source();
    let command = tool.command;
    let rust_version = match tool.slug {
        "hashwiz" => "1.88",
        "watchwiz" => "1.91",
        _ => "1.85",
    };
    format!(
        "**Development build.** Build from the [source repository]({source}) or use its checkout under CoreWiz's `projects/` folder. Published binary downloads and a release checksum manifest are pending.\n\n\
         Install Rust and Cargo {rust_version} or newer with your platform's native linker. Run these commands from the tool's checkout in PowerShell, Terminal or a Linux shell.\n\n\
         | Platform | Toolchain |\n| --- | --- |\n\
         | Windows x64 | Stable Rust using MSVC, plus Visual Studio C++ Build Tools and a Windows SDK. |\n\
         | macOS Apple Silicon or Intel | Stable Rust and Xcode Command Line Tools (`xcode-select --install`). |\n\
         | Linux x64 | Stable Rust and your distribution's C toolchain, such as `build-essential` on Debian or Ubuntu. |\n\n\
         ```sh\ncargo install --locked --path .\n{command} --version\n{command} --help\n```\n\n\
         Cargo installs in `~/.cargo/bin` or `%USERPROFILE%\\.cargo\\bin` by default. Run `cargo test --locked` from the same checkout to verify the source build.\n"
    )
}
