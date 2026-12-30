## Install {#install}

ContextWiz opens a standalone editor where you can test a menu with sample files. Saving a profile affects apps that read the ContextWiz 0.2 profile API. The editor leaves the menus in Windows Explorer and Finder alone.

{{online-installer}}

{{packages}}

Download the editor archive for Windows x64, Linux x64 or macOS 12 or later on Apple silicon or Intel. Extract the whole archive and open ContextWiz. You can also open `ContextWiz-Setup.ewz` with [ExeWiz](../exewiz/#install). The builds are unsigned or ad hoc signed. Apple has not notarized the Mac app.

The Rust crate and icon pack are for developers. The archive or ExeWiz package contains the editor.

## Quick start {#quick-start}

Try moving **Copy** up the menu without touching a real file.

1. Open **Profiles** and choose **Duplicate** to work on a copy. Give it a name you will recognize.
2. Open **Menu** and find **Copy**. Select the command, enable **Visible** and mark it as a **Favorite**. Drag it higher in **Menu order**.
3. Find the **Playground** beside the menu editor or open its tab in a narrow window. Select **Report.pdf**. Click **Copy**. The result should say **Preview only**. The editor simulates the command.
4. To keep the layout, choose **Save** or press **Ctrl+S** (**Command+S** on macOS). This saves all profiles and makes the selected one active. Open a file menu in a compatible app to check what it offers.

## Recipes {#recipes}

### Show a command only for a single PDF {#selection-rules}

1. In **Menu**, select a command such as **Open**. Under **Selection rules**, choose **Files** and type `pdf` in **File extensions**.
2. Set **Min** and **Max** to `1`. A limit of `0` leaves that end of the range open.
3. In the Playground, select **Report.pdf**. Check that the command appears. Try **Sunrise.png**, **2 documents (.pdf)** and **Projects folder**. Each should hide that command.
4. For a folder rule, clear the extension field before selecting **Folders**. Save the changes you want to keep.

### Keep occasional commands out of the way {#advanced}

Select a command and enable **Advanced**. Hold **Shift** in the Playground to reveal advanced commands. To put several commands in a submenu, give them the same **Group**. Clear the group to move a command back to the main menu.

### Send a Markdown file to NoteWiz {#notes}

When a compatible app offers the [NoteWiz](../notewiz/#vault) action, select one `.md` file. The action opens its **parent folder** as a vault. Choose the file in the NoteWiz sidebar. In the Playground you can simulate a selection without launching an external program.

### Share a profile {#profiles}

Open **Profiles** and choose **Export**. Check the JSON for private paths and program arguments before sharing it. In ContextWiz on the receiving computer, open **Profiles** and choose **Import**. The importer clears command history and disables custom programs. Check every executable and argument before trusting it again.

## Reference {#reference}

### Custom actions {#custom-actions}

Choose **Add custom action** in **Menu**. Select a trusted program by its full path. On Windows choose an `.exe`. Add one argument per row. Each placeholder occupies its own row.

| Argument | What the program receives |
| --- | --- |
| `{path}` | The first selected item |
| `{paths}` | All selected paths as separate arguments |
| `{dir}` | The first folder or the first file’s parent folder |

For example, to open a terminal in the selected directory, choose a terminal that accepts a starting folder as an argument and put `{dir}` on its own row. ContextWiz leaves `--folder={dir}` as literal text. A trusted program can change your files. Review any interpreter and its options before enabling an action.

### Integrate a host app {#integrate}

For a restricted view or virtual entries, use `engine::show` with the commands your app permits. For files on disk, check permissions for every selected path before calling `selection_menu`. Call `contextwiz::dialogs(ctx)` once per frame outside the popup so confirmations and results can appear after it closes.

See the [host example](https://github.com/BatchRouter/ContextWiz/blob/v0.2.2/docs/hosts.md) and [list of supported applications](https://github.com/BatchRouter/ContextWiz/blob/v0.2.2/docs/integrations.md) for command IDs, native menu support and launch arguments.

## Troubleshooting {#troubleshooting}

- **Unreleased 0.2.3** · **A shortcut does nothing.** During a search or inside an open group, shortcuts apply only to visible commands. Clear the search or open the group containing the command. Press **Enter** or **Space** on a focused row. In the search field, a space separates words and **Enter** selects a result. Embedded menus require a host app built with the updated library.

- **A command appears in the editor but disappears in the app.** Check the active profile, **Visible**, selection rules and the **Advanced** setting. The host chooses which commands to offer. A built-in action also needs the corresponding program in a supported install location.
- **The profile has no effect in a system menu.** Test it inside an app that uses the profile API. The editor leaves the operating system’s right-click menus alone.
- **An imported action is disabled.** Review the program and argument list on this computer. Import clears previous trust decisions.
- **Another window saved a newer profile.** Export your edits before reloading the saved profiles. Reapply the changes you need and save again.
