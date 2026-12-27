## Install {#install}

Install Git and Node.js 22+ on Windows, macOS or Linux. Run these commands in PowerShell, Bash or zsh from the parent directory where you want the workspace.

```sh
git clone https://github.com/BatchRouter/CoreWiz.git
cd CoreWiz
node scripts/bootstrap.mjs
```

CoreWiz holds the shared Rust crates. Bootstrap clones tools into `projects/`, each with its own Git history. For the crates, download the source packages from [v0.3.0](https://github.com/BatchRouter/CoreWiz/releases/tag/v0.3.0) and compare the results with [SHA256SUMS](https://github.com/BatchRouter/CoreWiz/releases/download/v0.3.0/SHA256SUMS).

```powershell
Get-FileHash -Algorithm SHA256 .\wiz-ui-0.3.0.crate
```

```sh
# macOS
shasum -a 256 ./wiz-ui-0.3.0.crate
# Linux
sha256sum ./wiz-ui-0.3.0.crate
```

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

Workspaces that use sibling checkouts can check one product's shared presentation from the CoreWiz root with `python scripts/sync-presentation.py --workspace .. --check CopyWiz`. Edit the app's own source in its checkout. Use CoreWiz for reused code such as shared controls and Linux mount parsing.

### Use the shared Rust crates {#shared-crates}

Add either of these entries to your `Cargo.toml` at a reviewed CoreWiz revision.

```toml
[dependencies]
wiz-ui = { git = "https://github.com/BatchRouter/CoreWiz.git", rev = "f0d560a65992b2117b7525a9a88bfa2523e6e41b" }
wiz-mounts = { git = "https://github.com/BatchRouter/CoreWiz.git", rev = "f0d560a65992b2117b7525a9a88bfa2523e6e41b" }
```

Initialize egui with `wiz_ui::configure`, and use `wiz_mounts::decode_mount_field` when parsing raw Linux mountinfo paths. Keep each product's Cargo lockfile and branch separate.

## Reference {#reference}

[Developer website](https://batchrouter.github.io/CoreWiz/) · [Workspace inventory](https://github.com/BatchRouter/CoreWiz/blob/main/repositories.json) · [Shared development and release instructions](https://github.com/BatchRouter/CoreWiz/tree/main/AI/instructions) · [File copy research](https://github.com/BatchRouter/CoreWiz/tree/main/research/copywiz) · [Compression research](https://github.com/BatchRouter/CoreWiz/tree/main/research/zipwiz)

## Troubleshooting {#troubleshooting}

- **Bootstrap skips a checkout.** Check its branch, upstream and local changes using `git status --short --branch` from that checkout. Preserve work before manually updating it.
- **A product is missing from `projects/`.** Rerun bootstrap with the product name. Check the inventory and the Git error if the clone fails.
- **The Rust build cannot find a linker.** Install Visual Studio C++ Build Tools on Windows, Xcode Command Line Tools on macOS, or the distribution's C toolchain on Linux.
