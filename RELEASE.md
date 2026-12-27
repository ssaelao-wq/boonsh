# Release Notes

New features and fixes of each boonsh release, newest first. Changes go under **Unreleased** as they are made, and move under a version heading when the version is bumped.

## Unreleased

## 0.10.11 (2026-12-27)

### Improved
- **Big folders open much faster in all three views.** The file panel now draws only the files in view (plus a few rows around them) instead of every file. Checked in the real app with 10,000 and 50,000 files: about 40-50 items on screen instead of 10,000-50,000, first files shown in 0.2-0.5 s, and Select All, click-select and fast scrolling still work. Folders under 150 items, and Details view with group headers, are drawn in full as before. The folder colour lookup (newest change inside each folder) also runs only for the folders in view.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- **The preview drawer (Eye icon) now sits at the bottom of the file panel only**, not under the Folder Tree too. The tree keeps its full height.
- **Double-clicking a folder name in the Folder Tree also expands its sub-folders** (the arrow still works); double-clicking an expanded folder folds it again.
- **Right-clicking a folder in the Folder Tree opens the same menu as in the file panel.** The file panel shows the folder selected in its parent, so Cut, Copy, Paste, Rename, Delete and the rest work on it. **New** then creates next to the folder, as it does in the file panel. Drives, Google Drive and Mobile Drop rows keep the short menu.
- **Open with > Choose App... is now a pop-up window.** It lists all programs in a scrolling list with a search box (double-click, Enter or **Open** runs one, **Browse...** picks any `.exe`). The old fly-out list could not be scrolled, so programs further down could not be reached.

### Fixed
- **Right-click after a Folder Tree menu.** While the tree's menu was open, right-clicking another folder did nothing.
- **Paste on a sub-folder.** Right-clicking a folder and choosing **Paste** now pastes into that folder (like File Explorer). It used to paste into the open folder, so nothing seemed to happen. A folder cannot be pasted into itself.
- **Folders with `[ ]`, `$` or a backtick in their name can be opened.** Opening one from the file panel or folder tree jumped straight back to the previous folder, because the `cd` typed into PowerShell failed on the name.

### Internal
- A first native window (`boonsh-native`, no WebView) opens a folder, the tree and the file list with 28-70 MB of memory instead of 600-1,000 MB. Not part of the installers yet.
- File listing, drives and local-time logic moved into a UI-free `boonsh-core` crate (groundwork for a lighter native window). No change in behaviour.

## 0.10.10 (2026-11-04)

### Added
- **New toolbar button.** A **+** button in the header, next to Up / Refresh, opens a small menu with **Folder** and **Text Document** — the same destinations as the right-click *New* menu.
- **Markdown preview.** The Preview panel now renders `.md` / `.markdown` files as formatted text (headings, bold/italic, lists, tables, code blocks, links) instead of showing the raw source, with a button to switch back to the raw text. Relative image links in the file are shown too.
- **Thumbnails view, folders separated from files.** Folders now show as a slim strip of icon+name chips pinned to the top of the panel (it stays visible while the files below it scroll, with a ruled line marking where it ends), with files in their own section below — like Google Drive's own web view, instead of folders and files mixed into one grid of same-sized cards. This applies everywhere, not only on Google Drive.
- **More content thumbnails.** The Thumbnails view now shows a real content picture for PDF, Word and Excel files too (the same picture Windows Explorer shows), not just images and video. On Google Drive, files also get Drive's own content picture, which additionally covers Google Docs, Google Sheets and Google Slides.
- **Text file thumbnails.** The Thumbnails view now shows a small preview of a text file's own content, the same thing the Preview panel shows: a rendered preview (headings, bold, lists) for `.md` files, and a peek at the first lines for any other text file (`.txt`, `.sql`, `.json`, `.log`, source code, and the rest) — instead of always the file type's icon.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- **Monospace font switched to JetBrains Mono.** Used everywhere `--font-mono` applies (the terminal, file list details, hotkey badges, and more). Bundled with the app (Regular, Italic, Bold, Bold Italic) so it renders correctly even on a PC where it isn't separately installed.
- **Open with menu, redesigned like File Explorer.** The previously-used program for a file's type now shows directly above *Open with*, one click to reopen it. *Open with* itself opens straight to the **Recommended** programs for that file type, with **Choose App...** at the bottom; choosing it opens **Other programs** (plus **Browse...**) as its own flyout, instead of a separate dialog. Every program in all three lists now shows its own small icon.
- **Right-click menu, shortened with an icon toolbar.** A row of icon + text buttons — **Cut, Copy, Paste, Rename, Delete** — sits at the top of the file/folder right-click menu, like File Explorer's command bar; these five no longer also take up a full-width row each further down. A button greys out when its action isn't available right now (e.g. Paste with nothing on the clipboard).

### Fixed
- Creating a new folder or text document (toolbar or right-click) now opens its name for editing immediately, selected, like File Explorer — the right-click menu used to just create it and leave it unselected.
- Turning Dual Pane on or off no longer reopens the Rename box on whatever file or folder was already highlighted.
- The right-click menu no longer freezes the mouse while it's open: hovering a different file still moves the highlight, and right-clicking it moves the menu there too, instead of needing to close the old menu first.
- Thumbnails and Tiles view no longer stretch their cards to fill the window when there are only a few items in the folder — each card keeps a fixed size, with any leftover space left empty, the same whether the folder holds 3 items or 300.
- Tiles view now shows a small image/video preview for picture and movie files, the same way Thumbnails view does, instead of always showing the file type's icon.

## 0.10.9 (2026-10-27)

### Added
- **Mobile → Google Drive in one step.** Open Mobile Drop in one pane and a Google Drive folder in the other (dual-pane); phone uploads now forward straight into that Drive folder instead of landing on the PC first and waiting to be moved by hand. A toast confirms where each file went; if the forward fails, the file is kept on the PC (visible in Mobile Drop's incoming list, not lost) and a toast says so.

## 0.10.8 (2026-10-26)

### Added
- **Google Drive integration in the 2-panel file manager.** Connect directly to your Google Drive account without third-party sync apps or extra panels. Either pane can browse local disks or Google Drive (`gdrive://root` and subfolders).
  - **Bidirectional copy and move:** transfer files and folders between PC and Google Drive, or between Google Drive folders, using **F5** (Copy), **F6** (Move), context menu items, **Ctrl+C / Ctrl+V**, or drag-and-drop.
  - **OAuth 2.0 PKCE authentication:** log in via your web browser with temporary loopback listener on `http://127.0.0.1:<port>/callback` and automatic background token refresh.
  - **Encrypted credential storage:** tokens and client secrets are protected with Windows DPAPI encryption and stored in Windows Credential Manager (`boonsh:gdrive:*`).
  - **Cloud card in This PC:** shows your Google account email with a real-time quota usage meter (Used / Free / Total).
  - **Resumable uploads (> 5 MB):** large files upload in 8 MB chunks with `Content-Range` headers, retry backoff on HTTP 429/5xx, and progress tracking.
  - **Google Workspace Docs export:** downloading Google Docs, Google Sheets, or Google Slides exports them to standard `.docx`, `.xlsx`, and `.pptx` files.
  - **Server-side Drive-to-Drive:** copies and moves inside Google Drive execute instantly on Google's servers without downloading to local disk.
  - **Conflict dialog & queue:** destination clashes show the conflict resolution window (**Replace**, **Keep Both**, **Skip**); transfers run through the unified progress card with pause/resume and cancel support.
  - **Dynamic breadcrumbs, folder tree & browser link:** the path bar shows the full chain of ancestor folders (`Google Drive > Development > ... > Phase2`), not just the current one; Google Drive also appears as its own entry in the folder tree, alongside your local drives; right-click any Drive item to **Open in Google Drive** in your browser.
- **Mobile Drop & LAN Wi-Fi sharing (`lan://mobile`).** Transfer files directly between your notebook and mobile phone over local Wi-Fi without cloud round-trips.
  - **Zero-install Web Portal with QR Code:** scan the QR code displayed in `lan://mobile` using your phone's camera or LINE's QR code scanner to download files or upload photos/documents straight to your PC.
  - **Virtual File Panel:** open `lan://mobile` in the second panel of the 2-pane file manager; use standard **F5 (Copy)**, **F6 (Move, removes the original once it is safely staged)**, or drag-and-drop.
  - **Automatic Google Docs to PDF Export:** copying a Google Doc from Google Drive into `lan://mobile` automatically exports it as a PDF ready to send on LINE.
  - **Persistent Device Pairing:** toggle "Permanent Connection" on your phone to remember the device, with encrypted token storage in Windows Credential Manager (`boonsh/lan-paired-devices`); switching it off on the phone unpairs it on the PC too.
  - **Upload progress:** a bar on your phone while it uploads, and a matching one in boonsh while the file streams in, for anything larger than an instant transfer.

## 0.10.7 (2026-10-25)

### Added
- **Command blocks in the command line.** Every command and its output is one section: a thin line above each command, and a mark in a small left margin that is green when the command worked and red when it failed (hover it for the exit code or "PowerShell error", how long it took and when it started). **Ctrl+Up / Ctrl+Down** jump to the previous / next command. Right-click a command or its output for **Copy Command Output** and **Select Command Output**. The `cd` boonsh types when you open a folder gets its own block; `cls` clears them. Nothing extra is printed, so Find Text and Export Screen are unchanged.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- **Manual:** the Drag and drop section explains how to move instead of copy (hold Shift while dropping), what each drop target does with and without Shift, and the keyboard alternatives (F6, Ctrl+X / Ctrl+V).

### Fixed
- **Shift+drag did nothing** when Shift was already held as the mouse button went down (the usual way to move): the drag never started. Holding Shift from the start now moves the files. Checked with a real mouse on the other pane (moves), a basket (links), the command line (types the path), another program and an Explorer folder (moves there).
- **Dragging out of an open basket onto a pane** copied a partly linked folder whole, including files that are not linked, and a Shift move left the basket's links pointing at the old place. It now works like F5 / F6 in the basket: only the linked parts go, and the links follow a move.

## 0.10.6 (2026-10-25)

### Added
- **Drag files out of boonsh into other programs.** Files dragged from the file panel are now real Windows files, as from Explorer: drop a movie on VLC to play it, files on an Explorer folder, attachments on a mail.
- **Drop files from Explorer into boonsh:** on the file panel or a pane (copied into its folder, Shift = move), on a basket (linked) or on the command line (paths typed). The spot you are about to drop on gets a dashed outline.
- **Movie pictures in the Thumbnails view.** Video files now show a picture from the movie, the same one Windows Explorer shows, instead of the video player's icon (VLC's cone, for example). A video Windows cannot make a picture of keeps the icon.

### Fixed
- **Dragging between the two file panes did nothing** with a real mouse, and neither did dropping on a basket or on the command line: the window's own drop handling swallowed the page's drag. All of these now work.

## 0.10.5 (2026-10-23)

### Added
- **File panel: folders and files coloured by date.** A folder's icon shows the same colour as its folder tree row, in every view: orange (today), yellow (30 days), dim yellow (older) or grey (over a year), counting changes anywhere inside it. A file modified today is marked orange: its icon when it is boonsh's own simple line icon, otherwise (a real Windows icon can't be recoloured) its name.
- **Folder Tree: the way to a change carries all the way up.** A folder now shows the colour of its most recently modified descendant, at any depth, when that is newer than its own date, so every parent up to the drive reflects the freshest change below it (not only orange for a change today; yellow and dim yellow carry up the same way) and you can follow the colours down to it with the tree folded. Hover such a folder: *A folder inside was modified more recently than this one*.
- **Command palette (Ctrl+Shift+P, or the ⌘ icon in the header):** one list of every action, saved command, Global Var, CONST, Quick Access folder, recent folder, drive and command line tab. Type a few letters to filter it (fuzzy: `tfp` finds *Two file panes*), start with `>` `/` `$` or `{` for actions, folders, saved commands or variables only, or type a folder path to open it. Up / Down and Enter run an entry; what you picked lately comes first. Works with the cursor in the command line too.

### Fixed
- Ctrl+Shift+F (show / hide the file panel) also sent Ctrl+F to the shell when the cursor was in the command line.
- **Column headers scrolled away with the files** in the Details view. They now always stay at the top of the file panel and only the file list scrolls (also in two-pane mode); group lines stick right under them.

## 0.10.4 (2026-10-16)

### Added
- **Two file panes:** the new **Two file panes** button in the header shows a second file list beside the first. Click a pane (or press **Tab**) to make it the active one; everything (path bar, folder tree, search, keys, menus, terminal) works on the active pane. Switching panes does not move the terminal (opening a folder or typing `cd` still does), and `{SELEC}` / `{DEST}` paths are relative to the terminal's own folder. **F5** copies and **F6** moves the selection to the other pane's folder (after a question, with the clash window, queue and progress card), **Ctrl+R** refreshes, and files dragged onto the other pane are copied (Shift: moved). The panes update by themselves; on/off, the other folder and the width are remembered.
- **Copy queue:** copies now run one at a time, in the order they were pasted, instead of all at once fighting over the disk. A paste started meanwhile shows **Waiting: 1 paste before this one** and starts by itself; **Start now** runs it at once. A move within one drive never waits.
- **Pause / Resume** on the paste card, also in the middle of a big file.
- **Paste asks when a name is already taken:** a window shows both items (size, date, which is newer) and offers **Replace** (folders are merged; an item of the other kind goes to the Recycle Bin), **Keep Both** (`readme.txt` becomes `readme-02.txt`, or the next free number) and **Skip**, one item at a time, with **Do this for the remaining clashes** and **Cancel paste** (Esc). Keys R / K / S. Nothing is overwritten without it; a copy into the same folder is Keep Both by itself. Also for copying out of a basket.
- **Paste progress and Cancel:** a paste that takes more than a moment shows a card at the bottom right with a bar, bytes done, speed and time left (over the last few seconds) and the file being copied. **Cancel** stops it: what is pasted stays, the half-copied file is removed. Files keep their dates and attributes; a replaced file is only swapped in once its copy is complete.
- **Updates:** boonsh checks the GitHub releases once a day (Settings > About: **Check for updates**, **Check automatically**) and shows a notice with the release notes, **Install and restart** and **Later**. Updates are signed and checked before they are installed.
- **File icons as in Windows Explorer:** every file in the file panel (Details, Tiles and Thumbnails) shows the icon of the program that opens it on your PC: a `.pdf` opened by Brave shows the Brave icon, `.csv` the Excel icon, `.html` the Chrome icon. Programs, shortcuts and `.ico` files show their own icon. Folders and baskets keep boonsh's icons. Sharp at any display scaling; updates when a default app is changed in Windows. Settings > Files Column > **Show file icons from Windows** (on by default) turns it off.
- **Folder sizes:** folders in the file panel show their whole size (everything inside, all sub-folders), measured in the background ("…" until ready) and sortable. The status bar's **Total Size** is now the folder's whole size plus its share of the parent folder, e.g. `Total Size: 4.20 GB (12.3% of Users)`. Measured folders are remembered, so moving around is quick; a change anywhere inside the open folder (any depth, any program) is measured again by itself, and Refresh (F5) measures everything again. Settings > Files Column > **Calculate folder sizes** (on by default).
- **Drive space in the Folder Tree:** each drive shows its name and how full it is, as in Explorer: **OS (C:) Used 211GB/463GB** (hover for the free space and file system).
- **This PC view:** clicking **This PC** in the Folder Tree (or Up at the top of a drive) shows every drive in the file panel with a meter bar and **Used / Free / Total**; double-click a drive to open it.
- **Folder Tree colours by Date Modified:** today = orange, within 30 days = the usual yellow, more than 30 days = dim yellow, more than a year = grey. Hovering a folder shows its Date Modified.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- A clash no longer becomes `report - Copy.txt` / `report (2).txt`; Keep Both names are `report-02.txt`, `report-03.txt` ...
- After a long paste, boonsh no longer jumps back to the folder it pasted into if you went elsewhere meanwhile.
- **Security:** the app window now has a Content Security Policy (only boonsh's own scripts run; the page may only connect to the three AI services), and the file protocol used for thumbnails and videos refuses known secret folders (`.ssh`, `.aws`, browser profiles, Windows credentials ...).
- **Split Screen, up to four screens:** a tab's right-click menu now offers **Split Screen Left-Right** and **Split Screen Top-Bottom** (with icons). Each of the two screens can be split once more, the other way only, from the right-click menu of its own header bar, giving at most four screens (Top-Left, Top-Right, Bottom-Left, Bottom-Right). Every screen has its own header bar (name, folder, close); every line between screens can be dragged (double-click: half and half). Closing a screen gives its room to the others. Find Text, Export Screen, History Commands, the User button and the file panel work per screen as before.
- **Folder Tree and Frequently Accessed background:** now the same as the file panel (it was a darker grey).
- **Folder Tree:** folders are exactly the file panel's folder (filled yellow, same size and thin line, also when expanded); Frequently Accessed uses it too. A folder without sub-folders has no `>` arrow. Clicking a folder's name only opens it in the file panel; only the arrow expands it in the tree.

### Fixed
- The manual's *Limits* section still said command groups can't be added, renamed or deleted, and that switching to Administrator restarts the app (both changed in earlier versions).
- **Folder Tree icons shrank when the panel was made narrow** (only on some rows). Now only the folder name is shortened (with "…"); arrows and icons keep their size.
- **boonsh could not be snapped to half of the screen** (Windows Snap, Win+Left / Right): the window had a minimum width of 900 px. The minimum is now 480 x 400. When the window gets narrow, the Folder Tree gives way first so the file panel keeps at least 200 px; the tree goes back to its width when the window is wide again.

### Under the hood
- `App.tsx` is split into hooks (`src/hooks/`: command line tabs, commands and variables, view settings, file details, folder sizes, paste, updater, smaller panels).
- Frontend unit tests with Vitest (`npm test`, 35 tests) and a GitHub Actions workflow running them, the type-check and build, and the Rust tests on every push.

## 0.10.3 (2026-10-12)

### Added
- **History Commands:** a clock button in front of **Commands** lists the last 20 commands run in the active screen (each screen of a split tab has its own list), newest at the bottom, about 10 in view and the rest a scroll up; long commands wrap. Click one to put it on the command line (replacing what is typed there) so you can check it and press Enter. A repeated command (upper / lower case ignored) moves to the bottom instead of showing twice. Input typed into a running program (a password, an answer to a question) is never kept. Memory only: the list is gone when the tab closes or boonsh exits.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- **Search bar at the bottom of the file panel:** the header's magnifier (Toggle Search Bar) now opens a one-line search bar under the files, with the `?` options and an icon-only Subfolders button; clicking the magnifier again (or Esc) closes it and clears the search. Messages and the options panel open above the bar. The floating two-line box in the header is gone.

## 0.10.2 (2026-10-12)

- **Find Text in the command line.** Right-click a tab, **Find Text**: a floating box finds text in the whole history; every match is highlighted (yellow on the white theme, brown on the black one) and the current one in orange. Up / Down arrows (or the buttons) go to the match above / below; Esc closes it.
- **Export Screen.** Right-click a tab, **Export Screen** saves the command line's text (up to 50,000 lines) to a .txt file you choose.
- **On a split tab** both work per screen: right-click the Left or Right name above the screens. In the tab's menu they are greyed out.
- **The command line keeps 50,000 lines of history** (it was 5,000).

- **Split Screen in the command line.** Right-click a tab and choose **Split Screen** to get a second command line beside it, in the same tab (half and half; drag the line between them to resize, double-click it for half and half again). Each screen has its own close button in a small Left / Right bar; closing one leaves the other as the tab's only screen. The screen you click is the active one: it gets commands and `cd`, and the file panel follows it. A split tab cannot be split again. See the manual, section *Terminal*, Tabs.

- **Fix: New → Basket was missing in the folder tree.** Right-click a folder in the folder tree, **New**, now also offers **Basket**: it is made in that folder and its Rename box opens, as in the file panel.
- **Drives fold away like folders in the folder tree.** Opening a folder on D: (or D: itself) now folds C: away, the same as opening another folder folds the previous one; before, every drive you opened stayed unfolded.
- **Fix: right-click submenus stayed open.** **Assign to Global Var** (and **Open with**) kept its submenu open after the pointer moved on to Paste or Compress; every submenu (New, Open with, Assign to Global Var, Group by, and New in the folder tree) now closes when the pointer leaves its row, and stays open while you move into it.
- **Fix: the bar between the folder tree and the command line did not move.** With the file panel hidden, dragging the bar between the folder tree and the command line now resizes them (it only worked when the file panel was shown). When the file panel comes back, a very wide tree is narrowed to 40% of the window so the file panel has room.
- **Fix: the window jumped to full screen.** With boonsh in a smaller window, clicking a folder name (in the folder tree or anywhere that opens a folder or selects an item) maximized the window again. The window is now maximized only when boonsh starts; after that its size stays as you set it.

## 0.10.1 (2026-10-10)

- **Baskets.** A new kind of item: **New → Basket** makes a basket in a folder; it holds links to files and folders from anywhere (copy, then paste on the basket, or drag onto it). Open it like a folder: actions (copy, move, zip, rename, bulk rename, delete files) work on the real items, Delete only removes the link. Nothing is changed by guessing: an item moved away outside boonsh shows grey as **gone** (Clear / Relink), an item that appeared in a linked folder shows grey as **new** (Link / Clear), and neither is ever part of an action. In commands, `{BASKET:name}` or a Global Var assigned to a basket becomes its linked items; PowerShell tabs get `basket`, `basket-add`, `basket-remove`, `basket-list` and `basket-new` for pipes. The search box searches inside an open basket. See the manual, section 17.
- **Placeholders typed at the prompt.** In a PowerShell tab, `{SELEC}`, `{DEST}`, your own Global Vars, CONSTs and `{BASKET:name}` typed by hand are filled in when you press Enter (before, only commands picked from the Commands menu were); the line shows the filled-in command, and an unknown basket gives a message instead of a PowerShell error. Script blocks and unknown names are left alone.
- **Pick items in a basket by name.** `{BASKET:TestBasket}\testfile.txt` uses only that file, `{BASKET:TestBasket}\Reports\q1.txt` a file inside a linked folder, `{BASKET:TestBasket}\*.pdf` every match; also through a Global Var (`{BASKET-01}\testfile.txt`) and with quotes for names with spaces. Two links with the same name give both. A name that is not linked gives a message.
- **Global Var names may contain `-`** (for example `BASKET-01`).
- **The path bar shows its end.** A long path scrolls to the open folder (or basket) instead of its start.
- **Fix: the folder tree lost the open folder** when it was made after the tree had listed its parent (path bar, terminal `cd`). That list is now reloaded.

- **Drive colors.** Each drive letter has its own icon color (C: blue, D: pink, E: teal, F: red, ...), the same in Quick Access and the folder tree. Drives were all grey before. Brighter shades on the dark theme, deeper ones on the light theme, so they are easy to see on both.
- **Yellow folders in the file panel.** Folder icons are filled yellow in every view, so folders are easier to tell from files. The outline is a deeper amber on the light theme so they stay clear on white. Folder and file icons in the file panel are drawn with a hairline: one physical screen pixel at every size and display scaling.

- **Fix: the folder tree kept old folder names.** A sub-folder renamed (or added, or deleted) in the open folder now changes in the tree at once. Clicking a tree folder that no longer exists reloads its parent's list instead of doing nothing, and the terminal no longer gets a `cd` to it ("path does not exist").
- **Fix: long file names hid their icon.** In the Details view a narrow Name column now cuts the end of the name with "..." and keeps the icon; the full name shows on hover.

## 0.10.0 (2026-10-09)

### Added
- **Auto refresh:** the open folder updates by itself when another program adds, changes, renames or deletes a file in it, with no need for F5 or leaving the folder and coming back. Selection and scroll position stay; a burst of changes is a single update.
- **AI Assistant: ask about the command line.** Select text in the command line panel, right-click and choose **Explain with AI** (sends it at once: what it means, why an error happened, and a corrected command typed at the prompt) or **Ask AI about this...** (attaches it to your own question). The text shows in a box inside your message.
- **AI Assistant: quick prompts.** One-click requests in a line above the input box. Add with **+** (the text in the box) or **Save as quick prompt** on one of your messages; right-click a prompt to edit it first or remove it. Kept between runs.
- **AI Assistant: saved conversations (opt-in).** A clock button lists saved conversations. With **Keep conversations on this computer** ticked, each conversation is saved as you go (up to 100, in the user profile), the latest one reopens when boonsh starts, and any saved one can be opened again or deleted. The assistant gets an opened conversation's earlier messages as context, so follow-ups work after a restart or a model change.
- **AI Assistant: tokens and cost.** The panel header shows the tokens the conversation used and its approximate cost; each request shows its own under its last message, with a breakdown on hover. Prices are built in for some models (October 2026 price lists) and can be set for any model in the key form.
- **AI Assistant: Up / Down history.** Up and Down in the input box bring back earlier requests (the last 50, kept between runs), like a command line.

## 0.9.9 (2026-10-09)

### Added

- **AI Assistant panel** under the command line panel, shown or hidden with the new sparkles icon at the top right (remembered between runs; the bar above it sets its height). Ask in plain words and it acts on the open folder: open folders, select, sort, group, columns, view and theme, search, rename, new folder or file, copy / cut / paste, zip, delete (always confirmed), Bulk Rename (opens the dialog with the rules and the preview ready; you click Rename), Global Var values, Quick Access, Frequently Accessed, Settings sections, and how-to answers from the manual. It can type a command at the prompt of the active tab **without running it**. It answers only about boonsh, files and the command line, and turns down other topics (songs, movies, K-pop, weather, news ...).
- **AI API key** button in the panel header: works with your own key from **Anthropic (Claude), OpenAI or Google Gemini** (the service is recognised from the key, or chosen in a list). Check lists the key's models and proposes the cheapest chat model (Claude Haiku, OpenAI nano / mini, Gemini Flash-Lite / Flash); another can be chosen. The key, service and model are kept in Windows Credential Manager. Requests are billed to the key's account.
- AI Assistant conversation: hiding the panel keeps it (only the eraser button starts a new one, after a confirmation; the last 500 lines are kept on screen), a **date and time under every message**, **search** in the conversation (magnifier button: shows only the matching lines, matches marked), and **copying**: select text with the mouse and Ctrl+C, Ctrl+A in the conversation, and a right-click menu with Copy, Copy message, Copy conversation and Select all.

### Fixed

- White theme: the small numbered circles beside the column names (sort order, and the order of the ticked date parts in Group by) were black on black. They are now a black circle with white digits in the white theme and a white circle with black digits in the black theme.
- Ctrl+C with text selected outside a text box now copies that text instead of the selected files.

## 0.9.8 (2026-10-07)

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.

- Command line tabs: the tab names (and the x) are always white, in the dark and the light theme, and the idle tabs use a darker shade of their color so the white text stays easy to read.

## 0.9.7 (2026-10-07)

### Added

- **Import / Export of a command group** (Settings, Commands): export the selected group to a **JSON** or **CSV** file (the Save dialog's file type decides) and import a `.json` / `.csv` file into the selected group. Duplicates (same name and text) are skipped, a hot key already in use is dropped, and a message reports the result. JSON is the recommended format; CSV opens in Excel.
- **Command hot keys.** In Settings, Commands, each command can have a hot key: the fixed group **Ctrl + Alt +** and a drop-down of the keys still free (A-Z, 0-9, F1-F12). Pressing it while the command line has the focus types the command at the prompt, like picking it in the Commands menu; with the focus anywhere else nothing happens. The hot key is shown beside the command in the menu.
- **Settings, Commands: add your own groups.** **New group** (for example "Cisco Network"), plus **Rename** and **Delete** for the groups you made. They appear in the terminal's Commands menu after the built-in groups. The four built-in groups stay fixed.
- **Tab colors.** Every tab header has a color, taken in turn from 10 predefined colors so neighbouring tabs differ. Right-click a tab, **Change Tab Color** (below Rename Tab), to pick another of the 10.
- **Reorder tabs** by dragging a tab sideways along the bar.
- **Settings, CONST Global Var** (below Global Var): constants with a Name, a Value and a Description, such as `{IP}` = 202.283.242.97. Write `{IP}` in a command and the value is typed in its place. They are saved and stay until you delete them; renaming one updates your commands.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.

- The group buttons in Settings, Commands (New group, Rename, Delete, and the new Import / Export) are **icons only** with a tooltip, to save room; the icons are colored.
- The command line header shows a **CONST Global Var** button (when at least one constant exists) next to Global Var; click a constant to type its value at the prompt.
- The **Commands**, **Global Var** and **CONST Global Var** buttons (and their Settings sections) have colored icons.
- **Settings, Commands: the groups are a drop-down list** instead of a row of buttons, easier to see and to use with many groups.
- The command line tab bar is always shown, also with a single tab, with the **+** button above the header. A lone tab has no **x** (there is always one command line).
- The user button at the top-right of the command line header now reads **User: <name>** (and **User: <name> (Admin)** for an Administrator tab).

## 0.9.6 (2026-10-07)

### Fixed

- Light theme: the spare row under the last prompt line of the command line panel stayed black. Every layer of the terminal now follows the theme.

## 0.9.5 (2026-10-07)

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.

- **The Admin / normal user button now changes only the active tab.** Before, it restarted the whole app, which closed every tab. Now the other tabs keep running as they are. An Administrator tab runs in a small separate helper process that Windows asks you to approve (one permission prompt per tab you switch to Administrator); the button shows the login of the active tab, and Administrator tabs have a green shield icon. If the permission prompt is refused the tab goes back to the app's own login. Switching restarts that tab's shell (it asks first when a program is running in it).

### Fixed

- Typing `exit` in a command line now closes its tab (Windows did not report that the shell had ended, so the tab used to stay open and dead).

## 0.9.4 (2026-10-07)

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.

- The terminal header no longer shows the text "Interactive Terminal" / "PowerShell (Administrator)" (admin mode is still shown by the green shield icon, the green `<name> (Admin)` button and the `admin >` prompt).

### Added

- **Command line tabs.** A tab bar above the command line header holds one tab per shell. Each tab is named after the user, has an **x** to close it, and a **+** at the end for a new tab. Right-click a tab for **Close Tab** and **Rename Tab**; right-click the command line header (the bar with the Commands button) for **New Tab** and **Close All Tabs**. Switching tabs makes the file panel show the folder of that tab, and folder changes in the file panel go to the active tab only. There is always one command line: with a single tab the tab bar is hidden (open a second one with **New Tab** from the header menu and the bar appears), and closing the last tab or choosing **Close All Tabs** leaves one fresh tab. Closing a tab (or all tabs) while a program is running asks first; typing `exit` closes the tab.

- A terminal icon in the top-right toolbar shows or hides the command line panel (shown by default). Hiding it gives the file panel the full width; the shell keeps running.

### Fixed

- Changing the folder in the file panel while a program runs in the terminal (such as Claude) no longer types `cd ...` into that program. The `cd` is sent only at the prompt; if you moved folders while the program ran, the terminal follows when the prompt returns.

## 0.9.3 (2026-10-05)

### Added

- Right-click on a file: the menu now starts with **New**, then **Open**, then **Open with**, a submenu with the (up to 3) programs you use most for that file type and **Choose App...**. Choose App opens a list of the programs Windows has registered for that file type (the same ones Explorer offers) plus the other installed programs, with **Browse...** for any other program. Programs are remembered per file type as you use them (a `.zip` does not show the program you use for `.txt`). A program that is already running (such as Notepad++) is brought to the front with the file.

## 0.9.2 (2026-10-04)

### Fixed

- Terminal: the bottom pixels of the last prompt line were cut off. One empty row is now kept under the prompt.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.

- Status bar text is colored (counts blue, selection amber, shell green, busy message orange) with separate tones for the dark and light themes.

### Added

- Colored icons on the toolbar buttons, the Quick Access chips and the terminal right-click menu.
- Terminal: select text with the mouse, then copy it with **Ctrl+C**, paste with **Ctrl+V**, or use the right-click menu (**Cut**, **Copy**, **Paste**). Without a selection Ctrl+C still interrupts the running command.


## 0.9.1 (2026-10-03)

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- **The built-in `move` and `copy` commands now type `move {SELEC} {DEST}` and `copy {SELEC} {DEST}`** at the prompt (they typed just `move ` / `copy `), so new users see Global Variables at work. The usage hint under the bar is unchanged. A saved `move` / `copy` that was never edited is updated; an edited one is kept.

### Added
- **Manual** in the Settings gear: the whole `FEATURES_SPEC.md` shown inside the app (headings, tables, contents list that jumps to a section, links), always the manual of the installed version. The dialog is wider on that page. New library `marked` (MIT), listed in `THIRD_PARTY_LICENSES.txt` and in Settings > About.

## 0.9.0 (2026-10-03)

### Added
- **Video player in the preview drawer.** Select a video (mp4, m4v, mov, webm and more) and the drawer plays it: a timing bar with the times above the buttons Play/Pause, Back 10 s, Stop, Forward 10 s, Capture (PNG), Record (WebM clip), A-B repeat, Subtitles; on the right Volume (remembered), Open medium (play another video file). Extras: playback speed, keys Space / J / L / M / C / F, full screen like the image viewer (button, double-click or F), a message with an "Open in the default player" button when the built-in player cannot decode a file. Captures and clips go to a `boonsh captures` folder next to the video. A `.srt` / `.vtt` with the video's name is picked up by itself (Thai TIS-620 files are read correctly).
- New backend commands `read_subtitle`, `save_capture` and `pick_file` (Windows file dialog); the asset protocol is on so videos stream from disk with seeking. One more library (`http-range`, MIT) in `THIRD_PARTY_LICENSES.txt`.

## 0.8.2 (2026-10-03)

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- **Group lines now end with a `>` too:** `2026 July > CSV >`. The `>` after a name collapses that group (after `CSV`: only CSV, giving `2026 July > CSV v`; after `2026 July`: all of July, giving `2026 July v`). Before, the last name had no `>`.
- **A proper `README.md`** for the project's GitHub page: what boonsh is, screenshots, which installer to download, step-by-step installation of the setup .exe and of the .msi (with silent-install commands), updating, uninstalling, first steps, troubleshooting, building from source and the license. Documentation only; the app itself is unchanged.

## 0.8.1 (2026-10-03)

### Added
- **boonsh is now free software under the MIT License** ("Copyright (c) 2026 Somboon L."). The license text is in the new `LICENSE` file, and the Windows installers (MSI and setup .exe) now show it.
- **Settings, About.** A new group at the bottom of the Settings dialog shows the name and version, the copyright line, the full MIT license text, the main open-source components with their licenses, a button to open the project page on GitHub, and a button that opens the licenses of all the libraries inside boonsh.
- **`THIRD_PARTY_LICENSES.txt`** is installed next to the app. It holds the license texts and copyright notices of the 276 libraries boonsh includes (268 Rust crates and 8 JavaScript packages), grouped by identical text. `scripts/gen-third-party.py` writes it.
- The installers are published on the project's GitHub Releases page.

## 0.8.0 (2026-10-03)

### Added
- **Group view.** Right-click a column header, *Group by*, to put the files under headers, for example by month, then file type, then the file names. *Group by* opens a list to tick. For the date columns tick one or more of Year, Month, Week and Day and they are joined in the order ticked: Year then Month gives `2026 May`, Month then Year gives `May 2026`, Month alone gives `May` (the same month of every year); or tick Relative date (Today, Yesterday, Earlier this week ...). Other columns: Type by file category or each extension, Type by file category or each extension, Size by range, Name by first letter, Location by folder, Dimensions by megapixels, Length by duration, Album, Artist, Actor and Genre by value, Rating by stars. Grouping is separate from sorting: it stays on for every folder and search result until you cancel it (*Stop grouping by ...* or *Ungroup all*) and is remembered between runs. The layers follow the sort numbers on the column headers (a grouped column that is not sorted yet is added to the sort as the next number); each layer follows its column's sort direction, and inside the innermost group the other sort levels order the files. Each lowest-level group is **one line** that names the path through the layers, for example `2026 July > CSV` (no item counts or sizes; hover for them). Click the `>` to collapse the group on its left into a single line with a down arrow (`2026 July v`), click the line to collapse just that group, click the down arrow or the line to open it again. The line stays visible while scrolling. Group headers are plain, in the same font and colours as the file list; the arrow (down = open, right = collapsed) and the indent of each layer show the grouping. Right-click a line for *Select* (every level of the line), *Collapse all* and *Expand all*. Files in a collapsed group are not selected by Ctrl+A or Shift+click. A layer with only one group shows no header. Files with no value go to a *(none)* group at the end.
- **Settings, Quick Access.** A new group in the Settings dialog lists Drive (C:), Home, Desktop, Downloads, Documents and your other drives with a check box each. Tick or untick to show or hide an item in the Quick Access row. Folders added by right-click are listed at the end. A counter shows how many of the 6 allowed items are used, and a seventh is refused with a message. *Reset Quick Access* restores the defaults. Right-click *Add to Quick Access* and right-click *Remove* work as before.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- **The default Quick Access row is now Home, Desktop, Downloads, Documents and the C: drive** (before: the first six of the folders and drives, which also put Drive D: in). Lists you already have are kept as they are.

### Fixed
- **Column headers no longer wrap onto a second line** (the sort arrow, number or group icon used to drop below the name in narrow columns); the Date Modified and Date Created columns are a little wider (165 px) to fit them.
- **A Quick Access row that was emptied came back with the defaults** the next time boonsh started. An empty row is now remembered.

## 0.7.0 (2026-10-03)

### Added
- **Frequently Accessed panel** above the Folder Tree: the folders you open most (names only; hover for the path and the number of visits). Click to open one; right-click, *Remove from Frequently Accessed* to forget it (its count restarts from 0 and the next most visited folder takes its place, so the list stays the length you chose). Every time a different folder becomes the open folder counts as a visit (double-click, tree, Quick Access, path bar, `cd` in the terminal); refresh and search do not. Folders that can no longer be opened drop out by themselves. Remembered between runs.
- **Settings, Frequently Accessed:** a check mark to turn the panel on or off, how many folders it shows (3 to 10, default 3), and a *Clear history* button. Counting continues while the panel is off.
- **Smart sort: sort by several columns at once.** Click a column header to sort by it alone (click again to reverse). **Shift+click** (or Ctrl+click) adds a header as the next sort level: the headers show an arrow and, with more than one level, the level number (1, 2, 3...). Shift+click again reverses that level, and once more removes it. Right-click a header for the full menu (sort ascending / descending, add as the next level, remove from the sort, hide the column, choose columns). The levels are remembered between runs.
- **Date only or date and time.** Date Modified and Date Created can be sorted by the exact date and time (default) or by the date only, so files from the same day tie and the next level (for example the name) puts them in order. Choose it in the header right-click menu, or in Settings, Files Column.
- **Files Column in Settings.** A third section in the Settings dialog chooses which columns the file panel shows and their order (Name is always first). It also holds the date options (show the time or not, sort by the time or not) and "Keep folders above files when sorting". The choices are remembered.
- **The Type column shows the default app:** `MP4 (VLC media player)`, `JPG (XnView MP)`, `TXT (Notepad)`. A type with no app set to open it shows `ENV File (-)`, and a file without an extension shows `File (-)`. The name comes from the Windows file associations (what Explorer shows as the default app) and follows the Windows Default apps settings; it refreshes when the window gets focus again. Sorting by Type still sorts by extension. The Type column is wider by default (200 px).
- **New columns:** Date Created, Location, Dimensions, Length, Album, Artist, Actor, Genre and Rating. Dimensions, Length, Album, Artist, Actor, Genre and Rating are read from the file's properties the way Windows Explorer shows them (pictures, videos and audio files), in the background, only while such a column is shown or sorted. Windows has no Actor property, so for videos Actor shows the "Contributing artists" tag. Empty values always sort last.

## 0.6.0 (2026-10-02)

### Added
- **Search: `path:` filter.** Matches when the item's full path (the folders above it, plus its own name) contains the text, so you can find files by the folders they live in. `path:legal`; comma = OR (`path:client-xyz,client-abc`, spaces around the comma are fine); a space and `+word` = AND (`path:client-xyz +legal`, with the + right in front of the word); AND is done before OR and equal operators go left to right (`path:a, b +c` is a OR (b AND c)), and parentheses group (`path:client-xyz +(legal,contract)`); quotes = the exact text as whole folder or file names rather than part of one (`path:'legal'`), names with spaces need quotes (`path:'my client'`), text in quotes is literal and a `*` goes outside them (`path:'my client'*` also fits `my client 2026`), and a quoted `\` is part of the text (`path:'client-xyz\invoices'` = `invoices` directly inside `client-xyz`); `!path:archive` excludes. Lists such as `filetype:jpg, png` may now have spaces around the commas, and single quotes work like double quotes for search terms. It is in the `?` cheat sheet.
- **Search: `input:` chooses where to search.** Without it the search runs in the current folder, as before. With it, it runs in the folders (or files) you list: `input:.\client, d:\work\`. A comma means OR (more places). A space and `+` means AND **by file name**, and AND is done before OR with parentheses to group (`input:.\a +.\b, .\c` is (a AND b) OR c; `input:.\a +(.\b, .\c)` is a AND (b OR c)): `input:.\movie\abc +.\movie\xyz tmp-title.txt` lists every copy of the names found in both, so you can find and delete duplicates across folders. Relative places start at the current folder, a trailing `\` makes no difference, and names with spaces need quotes (`input:'my client'`). `input:{INPUT01}` uses the paths of a Global Var (define it in Settings, Global Var, set it with right-click, Assign to Global Var), so a selection can be the search scope; if the variable has no value yet it is skipped, the search still runs (in the current folder if no other place is left) and an amber note says so. The Subfolders button applies to every place. Results outside the current folder show their full path. A place that doesn't exist shows an error in the search box.
- **{SELEC} and {DEST}: file panel and terminal working together.** Right-click files or folders in the file panel and choose **Assign to {SELEC}** (all selected items) or **Assign to {DEST}** (the clicked item). Right-click on empty space assigns the current folder. Commands from the Commands menu (typically your own in *Customize*, such as `ren {SELEC} {DEST}`) have `{SELEC}` / `{DEST}` replaced by the paths when typed at the prompt; unset ones stay as typed.
  - Paths inside the current folder are shown relative (`.\sub\file.txt`), all others absolute. Names with spaces are quoted.
  - If the command is still waiting at the prompt (you haven't typed in the terminal), assigning a variable or opening another folder in the file panel rewrites the line, so you can go and pick files after choosing the command.
  - The terminal's top bar has a **Global Var** button. The button appears only while a variable has a value. Its dropdown lists the variables that are set, each with its full value (relative to the current folder) and an X to clear it. The right-click menu shows the value (`Assign to {SELEC}=.\a.txt`).
  - Values live in memory only and are gone when the app closes.
  - **Your own variables.** Settings (gear) now has a left bar with **Commands** and **Global Var**. Commands shows its groups as tabs on the right. Global Var adds, renames and deletes variables (`{SELEC}` and `{DEST}` are just the starting two). Each variable chooses what Assign stores: every selected item, or only the right-clicked item. Renaming keeps the value and updates `{OLD}` in your commands. The variable list is saved; the values are not.
  - Right-click shows one entry, **Assign to Global Var**, with a submenu listing every variable and its value.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- **The search box is now a floating two-line box,** 50% wider (360 px instead of 240 px). Long queries wrap and can be scrolled when they need more than two lines. The header keeps its height; the box floats over the panels below. Enter adds no line break, and pasted line breaks become spaces. Error and note bubbles and the `?` options panel now open below the box.

### Fixed
- **The Assign to Global Var submenu opened at the top of the right-click popup** instead of level with its row. It now opens beside its row (and slides up if it would run past the bottom of the window). The same fix applies to the *New* submenu.

## 0.5.3 (2026-10-01)

### Fixed
- **Bulk Rename, Numbering and `{n}`: a Step of 0 is now allowed.** Before, a Step of 0 was silently turned into 1, so `1.txt`..`9.txt` with Start 0, Step 0, Digits 1, *before the name* gave `01`, `12`, `23`... instead of `01`..`09`. Now Step 0 means every item gets the same number.
- **Typed numbers are never changed silently.** A wrong value (empty, text, negative, a decimal, out of range) now shows a message naming the rule and the allowed range, for example *Rule 2 (Numbering): Step must be a whole number from 0 to 999999, not "abc"*. Rules that are switched off are not checked.

### Added
- Regex help recipe **A single digit 1..9 to 01..09** (Find `^(\d)$`, Replace `0$1`): pads only names that are exactly one digit.

## 0.5.2 (2026-10-01)

### Added
- **Bulk Rename.** Select 2 or more items and press **F2** (or right-click, *Bulk Rename...*) to rename them all by rules:
  - **Include sub-folders** (off by default): also rename everything inside the selected folders, at any depth. Off means only the selected items. With one folder selected, right-click offers *Bulk Rename inside this folder...*. At most 20,000 items at a time.
  - **Find & Replace** in plain text or regular expression (same engine as the `filename:` search, with `$1` / `${1}` in the replacement), applied to the name, the extension or both.
  - **Change case** (lower, UPPER, Title, Sentence) and **Numbering** (start, step, zero padding, before / after / instead of the name, restart per folder). Numbers follow the file panel's order.
  - **Insert / Remove**: add text at the start, at the end of the name, or before a character number; or remove the first N, the last N, or N characters from a position.
  - **Extension**: set it (optionally only for files that now end in a list such as `jpeg, jpe`), lower or upper case it, or remove it. Folders are never changed.
  - **Name template**: build the name from your own text and tokens: `{name}`, `{ext}`, `{parent}` (the folder name), `{n}` / `{n:3}` (a counter), `{date}` / `{date:yyyyMMdd}` (the file's modified date) and `{today}`. Click-to-add token buttons, and clear messages for a wrong token or an unclosed brace.
  - **The rules are a list you build**: add rules of any kind, as many as you like (even the same kind twice), change their order with the up and down arrows, switch one off, or remove it. They run from top to bottom, and each Numbering or `{n}` counter counts on its own. A rule that is switched off folds up to one line, so the preview keeps its room.
  - **"If a new name is already taken"**: by default the item is **skipped** (not renamed) and the rest go ahead. The first item keeps a name several items want, and a file that stays is never taken over. Skipped items are listed dimmed and counted. The other two choices are *show a problem* (Rename is blocked until you fix it) and *add (2), (3)...* (colliding names get a free " (2)", " (3)").
  - **Presets**: twelve built-in ones (such as "Spaces to underscores", "File's own date in front" and "Extension .jpeg to .jpg") plus your own, saved by name (up to 30) and remembered after a restart. A preset keeps the whole list of rules in order, and presets saved by the earlier version still load.
  - **Show only problems** in the preview, and character-by-character highlighting of what changed in each name.
  - **Preview on demand**: nothing is computed while you type; click **Preview** (or press Enter). The preview lists only the names that will change, with the changed part highlighted. Rename is disabled until the preview matches the current rules, and while a ticked row has a problem.
  - Each row can be left out with its checkbox, and the remaining rows are re-checked straight away.
  - **Safety:** empty names, illegal characters, reserved Windows names, too-long names, duplicate names and names that already exist are flagged. Everything is checked again just before renaming. Swaps and chains (`a` to `b`, `b` to `a`) work, folders can be renamed together with their contents, and if one rename fails the whole batch is rolled back.
  - **Undo:** an Undo button after renaming, or **Ctrl+Z** (asks first). The last 5 batches are remembered, even after a restart.
  - Works on search results from different folders, and on 20,000 items at a time (1,500 items preview in about a quarter of a second).

- **F2 on a single item** opens the Rename box (with 2 or more items it opens Bulk Rename). The box selects just the name, not the extension, Enter renames and Esc closes it.

- **`FEATURES_SPEC.md`**: a user manual and feature specification covering every feature (navigation, file operations, search syntax, preview, terminal, Settings, shortcuts, limits and known issues). It includes a regular-expression guide for `filename:` (supported syntax, sample names with searches and results, and what isn't supported), and the samples are checked by an automated test.

### Fixed
- **Single Rename of a search result showed `./sub/file.txt` as the name** in the Rename box, which would have renamed to the wrong path. It now shows the real file name.
- **Single Rename now accepts a change of letter case only** (`photo.JPG` to `photo.jpg`). It used to refuse with "already exists".
- **Image preview keys no longer fire while you type.** With an image in the preview drawer, arrow keys, Home/End, PageUp/PageDown, `+`, `-`, `1`, `0`, `F` and `L` also acted on the image while you typed in the search box, the path bar, dialogs or the Go-to box (for example Left Arrow changed the image, `+` zoomed it). They are now ignored in any text field. The terminal was never affected.

## 0.5.1 (2026-10-01)

### Added
- **Search query language.** The search box accepts filters, and all terms must match:
  - `filename:<regex>` matches the name against a regular expression.
  - `filesize:0-1M`, `250K-1.2M`, `800M-1G`, `1G+` (also `-10K`, `>1M`, `<100K`, `0`).
  - `filetype:exe`, with comma lists (`jpg,png`) and groups (`image`, `video`, `audio`, `doc`, `archive`, `code`, `folder`, `file`).
  - `filedate:2026`, `2026-07`, `2026-07-06`, `-07-06`, `-07-`, `--06`, ranges (`2026-01..2026-03`) and relative dates (`7d`, `today`, `yesterday`).
  - `!` excludes a term (`!filetype:tmp`). Quotes keep spaces together (`"my file"`). Short forms: `name:`, `size:`, `type:`, `ext:`, `date:`.
- **Folder size search.** `type:folder size:>20G` lists folders by the total size of everything inside them. Folder results show that total in the Size column.
- **Search help.** A `?` button next to the search box opens a cheat sheet, and clicking an example adds it to the search.
- **Search errors in plain words.** A query that can't be read gets a red border and a message instead of silently finding nothing. A "Searching..." note shows during long scans.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- **Dates are shown in local time.** The Date Modified column used to show UTC. Zip timestamps and `filedate:` use local time too.
- **Search runs in the background.** It waits for a pause in typing, a newer search cancels an older one, and the window stays responsive.

### Fixed
- **Right-click menus stay fully on screen.** Near the bottom of the screen the menu opens upward, and near the right edge it moves left (the "New" submenu opens left). This applies to the file panel, folder tree and Quick Access menus.

### Notes
- The 0.5.1 installers were built twice under the same file names. The first build (2026-09-30) had the same features as 0.5.0 below. The second added everything in this section.

## 0.5.0 (2026-09-30)

### Already in 0.5.0 before this log started (from `boonsh-PRD.md`)
- Double-click opens files in their default Windows application.
- Eye icon toggles the preview drawer (Ctrl+P).
- Two-step command helper menu (Basic, Network, System commands).
- Clean `Surface >` / `admin >` prompt.
- Natural number sorting of files, a one-line status bar, and terminal clipping and auto-scroll fixes.

### Added
- **Two-way folder sync.** Typing `cd` in the terminal now updates the file panel (the other direction already existed).
- **Settings (gear icon, next to the Eye icon).** Add, edit, delete and move the terminal's helper commands. There is a new **Customize** group, and a Reset to defaults button.
- **Select multiple files.** Ctrl+Click, Shift+Click and Ctrl+A; the status bar shows the count and total size, and dragging several files into the terminal drops all their paths.
- **Cut, Copy, Paste and Delete** with Ctrl+X, Ctrl+C, Ctrl+V and Del, the right-click menu and header icons. Cut items are dimmed, pasted files never overwrite (names like `file - Copy.txt`), and Delete moves everything selected to the Recycle Bin.
- **Compress to ZIP / Extract ZIP** in the right-click menu. Both never overwrite and run in the background.
- **Open a folder from the command line.** `boonsh.exe "C:\some\folder"` starts there. Switching between Administrator and normal mode now keeps the current folder.
- **Compact header.** Icons sit closer together, with a divider between the navigation and clipboard icons.

### Changed
- The command line panel is hidden when boonsh starts, and its shell is only started the first time you show it (terminal icon, command palette or the AI Assistant). Lower memory and a faster start for sessions that never need it; hiding it afterwards still keeps the shell running.
- The terminal uses the app's fixed-width font (Cascadia Code) at 12px, the same text size as the file panel.

### Fixed
- The window title now shows the current path (missing window permissions were blocking it).
- Pressing Del while typing in the terminal or any text box no longer asks to recycle the selected file.
- Removed the unused legacy `xterm` package.
