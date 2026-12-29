# ChenER Studio

Draw **Chen notation entity–relationship diagrams** for database design. Build a model across multiple pages, label relationships and cardinalities, then export a page or a selected frame as PNG or PDF. No account, database server, or API key is required.

**[Open in your browser](https://chen-studio.netlify.app/)** · [Full release](https://github.com/Luka-Beradze/ChenER-Studio/releases/tag/v1.1.0) · [Lite release](https://github.com/Luka-Beradze/ChenER-Studio/releases/tag/lite-v1.1.0) · [Report a bug](https://github.com/Luka-Beradze/ChenER-Studio/issues/new)

## Which version should I download?

For most Windows users, start with **Lite Setup**. Choose **Full** if you need the bundled Chromium engine or already have work saved in the Electron app. On macOS or Linux, choose the Lite package for your platform.

> **Already using ChenER Studio?** Full, Lite, and the browser app save work separately. Open the edition you used before to find your diagrams. Back up your work before switching editions or removing an app.

| Platform and use | Download · 1.1.0 | Size |
| --- | --- | ---: |
| Windows x64 · everyday use | [Lite Setup](https://github.com/Luka-Beradze/ChenER-Studio/releases/download/lite-v1.1.0/ChenER-Studio-Lite-Setup-1.1.0.exe) | 1.99 MB |
| Windows x64 · run without installing | [Lite Standalone](https://github.com/Luka-Beradze/ChenER-Studio/releases/download/lite-v1.1.0/ChenER-Studio-Lite-Standalone-1.1.0.exe) | 8.69 MB |
| Windows x64 · bundled Chromium | [Full Setup](https://github.com/Luka-Beradze/ChenER-Studio/releases/download/v1.1.0/ChenER-Studio-Setup-1.1.0.exe) | 109.87 MB |
| Windows x64 · bundled Chromium, no installer | [Full Portable](https://github.com/Luka-Beradze/ChenER-Studio/releases/download/v1.1.0/ChenER-Studio-Portable-1.1.0.exe) | 109.65 MB |
| macOS · Apple silicon and Intel | [Lite Universal ZIP](https://github.com/Luka-Beradze/ChenER-Studio/releases/download/lite-v1.1.0/ChenER-Studio-Lite-1.1.0-macOS-universal.zip) | 4.98 MB |
| Linux · Ubuntu 24.04+ on AMD64 / x86-64 | [Lite Debian package](https://github.com/Luka-Beradze/ChenER-Studio/releases/download/lite-v1.1.0/ChenER-Studio-Lite-1.1.0-amd64.deb) | 3.75 MB |

Full and Lite share the same diagram editor. Full uses Electron and includes its browser engine. Lite uses Rust, Tauri, and the system webview. The table shows download sizes, which exclude any additional runtime downloads and installed files.

**Setup** installs the app. **Standalone** and **Portable** open directly. Carrying the executable to another PC does not transfer your diagrams. GitHub’s **Source code** archives are for developers.

[Installation](#installation) · [First diagram](#your-first-diagram) · [Shortcuts](#keyboard-and-mouse-shortcuts) · [Backups](#saving-and-backups) · [Troubleshooting](#troubleshooting) · [Build from source](#build-from-source)

## Installation

You only need **one** download. Node.js, Rust, Git, and programming tools are only needed for development.

### Windows

1. Choose the x64 download above. Lite needs the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/#download). If Windows reports it missing, install the Evergreen Runtime and reopen Lite. Full includes its own runtime.
2. For **Setup**, open the downloaded EXE, follow the installer, then launch ChenER Studio or ChenER Studio Lite from Start. For **Standalone** or **Portable**, keep the EXE in a folder you control and double-click it.
3. Create a test page, close the app, then reopen the same edition to check that your work is there.

The Windows builds are unsigned. Windows may warn about an unknown publisher. Download only from this repository and check the file before running it. You do not need to start the editor as administrator for normal use.

### macOS

1. Download the universal ZIP and double-click it in Finder.
2. Drag **ChenER Studio Lite.app** into **Applications** and launch it from there.
3. The app is ad hoc signed and has not been notarized by Apple. If macOS blocks it, check the download and follow [Apple’s guidance for apps from unidentified developers](https://support.apple.com/en-us/102445). Keep system protections enabled.

### Linux

The published package targets **Ubuntu 24.04 or newer on x86-64** and uses WebKitGTK 4.1. In a terminal, change to the folder containing the download and install it with APT so dependencies are resolved.

```bash
cd ~/Downloads
sudo apt install ./ChenER-Studio-Lite-1.1.0-amd64.deb
```

Launch **ChenER Studio Lite** from the applications menu or run `chener-studio`. For another distribution or CPU architecture, see [Build from source](#build-from-source).

<details>
<summary>Verify a Lite download with SHA-256</summary>

Download [SHA256SUMS.txt](https://github.com/Luka-Beradze/ChenER-Studio/releases/download/lite-v1.1.0/SHA256SUMS.txt) from the same release. Run the command for your file in the download folder and compare the full hash with its matching line. If they differ, discard the download and check the version and filename.

**Windows PowerShell** · substitute the Standalone filename if needed.

```powershell
Get-FileHash .\ChenER-Studio-Lite-Setup-1.1.0.exe -Algorithm SHA256
```

**macOS**

```bash
shasum -a 256 ChenER-Studio-Lite-1.1.0-macOS-universal.zip
```

**Linux**

```bash
sha256sum ChenER-Studio-Lite-1.1.0-amd64.deb
```

The checksum list covers Lite only. It helps detect a changed or incomplete file, but does not identify the publisher.

</details>

## Your first diagram

Try modeling a university where each student can take several courses and each course can have several students.

1. **Add two entities.** Drag two rectangles from the palette to the canvas. Double-click their labels, type `Student` and `Course`, and press Enter after each.
2. **Add a relationship.** Place a diamond between the entities and name it `Enrolls in`.
3. **Connect the shapes.** Press **L** and drag from Student to Enrolls in. Repeat from Enrolls in to Course. Press **V** to return to selection.
4. **Show the cardinalities.** Select the first line and put `M` at the Student end. On the second line put `N` at the Course end. The inspector’s **Start** is where you began dragging, and **End** is where you released. Drag labels away from overlapping lines.
5. **Mark a key.** Add an oval named `StudentID`, connect it to Student, then select the oval and press **U** to underline it. Repeat with `CourseID`.
6. **Share the result.** Fit the diagram into view and choose **Export PNG** or **Export PDF** in the toolbar. To export just one part, place a frame around it, double-click the frame border, and use the frame export buttons in the inspector.

### More modeling tools

| To show | Use |
| --- | --- |
| Weak entity or identifying relationship | Select the rectangle or diamond and press **D** for a double outline. |
| Multivalued or derived attribute | Use **D** on an oval for a double outline, or enable **Derived** for a dashed outline. |
| Total participation | Select the connector and press **D** for a double line. |
| Specialization | Add a generalization circle. Choose **d** for disjoint or **o** for overlapping subclasses. |
| A role or other annotation | Edit a connector’s middle label, or add plain text to the canvas. |
| A separate view of the model | Create a page from the toolbar. Use the page selector to switch, rename, or delete pages. |

Use the toolbar to toggle the grid, dark mode, or the simplified interface. Return to the full interface to see more labels and controls. The editor is a drawing tool. It does not connect to a database or generate SQL.

## Keyboard and mouse shortcuts

Use these with the canvas focused. On macOS, use **Command** in place of **Ctrl** and **Option** in place of **Alt**.

| Action | Shortcut |
| --- | --- |
| Select and move | **V** |
| Straight or right-angle connector | **L** or **O** |
| Add to or remove from a selection | **Shift + click** |
| Duplicate shapes | **Ctrl + drag** |
| Pan across empty canvas | Middle-button drag or **Alt + drag** |
| Zoom around the pointer | **Ctrl + mouse wheel** |
| Add a bend to a straight connector | **Alt + click** the line |
| Edit text | Double-click, then **Enter** to accept or **Esc** to cancel |
| Select a frame to move or resize it | Double-click its border |
| Toggle double outline or line, underline, bold | **D**, **U**, **B** |
| Move a shape one layer backward or forward | **[** or **]** |
| Undo or redo | **Ctrl + Z** or **Ctrl + Shift + Z** |
| Delete selection | **Delete** or **Backspace** |

## Saving and backups

ChenER Studio automatically saves a local workbook with its pages. There is no cloud sync. **PNG and PDF are presentation copies. They cannot be reopened as editable workbooks.** PDF export embeds a rendered image. For a report, export each page separately or use **Copy PNG** to paste into another application.

| Edition | Where the workbook lives |
| --- | --- |
| Browser | Site storage in the current browser profile. Clearing site data or closing a private session can remove it. |
| Full | Local storage in the Electron app profile. On Windows, look under `%APPDATA%\ChenER Studio`. Close the app before backing up the entire profile. |
| Lite · Windows | `%APPDATA%\com.lukaberadze.chener.rust` |
| Lite · macOS | `~/Library/Application Support/com.lukaberadze.chener.rust` |
| Lite · Linux | `~/.local/share/com.lukaberadze.chener.rust` by default, or under `$XDG_DATA_HOME` if set |

Lite shares its data folder with the earlier ChenER Studio Rust app. It saves the current workbook as `workbook.json` and keeps the previous distinct save as `previous.json`. This backup changes as you edit. Copy both files to a separate folder periodically.

**To recover a Lite workbook**

1. Close Lite and any earlier Rust edition. Copy the entire data folder somewhere safe.
2. If `previous.json` exists, rename the current `workbook.json` to an unused name, then **copy** `previous.json` to `workbook.json`.
3. Reopen Lite and check the pages. If recovery fails, keep the original copies. A pending save in webview storage can also be replayed at startup.

**To update**, back up first, close the app, then install the newer build of the same edition. For a standalone or portable build, replace the executable. Keep the backup until you have checked your pages.

## Troubleshooting

| Problem | What to check |
| --- | --- |
| My diagram is missing | Reopen the same edition, OS account, and browser profile. Check the page selector before creating a new diagram. |
| Lite opens a blank window on Windows | Check WebView2. If your PC cannot use that runtime, Full is available, with separate storage. |
| I cannot select a frame or move shapes | Press **V**. Double-click the frame border to select it. Double-click the title to rename it. |
| Copy PNG fails | Use **Export PNG** and insert the saved image instead. |
| Lite reports a save error | Keep the app open, check disk space and folder permissions, and export a visual copy before troubleshooting. |
| The download contains source folders | Choose a named EXE, universal ZIP, or DEB from the table above. |

For a [bug report](https://github.com/Luka-Beradze/ChenER-Studio/issues/new), include your OS, edition, version, steps to reproduce, and the exact error. Remove private diagram data from screenshots.

## Build from source

Use [Git](https://git-scm.com/downloads) and [Node.js 24 with npm](https://nodejs.org/). The two editions use different branches. Pick one set of commands below.

<details>
<summary>Full and browser editor · main branch</summary>

```bash
git clone --branch main https://github.com/Luka-Beradze/ChenER-Studio.git
cd ChenER-Studio
npm ci
npm test
npm run build
npm start
```

For browser development, run `npm run dev` and open the local URL printed by Vite. For Electron, rebuild after editing the frontend before running `npm start`.

To create the Windows installer and portable EXE on Windows, run `npm run dist:win -- --publish never`. Electron Builder writes the files to `build-desktop/`.

</details>

<details>
<summary>Lite desktop · rust-lite branch</summary>

Install [stable Rust](https://rustup.rs/) and the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/). Windows builds need MSVC C++ Build Tools and WebView2. macOS builds need Apple’s developer tools. Linux builds need the WebKitGTK development packages and related system libraries.

```bash
git clone --branch rust-lite https://github.com/Luka-Beradze/ChenER-Studio.git ChenER-Studio-Lite
cd ChenER-Studio-Lite
npm ci
npm test
npm run build
cargo test --release --locked --manifest-path src-tauri/Cargo.toml
cargo run --release --locked --manifest-path src-tauri/Cargo.toml
```

To package the app, run the command for your host OS from the project root.

**Windows**

```powershell
npx --yes --package @tauri-apps/cli@2 tauri build --bundles nsis
```

**macOS universal**

```bash
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npx --yes --package @tauri-apps/cli@2 tauri build --target universal-apple-darwin --bundles app
```

**Ubuntu**

```bash
npx --yes --package @tauri-apps/cli@2 tauri build --bundles deb
```

Look under `src-tauri/target/release/bundle/` or `src-tauri/target/universal-apple-darwin/release/bundle/` on Mac. The [Lite workflow](https://github.com/Luka-Beradze/ChenER-Studio/blob/rust-lite/.github/workflows/lite.yml) lists the Linux packages, signing steps, and launch tests used for the published builds.

</details>

## License

[MIT](LICENSE) · Luka Beradze
