## Install {#install}

{{online-installer}}

SortWiz runs on Windows, macOS 11 or later and Linux with glibc 2.35 or later, on x64 and ARM64 computers. The install commands need no administrator rights. They get the newest version, compare it with the SHA-256 list of its release and add SortWiz to your menu.

On macOS and Linux, in a terminal:

<div data-install-command data-wiz-product="sortwiz" data-wiz-os="cross-platform" data-wiz-method="script">

```sh
curl -fsSL https://github.com/BatchRouter/SortWiz/releases/download/v0.1.3/install.sh | sh
```

</div>

On Windows, in PowerShell:

<div data-install-command data-wiz-product="sortwiz" data-wiz-os="windows" data-wiz-method="script">

```powershell
irm https://github.com/BatchRouter/SortWiz/releases/download/v0.1.3/install.ps1 | iex
```

</div>

{{packages}}

The files are not signed by Microsoft or Apple, so your system can warn about one that you downloaded with a browser. On Linux you also need OpenGL, and `curl` for the online services.

[Windows installer script](https://github.com/BatchRouter/SortWiz/releases/download/v0.1.3/install.ps1) · [Unix installer script](https://github.com/BatchRouter/SortWiz/releases/download/v0.1.3/install.sh)

## Quick start {#quick-start}

1. Drop a folder on the window, or press **Ctrl+O** and choose one.
2. Look at **New folders** and **Every file**. They show where each file would go. Nothing has moved yet.
3. Pick another way to sort for photos, music, films or any other kind on the left. The preview follows.
4. Choose the **Sort** button at the bottom.

## Recipes {#recipes}

**Unreleased 0.1.4** · SortWiz adds a leading underscore to generated names that would match the Windows console devices `CONIN$` or `CONOUT$`, even on other systems.

### Put everything back {#undo}

Choose **Put everything back** when the sorting is done. Later, open **History**, find the run and choose **Put the files back**. A file that you changed after sorting stays where it is.

If the computer stops in the middle of a run, SortWiz tells you at the next start and offers to go on or to put back what was moved.

### Copy to another disk {#other-disk}

Choose **Copy files** instead of **Move files** at the top, then pick **Another folder**. Between two disks, SortWiz copies with the engine of [CopyWiz](../copywiz/) and compares the copy with the original. When you move files, the original goes only after that.

### Write your own folders and names {#patterns}

Open the pencil next to a kind and write a pattern. This one makes folders such as `Photos/2024/Midsummer`:

```text
Photos/{year}/{event|date}
```

A word in braces is a fact about the file, and `|` means "or else". Square brackets leave out a part when a fact in it is not known, as in `{track} {title}[ ({year})]`. A file without the needed fact stays where it is and is listed under **Staying**, with the reason. [All facts and examples](https://github.com/BatchRouter/SortWiz/blob/main/docs/patterns.md)

### Give certain files their own folder {#rules}

Open **Settings** and add a rule under **My own rules**. For example, everything with "Hemnet" in its name or title can go to `Documents/House`.

### Find names for songs, films and episodes {#online-services}

Open **Settings** and turn on a service. All of them are off at the start.

| Service | Finds | Needs |
| --- | --- | --- |
| MusicBrainz | The album and year of a song | |
| AcoustID | What a song without a name is, by its sound | A free key |
| TVmaze | The titles of episodes | |
| TMDB | The right title and year of a film | A free key |

A service gets the artist and title, the name of the series or film, or the fingerprint of a song. Your files are not uploaded. This product uses the TMDB API but is not endorsed or certified by TMDB.

## Reference {#reference}

### What is read {#facts}

| Kind | Sorted by | Where that comes from |
| --- | --- | --- |
| Photos and videos | Year, month, day, event, country, town, camera | EXIF and video data, the place in the photo, the file name |
| Music | Artist, album, track, year | Tags, or a name such as `Robyn - Honey.mp3` |
| Series and films | Series, season, episode, film year | The file name |
| Documents | Type such as invoice or contract, author, year | The text and data in PDF, Office and OpenDocument files |

Towns and countries come from a list inside the program, so a photo's place is not sent anywhere. A photo keeps its RAW and `.xmp` file, and a film keeps its subtitles.

### What stays {#staying}

Unfinished downloads, hidden files, unpacked programs and folders with code stay where they are. A file named `.sortwiz-keep` in a folder keeps that folder as it is.

SortWiz does not replace a file. If a name is taken, the new file gets a number. Files with the same content go to a folder called Duplicates, or stay if you choose that in **Settings**.

### Keyboard {#keyboard}

| Key | What it does |
| --- | --- |
| **Ctrl+O** | Choose a folder |
| **F5** | Read the folder again |
| **Esc** | Go back to the files |

You can also start it with a folder: `sortwiz ~/Downloads`.

[SortWiz source and release notes](https://github.com/BatchRouter/SortWiz/releases/tag/v0.1.3)

## Troubleshooting {#troubleshooting}

- **Unreleased 0.1.4** · **Undo stops at a redirected folder.** Check whether a selected folder or its parent leads elsewhere, or a subfolder links outside the sorted folders. Restore the original location and retry **Put the files back**. Older runs did not record link destinations. For an older run that used a link deliberately, check the original location and restore the files manually.

- **A photo has the wrong date.** Photos sent through chat apps often lose their data. SortWiz then uses the file name, or the date the file was changed, and says so under **Every file**.
- **A file is listed under Staying.** The reason is next to it. Pick another way to sort for that kind, or add text in quotes to your pattern.
- **A folder is refused.** SortWiz does not sort folders that the system needs, such as `C:\Windows` or your whole home folder.
