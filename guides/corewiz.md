## Install {#install}

Install Git and Node.js 22+ on Windows, macOS or Linux. Run these commands in PowerShell, Bash or zsh from the parent directory where you want the workspace.

```sh
git clone https://github.com/BatchRouter/CoreWiz.git
cd CoreWiz
node scripts/bootstrap.mjs
```

CoreWiz holds the shared workspace and Linux mount parser. [DesignWiz](../designwiz/#install) supplies the shared desktop controls. Bootstrap clones tools into `projects/`, each with its own Git history. For the mount parser, download the source package from [v0.4.2](https://github.com/BatchRouter/CoreWiz/releases/tag/v0.4.2) and compare its checksum with [SHA256SUMS](https://github.com/BatchRouter/CoreWiz/releases/download/v0.4.2/SHA256SUMS).

```powershell
Get-FileHash -Algorithm SHA256 .\wiz-mounts-0.4.2.crate
```

```sh
# macOS
shasum -a 256 ./wiz-mounts-0.4.2.crate
# Linux
sha256sum ./wiz-mounts-0.4.2.crate
```

[Offline workspace with ExeWiz](https://github.com/BatchRouter/CoreWiz/releases/download/v0.4.2/CoreWiz-Setup.ewz) · [Mount parser source crate](https://github.com/BatchRouter/CoreWiz/releases/download/v0.4.2/wiz-mounts-0.4.2.crate)

## Quick start {#quick-start}

Use Rust 1.92+ and the native C toolchain for your platform. From the CoreWiz root, run the shared crate tests and bootstrap checks.

```sh
cargo test --locked --workspace
node --test scripts/bootstrap.test.mjs
```

## Recipes {#recipes}

### Clone or refresh a subset {#bootstrap-subset}

```sh
node scripts/bootstrap.mjs CopyWiz ZipWiz
node scripts/bootstrap.mjs --update
```

Update mode fast-forwards clean `dev` checkouts tracking `origin/dev` and reports projects that require attention.

### Check a local project before updating it {#check-workspace}

In a bootstrapped workspace, inspect CopyWiz and check its upstream. The current branch and uncommitted changes determine whether bootstrap can fast-forward it.

```sh
git -C projects/CopyWiz status --short --branch
git -C projects/CopyWiz remote -v
node scripts/bootstrap.mjs --update CopyWiz
```

Workspaces that use sibling checkouts can check one product's shared presentation from the CoreWiz root with `python scripts/sync-presentation.py --workspace .. --check CopyWiz`. Edit the app's own source in its checkout. Use CoreWiz for Linux mount parsing and DesignWiz for shared controls.

### Use the shared Rust crates {#shared-crates}

Choose the entries you need in `Cargo.toml` from the published tags.

```toml
[dependencies]
wiz-ui = { git = "https://github.com/BatchRouter/DesignWiz.git", tag = "v0.9.2" }
wiz-mounts = { git = "https://github.com/BatchRouter/CoreWiz.git", tag = "v0.4.2" }
```

Initialize egui with `wiz_ui::configure`, and use `wiz_mounts::decode_mount_field` when parsing raw Linux mountinfo paths. Keep each product's Cargo lockfile and branch separate.

### Package an app with BuildWiz {#buildwiz}

[BuildWiz v1.8.3](https://github.com/BatchRouter/BuildWiz/releases/tag/v1.8.3) provides the shared packaging and website workflows. Keep each app's supported platforms and package options in `packaging/app.toml`. Use the [workflow pin check](../buildwiz/#workflow-pin) to resolve the selected tag to its full commit before adopting it. Verify the app workflow and website separately. The [setup guide](https://github.com/BatchRouter/BuildWiz/blob/v1.8.3/README.md#add-an-app) covers the triggers and permissions.

## Reference {#reference}

[Developer website](https://batchrouter.github.io/CoreWiz/) · [Workspace inventory](https://github.com/BatchRouter/CoreWiz/blob/main/repositories.json) · [Shared development and release instructions](https://github.com/BatchRouter/CoreWiz/tree/main/AI/instructions) · [File copy research](https://github.com/BatchRouter/CoreWiz/tree/main/research/copywiz) · [Compression research](https://github.com/BatchRouter/CoreWiz/tree/main/research/zipwiz)

## Troubleshooting {#troubleshooting}

- **Unreleased 0.4.3** · **Windows rejects a path in `save::rename_new`.** Check both paths for an embedded NUL character. Reject invalid input before passing the paths to the save helper.

- **Bootstrap skips a checkout.** Check its branch, upstream and local changes using `git status --short --branch` from that checkout. Preserve work before manually updating it.
- **A product is missing from `projects/`.** Rerun bootstrap with the product name. Check the inventory and the Git error if the clone fails.
- **The Rust build cannot find a linker.** Install Visual Studio C++ Build Tools on Windows, Xcode Command Line Tools on macOS, or the distribution's C toolchain on Linux.
