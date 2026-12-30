## Install {#install}

**Experimental sign-in components for disposable virtual machines only.** A setup mistake can lock you out. Keep the existing sign-in method and a verified recovery route. No external security review has been completed.

Read the [release and recovery instructions](https://github.com/BatchRouter/LoginWiz/blob/v0.1.1/docs/releases/0.1.1.md) before downloading the [preview](https://github.com/BatchRouter/LoginWiz/releases/tag/v0.1.1). On a test machine, compare each file’s SHA-256 with its entry in the [checksum list](https://github.com/BatchRouter/LoginWiz/releases/download/v0.1.1/SHA256SUMS). The Windows files are unsigned.

[Test lock screen for Linux x64](https://github.com/BatchRouter/LoginWiz/releases/download/v0.1.1/loginwiz-linux-x64.tar.gz) · [Experimental Linux sign-in DEB](https://github.com/BatchRouter/LoginWiz/releases/download/v0.1.1/loginwiz-linux-x64.deb) · [Windows x64 sign-in test ZIP](https://github.com/BatchRouter/LoginWiz/releases/download/v0.1.1/loginwiz-windows-x64.zip)

## Quick start {#quick-start}

1. Make a disposable x64 VM and take a snapshot with its original sign-in screen working.
2. Confirm you can restore that snapshot from outside the guest. Keep the test environment isolated and use a test account.
3. Read the platform instructions and limitations for the exact release. Stop if your normal system drive, identity or account is in use.

## Recipes {#recipes}

### Pick a test component {#components}

| Test | File |
| --- | --- |
| Linux Wayland lock screen with PAM rules | `loginwiz-linux-x64.tar.gz` |
| Linux greeter for a supported test desktop | `loginwiz-linux-x64.deb` |
| Additional Windows sign-in option | `loginwiz-windows-x64.zip` |

Use a separate snapshot for each component. Keep the original credentials and normal recovery tools available. Leave the production sign-in configuration intact.

### Recover access to a test VM {#recovery}

Stop testing if the screen will not unlock or the original sign-in choice disappears. Use the VM host to restore the known-good snapshot. Follow the [versioned recovery procedures](https://github.com/BatchRouter/LoginWiz/blob/v0.1.1/docs/releases/0.1.1.md) for a supported guest. Verify that the original login works before taking another snapshot.

## Reference {#reference}

[Prototype status](https://github.com/BatchRouter/LoginWiz/tree/v0.1.1) · [Design and limits](https://github.com/BatchRouter/LoginWiz/blob/v0.1.1/docs/how-it-works.md) · [ShellWiz guide](../shellwiz/#install)

## Troubleshooting {#troubleshooting}

- **Unreleased 0.1.2** · **A Windows sign-in tile disappears in a test VM.** Windows clears cached tiles when a replacement user list cannot be read or a request is unsupported. Keep the existing sign-in method available and follow the recovery instructions in this guide.

- **Missing system or architecture.** This preview supplies x64 Windows and Linux test files. Use the platform’s built-in sign-in system on other computers.
- **Checksum differs.** Discard that copy and verify the tag and architecture before downloading another.
- **VM cannot recover.** Recreate the disposable guest from trusted media. Keep personal files and credentials on your usual computer.
