## Install {#install}

{{online-installer}}

BootWiz runs on Windows, macOS 11 or later and Linux with glibc 2.35 or later, on x64 and ARM64 computers. The installers check the download against its release checksum and add BootWiz to your menu. Read the installer and compare it with the SHA-256 manifest below before running it.

On macOS and Linux, in a terminal:

<div data-install-command data-wiz-product="bootwiz" data-wiz-os="cross-platform" data-wiz-method="script">

```sh
curl -fsSLO https://github.com/BatchRouter/BootWiz/releases/download/v0.1.3/install.sh
# Compare the hash with SHA256SUMS before running the installer.
sh ./install.sh
```

</div>

On Windows, in PowerShell:

<div data-install-command data-wiz-product="bootwiz" data-wiz-os="windows" data-wiz-method="script">

```powershell
Invoke-WebRequest https://github.com/BatchRouter/BootWiz/releases/download/v0.1.3/install.ps1 -OutFile install.ps1
# Compare the hash with SHA256SUMS before running the installer.
.\install.ps1
```

</div>

[Windows script](https://github.com/BatchRouter/BootWiz/releases/download/v0.1.3/install.ps1) · [macOS and Linux script](https://github.com/BatchRouter/BootWiz/releases/download/v0.1.3/install.sh)

{{packages}}

The files are not signed by Microsoft or Apple, so your system can warn about one that you downloaded with a browser. On Linux you also need OpenGL and UDisks2, which most desktops have.

## Quick start {#quick-start}

1. Drop an image on the window, or choose one.
2. Choose the stick. BootWiz never chooses one for you.
3. Choose **Write** and agree in the window that says what will be erased.
4. Give your password if the system asks. When it says that the stick is ready, pull it out.

**Everything on the stick is erased.** Copy what you want to keep first.

## Recipes {#recipes}

### Make a Windows stick {#windows}

Download the Windows 10 or 11 image (`.iso`) from Microsoft and choose it. This works on Linux and macOS too, and needs no other program. The stick starts computers with UEFI.

Under **Windows setup** you can choose to

- allow computers without TPM 2.0, Secure Boot or 4 GB of memory
- make an account without Microsoft
- say no to the privacy questions
- keep Windows from encrypting the disk by itself
- use the language and keyboard of this computer.

BootWiz writes these answers in a file called `autounattend.xml` on the stick. All are off until you turn them on. The first one also accepts the license terms of Microsoft. The account is an administrator and has no password until Windows asks for one, at the latest when you sign in for the second time. Microsoft does not support Windows 11 on computers that miss its requirements, and such a computer may not get all updates.

### Check a download {#checksum}

Put the checksum file from the download page, such as `SHA256SUMS`, next to the image. BootWiz uses it by itself. You can also paste a checksum under **More options**. To check a file without writing it, use [HashWiz](../hashwiz/).

### Write several sticks {#several}

Choose more than one stick to write the same image to all of them at once. This does not work for Windows images yet.

### Save a stick to a file {#save}

Open **Save**, choose the stick and a name that ends with `.img` or `.img.gz`. The stick is not changed. Write the file to another stick later to get the same one again.

### Find a fake stick {#test}

Open **Test** and choose the stick. The quick test takes a few minutes, and the test of every part can take hours. Both find sticks that say they are larger than they are. The stick is empty afterwards.

### Use a stick for files again {#empty}

Open **Empty**, choose exFAT for all computers and large files, or FAT32 for old devices, and give the stick a name.

## Reference {#reference}

| Image | What happens |
| --- | --- |
| Linux, Raspberry Pi, and copies of whole disks (`.iso`, `.img`, `.raw`, `.wic`) | It is written as it is |
| Windows 10 and 11 from Microsoft (`.iso`) | Its files go on a stick that starts on computers with UEFI |
| The same, packed as `.gz`, `.xz`, `.zst`, `.bz2` or `.zip` | It is unpacked while it is written |

### What protects your disks {#safety}

- Disks that the system runs from are not in the list. Disks over 256 GB are hidden until you ask for them, because they are often backups.
- If you swap a stick while the window is open, your choice is cleared.
- BootWiz reads everything back after writing and compares it with the image.

[BootWiz source](https://github.com/BatchRouter/BootWiz)

## Troubleshooting {#troubleshooting}

- **Unreleased 0.1.4** · **Save as closes without saving.** If the stick, task or amount to copy changes while the dialog is open, BootWiz discards the old request. Check the settings and choose **Save as** again.

- **A drive disappears during a refresh.** Wait for the drive list to load, then select the USB drive again and check its name and capacity. Losing the drive list or changing the source image cancels the pending erase confirmation in 0.1.4. Check the image and destination before choosing **Write** again.

- **The computer does not start from the stick.** Open its boot menu while it starts, often with **F12**, **F9** or **Esc**, and choose the stick. A Windows stick needs a computer with UEFI. Computers with only an old BIOS, mostly from before 2012, do not start from it.
- **The stick is not in the list.** Plug it in again. If it is larger than 256 GB, turn on **Show large disks too**.
- **A Linux stick does not keep my files.** Room for saved files on a Linux stick is not there yet.
- **The checksum is different.** The download is damaged or somebody changed it. Download it again from the page of its maker.
