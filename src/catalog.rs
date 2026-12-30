pub struct Tool {
    pub slug: &'static str,
    pub name: &'static str,
    pub color: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub command: &'static str,
    pub release: &'static str,
}

impl Tool {
    /// The one-line description that every Wiz website uses for an app.
    pub fn sentence(&self) -> &'static str {
        match self.slug {
            "spacewiz" => {
                "See what filled your disk and follow the biggest blocks down to the files."
            }
            "searchwiz" => {
                "Find a file or folder by name, with an index that stays on your computer."
            }
            "copywiz" => {
                "Copy a folder, verify every byte and see which file details made it across."
            }
            "zipwiz" => {
                "Pack, browse, test and restore archives from the desktop or the command line."
            }
            "sortwiz" => "Sort a folder full of files into folders by what is in them.",
            "hashwiz" => "Check that files are complete and find files with the same content.",
            "grepwiz" => "Search inside files and look at replacements before you make them.",
            "watchwiz" => "See files change live, or send the changes to a script.",
            "benchwiz" => "Test CPU, graphics, memory and storage performance.",
            "apiwiz" => {
                "Send HTTP requests, read the responses and keep the calls you want to run again."
            }
            "taskwiz" => "See which programs use your processor, memory and disk.",
            "mcpwiz" => "Let an AI assistant use the Wiz tools, with your permission.",
            "diskwiz" => "See your disks and partitions, plan changes and make new disk images.",
            "shellwiz" => "Replace the Windows taskbar with one you can arrange yourself.",
            "filewiz" => "Compare folders side by side, preview files and follow transfers.",
            "keywiz" => "Give the ShellWiz actions you use most a shortcut of their own.",
            "exewiz" => "Run, install and build apps packed in one .ewz file.",
            "contextwiz" => "Try a right-click menu on sample files before you save it.",
            "notewiz" => "Write Markdown notes offline and follow the links between them.",
            "termwiz" => "Run PowerShell, WSL, Bash and other shells in tabs and split panes.",
            "storewiz" => {
                "Choose several Wiz tools, install them together and keep them up to date."
            }
            "startwiz" => "Find a Wiz app for a task and download it for your computer.",
            // No shared sentence for these.
            _ => self.title,
        }
    }

    pub fn status(&self) -> String {
        if self.slug == "mailwiz" {
            format!("Developer preview {}", self.release)
        } else if self.slug == "loginwiz" {
            format!("VM-only prototype {}", self.release)
        } else if self.slug == "keywiz" {
            format!("Windows and Linux preview {}", self.release)
        } else if self.slug == "startwiz" {
            format!("Offline archive {}", self.release)
        } else if self.slug == "exewiz" {
            format!("Developer preview {}", self.release)
        } else {
            self.release.to_owned()
        }
    }

    pub fn source(&self) -> String {
        format!("https://github.com/BatchRouter/{}", self.name)
    }

    pub fn website(&self) -> String {
        if matches!(self.slug, "mailwiz" | "loginwiz" | "buildwiz") {
            return self.source();
        }
        format!("https://batchrouter.github.io/{}/", self.name)
    }
}

pub const TASKS: &[(&str, &str, &str)] = &[
    (
        "spacewiz",
        "quick-start",
        "Find what is taking up disk space",
    ),
    ("searchwiz", "quick-start", "Find a file by name"),
    (
        "startwiz",
        "choose-a-tool",
        "Compare tools for finding, copying and recovering files",
    ),
    ("mailwiz", "quick-start", "Try an inbox without signing in"),
    (
        "mailwiz",
        "calendar",
        "Review an invitation or calendar export",
    ),
    (
        "buildwiz",
        "release-check",
        "Check release files before publishing",
    ),
    ("loginwiz", "recovery", "Recover access to a test VM"),
    ("notewiz", "quick-start", "Link a daily note to a project"),
    (
        "contextwiz",
        "quick-start",
        "Test a right-click menu on sample files",
    ),
    ("exewiz", "install", "Get ExeWiz to open online installers"),
    ("storewiz", "quick-start", "Find and install an app"),
    ("bootwiz", "quick-start", "Write an image to a USB stick"),
    ("sortwiz", "quick-start", "Sort a folder full of files"),
    (
        "termwiz",
        "quick-start",
        "Run shells in tabs and split panes",
    ),
    (
        "startwiz",
        "install",
        "Choose the right installer in StartWiz",
    ),
    (
        "docwiz",
        "quick-start",
        "Search the Wiz guides and commands",
    ),
    ("grepwiz", "context", "Search files for text or a regex"),
    (
        "copywiz",
        "quick-start",
        "Copy files and verify their contents",
    ),
    ("startwiz", "verify-app", "Verify a download with SHA-256"),
    (
        "zipwiz",
        "extract-members",
        "Extract one file from an archive",
    ),
    (
        "hashwiz",
        "duplicate-files",
        "Find duplicate files by content",
    ),
    (
        "watchwiz",
        "polling",
        "Watch file changes on a network drive",
    ),
    ("benchwiz", "compare", "Compare command runtimes"),
    (
        "taskwiz",
        "quick-start",
        "Find which processes are using CPU or memory",
    ),
    (
        "diskwiz",
        "launch-modes",
        "Open the DiskWiz terminal editor",
    ),
    ("diskwiz", "gpt-image", "Create a GPT disk image"),
    (
        "startwiz",
        "ewz-packages",
        "Choose StoreWiz or an offline download",
    ),
    (
        "apiwiz",
        "quick-start",
        "Send an HTTP request from the terminal",
    ),
    ("mcpwiz", "quick-start", "Connect a local MCP server"),
    ("shellwiz", "quick-start", "Customize the Windows taskbar"),
    (
        "filewiz",
        "preview",
        "Browse folders in tabs and preview a file",
    ),
    (
        "keywiz",
        "quick-start",
        "Assign a keyboard shortcut to a Wiz action",
    ),
    ("designwiz", "stylesheet", "Use the shared Wiz web styles"),
    (
        "designwiz",
        "wiz-sunset",
        "Find and use the Wiz Sunset icons",
    ),
];

pub const TOOLS: &[Tool] = &[
    Tool {
        slug: "spacewiz",
        name: "SpaceWiz",
        color: "#78e7bb",
        title: "See what fills your drive",
        summary: "Explore a live disk map, review caches and installed apps, or scan a folder from your terminal.",
        command: "swz",
        release: "v0.7.3",
    },
    Tool {
        slug: "searchwiz",
        name: "SearchWiz",
        color: "#6fe2bd",
        title: "Find files by name",
        summary: "Index folders you choose and find files from the desktop or a terminal, even while the index is building.",
        command: "srw",
        release: "v0.4.11",
    },
    Tool {
        slug: "copywiz",
        name: "CopyWiz",
        color: "#ffc46b",
        title: "Copy and verify files",
        summary: "Move a working copy across drives or filesystems with content verification and a transfer report.",
        command: "cwz",
        release: "v0.5.9",
    },
    Tool {
        slug: "zipwiz",
        name: "ZipWiz",
        color: "#57dcca",
        title: "Create and check archives",
        summary: "Browse members, compress files, test integrity and extract what you need from an archive.",
        command: "zwz",
        release: "v0.3.15",
    },
    Tool {
        slug: "grepwiz",
        name: "GrepWiz",
        color: "#ffa97e",
        title: "Search inside files",
        summary: "Search text or regular expressions across a tree, print surrounding lines and preview substitutions.",
        command: "gwz",
        release: "v0.3.3",
    },
    Tool {
        slug: "hashwiz",
        name: "HashWiz",
        color: "#f7d56f",
        title: "Verify files and find duplicates",
        summary: "Compute BLAKE3 or SHA-256, check a portable manifest and report identical file contents.",
        command: "hwz",
        release: "v0.3.3",
    },
    Tool {
        slug: "watchwiz",
        name: "WatchWiz",
        color: "#f79a9a",
        title: "Watch files change",
        summary: "Stream filtered filesystem events from native notifications or poll an unreliable mount.",
        command: "wwz",
        release: "v0.3.3",
    },
    Tool {
        slug: "benchwiz",
        name: "BenchWiz",
        color: "#9bdc91",
        title: "Benchmark your PC, commands and storage",
        summary: "Test the CPU, GPU, memory and storage of your PC, or time commands and file reads and writes.",
        command: "bwiz",
        release: "v0.5.3",
    },
    Tool {
        slug: "taskwiz",
        name: "TaskWiz",
        color: "#82c9ff",
        title: "Monitor processes and resource use",
        summary: "See live CPU, memory and I/O in a desktop window or terminal, filter by name or PID, and export a read-only JSON snapshot.",
        command: "twz",
        release: "v0.3.3",
    },
    Tool {
        slug: "diskwiz",
        name: "DiskWiz",
        color: "#6ed3f0",
        title: "Inspect disks and stage partitions",
        summary: "Read inventory and partition geometry, rehearse a change, and write a fresh GPT image to inspect.",
        command: "dwz",
        release: "v0.4.0",
    },
    Tool {
        slug: "apiwiz",
        name: "ApiWiz",
        color: "#73e3ec",
        title: "Send and inspect HTTP requests",
        summary: "Use a desktop request editor or a terminal, reuse saved requests, and inspect bounded response bodies.",
        command: "awz",
        release: "v0.3.3",
    },
    Tool {
        slug: "mcpwiz",
        name: "McpWiz",
        color: "#8ab8ff",
        title: "Connect a local MCP client",
        summary: "Expose Wiz commands to an MCP client within a workspace you choose, with read-only defaults.",
        command: "mwz",
        release: "v0.5.3",
    },
    Tool {
        slug: "shellwiz",
        name: "ShellWiz",
        color: "#82c9ff",
        title: "Try the ShellWiz desktop",
        summary: "Find and pin apps, arrange the taskbar, and choose a shared theme on Windows or Linux.",
        command: "Windows and Linux",
        release: "v0.1.21",
    },
    Tool {
        slug: "filewiz",
        name: "FileWiz",
        color: "#78e7bb",
        title: "Browse and preview files in tabs",
        summary: "Arrange two folders in split panes, tag files, preview batch renames and track copies.",
        command: "Windows and Linux",
        release: "v0.3.2",
    },
    Tool {
        slug: "keywiz",
        name: "KeyWiz",
        color: "#f7d56f",
        title: "Set shortcuts for Wiz actions",
        summary: "Edit the keys ShellWiz uses to open the launcher, folders and desktop controls.",
        command: "Windows and Linux preview",
        release: "v0.2.4",
    },
    Tool {
        slug: "designwiz",
        name: "DesignWiz",
        color: "#a6eee4",
        title: "Reuse the Wiz web styles",
        summary: "Try the shared colors, icons, controls and settings patterns in an interactive gallery.",
        command: "Design gallery",
        release: "v0.9.2",
    },
    Tool {
        slug: "storewiz",
        name: "StoreWiz",
        color: "#82c9ff",
        title: "Find, install and update apps",
        summary: "Review several apps, install them from a window or terminal and check for updates on Windows, macOS and Linux.",
        command: "storewiz",
        release: "v0.2.1",
    },
    Tool {
        slug: "sortwiz",
        name: "SortWiz",
        color: "#57dcca",
        title: "Sort a folder by what is in the files",
        summary: "Sort photos, music, films and documents into folders, look at the result before anything moves and put it all back if you want.",
        command: "sortwiz",
        release: "v0.1.3",
    },
    Tool {
        slug: "termwiz",
        name: "TermWiz",
        color: "#6be4bd",
        title: "Run shells side by side",
        summary: "Open PowerShell, WSL, Bash and your own shell profiles in tabs and split panes, search the scrollback and save workspace layouts.",
        command: "termwiz",
        release: "v0.1.4",
    },
    Tool {
        slug: "mailwiz",
        name: "MailWiz",
        color: "#73c7ff",
        title: "Read email and plan your day",
        summary: "Read local mail, import Thunderbird settings and review calendar invitations before adding them.",
        command: "Desktop preview",
        release: "v0.2.2",
    },
    Tool {
        slug: "notewiz",
        name: "NoteWiz",
        color: "#bba7ff",
        title: "Write and link Markdown notes",
        summary: "Create a local vault, follow backlinks, restore deleted notes and set up optional sync across devices.",
        command: "notewiz",
        release: "v0.2.3",
    },
    Tool {
        slug: "contextwiz",
        name: "ContextWiz",
        color: "#85d8ff",
        title: "Customize a file menu",
        summary: "Arrange commands, test selection rules in the Playground and save a profile for compatible Wiz apps.",
        command: "contextwiz",
        release: "v0.2.2",
    },
    Tool {
        slug: "bootwiz",
        name: "BootWiz",
        color: "#ffa97e",
        title: "Write an image to a USB stick",
        summary: "Write Linux, Windows and Raspberry Pi images to USB sticks and memory cards, and check what was written.",
        command: "bootwiz",
        release: "v0.1.3",
    },
    Tool {
        slug: "exewiz",
        name: "ExeWiz",
        color: "#6be4bd",
        title: "Open and build .ewz packages",
        summary: "Open Wiz online installers, or create and inspect portable app packages with a native launcher and command-line tools.",
        command: "ewiz",
        release: "v0.5.6",
    },
    Tool {
        slug: "startwiz",
        name: "StartWiz",
        color: "#f7d56f",
        title: "Download the Wiz tools",
        summary: "Find a tool by task, compare platform downloads and check a file against its release checksum.",
        command: "Web directory",
        release: "v0.2.22",
    },
    Tool {
        slug: "loginwiz",
        name: "LoginWiz",
        color: "#f7d56f",
        title: "Test a sign-in screen in a disposable VM",
        summary: "Check recovery options for the experimental Windows sign-in method and the Linux lock screen.",
        command: "Disposable VM only",
        release: "v0.1.1",
    },
    Tool {
        slug: "buildwiz",
        name: "BuildWiz",
        color: "#ffa97e",
        title: "Build and test Wiz release packages",
        summary: "Pin the shared GitHub workflows, check the package list and inspect a release before publishing.",
        command: "GitHub Actions",
        release: "v1.8.3",
    },
    Tool {
        slug: "corewiz",
        name: "CoreWiz",
        color: "#82c9ff",
        title: "Build with the shared Rust crates",
        summary: "Set up the development workspace and use shared UI controls, mount handling and reproducible research.",
        command: "Rust workspace",
        release: "v0.4.2",
    },
    Tool {
        slug: "docwiz",
        name: "DocWiz",
        color: "#82c9ff",
        title: "Search the Wiz manuals online or offline",
        summary: "Find a working example, check a command or download the guides for a computer without internet access.",
        command: "Documentation",
        release: concat!("v", env!("CARGO_PKG_VERSION")),
    },
];
