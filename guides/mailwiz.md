## Install {#install}

**Developer preview for Windows, macOS and Linux.** Start with a temporary session or a disposable account. Keep a backup of your messages and mailbox profile. The preview has unsigned packages and lacks Apple notarization. Verify each download before opening it.

{{online-installer}}

{{packages}}

- On Windows choose Setup for your processor, or extract the ZIP and open `mailwiz.exe`.
- On a Mac use the universal installer or the archive for your chip. Keep the app bundle together.
- On Linux install the DEB or RPM for your distribution, make the AppImage executable or extract the archive and run `./mailwiz`.

## Quick start {#quick-start}

Open a terminal in the folder containing the executable. Run `.\mailwiz.exe --demo` on Windows or `./mailwiz --demo` on Linux. On macOS use `open -na MailWiz --args --demo` with the installed application. The demo opens an empty inbox and calendar in memory with sign-in and sending disabled.

Try [opening a local message](#open-file) or [reviewing calendar events](#calendar). Close the demo before connecting a mailbox. A normal first launch also starts with an empty inbox.

## Recipes {#recipes}

### Connect a test account {#accounts}

1. Launch MailWiz normally. Choose a saved or temporary profile. Temporary sessions lose mail and calendar changes on exit. On Linux and macOS, keep your encryption passphrase safe. On Windows, profile protection is tied to your user account.
2. Open **Accounts** and enter the email address. Check the suggested provider. For Gmail, an app password requires two-step verification and an eligible account. For browser sign-in, the public preview requires a Google or Microsoft desktop registration. Follow the [provider setup guide](https://github.com/BatchRouter/MailWiz/blob/v0.2.2/docs/providers.md). Enter the account password only on the provider’s website.
3. Choose **Check inbox** after connecting. Select a single account and use **Filter and sort → Load older inbox mail** to page back. Open **All mail** to search archived copies.

### Import Thunderbird settings {#thunderbird}

1. Start MailWiz with a writable saved profile. Choose **Import from Thunderbird** on the empty inbox or under **Accounts**.
2. Select **Find profiles**, or use **Choose folder…** to select a Thunderbird profile folder containing `prefs.js`. In Thunderbird, find it under **Help → Troubleshooting Information → Profile Folder**.
3. Choose a profile. Check the email addresses, IMAP and SMTP hosts, ports, TLS settings and sign-in method. If MailWiz cannot interpret a setting in `prefs.js`, set up that account manually. No accounts start selected. A disabled row explains why MailWiz skipped an address, for example a duplicate or an unsupported server combination.
4. Check each account you want. Confirm the count on **Import selected**, then open **Accounts** and choose **Connect** for each address to review the provider and sign in.

**Unreleased 0.2.3** · MailWiz reads explicit sign-in settings after comments on the same line. If the file is ambiguous, configure the account manually. Existing saved settings stay unchanged.

Only account settings transfer. Passwords, OAuth tokens, messages, events, contacts and signatures stay in Thunderbird. Importing settings starts no provider connections.

### Find a conversation {#search}

Search for `subject:"project notes" OR has:followup`. Enable **Group conversations** in the filter menu to read nearby replies. Open **Mail rules** to preview a rule before giving matching new messages a local label. Choose **Follow up** to set a reminder, then **Mark done** to clear it. Check each sender before replying.

### Open a local message {#open-file}

Choose **Open** or press **Ctrl+O** and select one local EML, EMLX or MBOX file. You can also drop one file onto the window. Dropping several files together opens none of them. Wait until you have chosen a profile or temporary session before dropping it. Mail files can contain up to 256 messages and must fit within 4 MiB. Use the same controls for a [supported calendar file](#calendar).

If a draft is waiting to send, MailWiz blocks the file picker and rejects drops. Your draft, recipients and timer stay intact. To keep editing, choose **Undo send** or **Cancel schedule**, or press **Esc** before the deadline. Then open the file again. If another task is running, wait for it to finish and retry.

In the demo, open or drop files explicitly. MailWiz ignores startup files in demo mode and discards imported data when you close the demo.

### Review a calendar file {#calendar}

Open **Calendar** and import an ICS file. Use **Open** for a comma-separated Google Calendar spreadsheet or a supported English Outlook export. Review every proposed date and location before adding the events. Cancel to discard the batch. Importing sends no RSVP. Review [file formats](https://github.com/BatchRouter/MailWiz/blob/v0.2.2/docs/calendar-files.md) and [calendar permissions](https://github.com/BatchRouter/MailWiz/blob/v0.2.2/docs/calendar-sync.md).

### Undo a send {#undo}

In **Sending options**, choose an **Undo send** interval. Review the addresses and attachments. MailWiz first saves the reviewed draft in a saved profile. Your full undo interval begins only after that save succeeds. Choose **Undo send** before the countdown ends to return to the draft. Once submission starts, MailWiz cannot recall it. For **Send later**, keep Compose open. If saving leaves fewer than five seconds or less than the chosen undo interval, select a new time and review the message again.

### Refresh a connected calendar {#refresh}

Open **Calendar → Sync** and check the requested read permission for the chosen account. Each manual check covers the primary calendar from 30 days ago to 90 days ahead. Open the proposed events to check the time zone. Changes in MailWiz stay local.

## Reference {#reference}

| Command or search | Result |
| --- | --- |
| `mailwiz --demo` | Opens an empty session in memory |
| `mailwiz --self-check` | Checks the reader, calendar and attachment metadata locally |
| `is:unread -has:attachment` | Finds unread mail without an attachment |
| `on:2030-03` | Finds messages dated in March 2030 |

[User guide](https://github.com/BatchRouter/MailWiz/blob/v0.2.2/docs/guide.md) · [Message formats](https://github.com/BatchRouter/MailWiz/blob/v0.2.2/docs/reader.md) · [Profiles](https://github.com/BatchRouter/MailWiz/blob/v0.2.2/docs/storage.md)

## Troubleshooting {#troubleshooting}

- **Sign-in stops.** Check the desktop registration and your organization’s account policy. Try opening a local message in the demo to check the reader separately.
- **A message disappears from the list.** Clear filters, select **All accounts** and check **All mail**. Trash is separate.
- **Submission was interrupted.** Check your provider's Sent folder and delivery status before retrying. A missing local copy alone cannot tell you whether the server accepted the message.
- **An unexpected link or file appears.** Inspect the full address and confirm its source independently. The reader displays untrusted mail with local controls. Its sandbox cannot verify the sender or detect every malicious attachment.
