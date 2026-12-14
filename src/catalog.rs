pub struct Tool {
    pub slug: &'static str,
    pub name: &'static str,
    pub mark: &'static str,
    pub color: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub command: &'static str,
    pub release: Option<&'static str>,
}

impl Tool {
    pub fn source(&self) -> String {
        format!("https://github.com/BatchRouter/{}", self.name)
    }

    pub fn status(&self) -> String {
        self.release
            .map_or_else(|| "Development".to_owned(), |tag| format!("Released {tag}"))
    }
}

pub const TOOLS: &[Tool] = &[
    Tool {
        slug: "spacewiz",
        name: "SpaceWiz",
        mark: "SZ",
        color: "#78e7bb",
        title: "See what fills your drive",
        summary: "Explore a live disk map, review caches and installed apps, or scan a folder from your terminal.",
        command: "swz",
        release: Some("v0.6.0"),
    },
    Tool {
        slug: "searchwiz",
        name: "SearchWiz",
        mark: "SR",
        color: "#6fe2bd",
        title: "Find files by name",
        summary: "Index folders you choose and find files from the desktop or a terminal, even while the index is building.",
        command: "srw",
        release: Some("v0.4.0"),
    },
    Tool {
        slug: "copywiz",
        name: "CopyWiz",
        mark: "CW",
        color: "#ffc46b",
        title: "Copy and verify files",
        summary: "Move a working copy across drives or filesystems with content verification and a transfer report.",
        command: "cwz",
        release: Some("v0.4.0"),
    },
    Tool {
        slug: "zipwiz",
        name: "ZipWiz",
        mark: "ZW",
        color: "#57dcca",
        title: "Create and check archives",
        summary: "Browse members, compress files, test integrity and extract what you need from an archive.",
        command: "zwz",
        release: Some("v0.3.3"),
    },
    Tool {
        slug: "grepwiz",
        name: "GrepWiz",
        mark: "GW",
        color: "#ffa97e",
        title: "Search inside files",
        summary: "Search text or regular expressions across a tree, print surrounding lines and preview substitutions.",
        command: "grepwiz",
        release: None,
    },
    Tool {
        slug: "hashwiz",
        name: "HashWiz",
        mark: "HW",
        color: "#f7d56f",
        title: "Verify files and find duplicates",
        summary: "Compute BLAKE3 or SHA-256, check a portable manifest and report identical file contents.",
        command: "hashwiz",
        release: None,
    },
    Tool {
        slug: "watchwiz",
        name: "WatchWiz",
        mark: "WW",
        color: "#f79a9a",
        title: "Watch files change",
        summary: "Stream filtered filesystem events from native notifications or poll an unreliable mount.",
        command: "watchwiz",
        release: None,
    },
    Tool {
        slug: "benchwiz",
        name: "BenchWiz",
        mark: "BW",
        color: "#9bdc91",
        title: "Time commands and storage",
        summary: "Run repeatable process timings, compare samples and measure sequential writes and reads.",
        command: "benchwiz",
        release: None,
    },
    Tool {
        slug: "mcpwiz",
        name: "McpWiz",
        mark: "MC",
        color: "#8ab8ff",
        title: "Connect a local MCP client",
        summary: "Expose Wiz commands to an MCP client within a workspace you choose, with read-only defaults.",
        command: "mcpwiz",
        release: Some("v0.1.1"),
    },
    Tool {
        slug: "startwiz",
        name: "StartWiz",
        mark: "ST",
        color: "#f7d56f",
        title: "Download the Wiz tools",
        summary: "Choose an operating system, find the right installer and verify it against the release checksum.",
        command: "Installer catalog",
        release: Some("v0.1.0"),
    },
    Tool {
        slug: "corewiz",
        name: "CoreWiz",
        mark: "CO",
        color: "#82c9ff",
        title: "Build with the shared Rust crates",
        summary: "Set up the development workspace and use shared UI controls, mount handling and reproducible research.",
        command: "Rust workspace",
        release: Some("v0.1.0"),
    },
];
