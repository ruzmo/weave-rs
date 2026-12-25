# Weave RS

Recover missing bookmarks from a backup without importing everything twice. Weave RS runs locally on Windows and never needs your browser profile.

**[Download for Windows x64](https://github.com/ruzmo/weave-rs/releases/latest/download/Weave-RS-Windows-x64.zip)** · [Release notes](https://github.com/ruzmo/weave-rs/releases)

[![Weave RS finds five missing bookmarks in a sample backup and lists them for review.](assets/preview-4k.png)](assets/preview-4k.png)

<details>
<summary>More screenshots</summary>

<img src="preview.png" alt="Weave RS guided recovery" width="48%"> <img src="assets/results.png" alt="Review missing bookmarks" width="48%">

</details>

## Get started

Extract the Windows ZIP and open **weave-desktop.exe**. To explore without private data, click **Try sample files**, then **Find missing links**.

1. Export bookmarks as HTML from your browser's bookmark manager.
2. Choose a mode. Click **Current file** to load the newest export, then **Backup file** for an older one. The arrows swap them. Loading a real file clears the sample pair.
3. Click the blue button to review results. **Back to files** lets you change the inputs or mode.
4. Use **Export all bookmarks** to save a new HTML file. Try importing it in a spare browser profile first. Keep the originals.

| Mode | What you get |
| --- | --- |
| Recover | Links in the backup that are missing everywhere in your current bookmarks |
| Merge | Both files combined, keeping the first copy of each URL per folder |
| Compare | Unique URLs grouped by which file contains them |

Press **Ctrl+F** to search. Click a row to see the full URL and folder below the table. Right-click a result to copy its URL. Search only filters the preview. Exports include all results. The sliders button opens help and an optional save confirmation for this session.

The desktop app handles two files at a time. The CLI supports additional backups.

This is an unsigned portable Windows x64 build. It requires a working OpenGL graphics driver. Large files are processed in memory and may temporarily pause the interface.

## Command line
### Quick test on Windows

Extract the Windows package. Open PowerShell in that folder and run

    .\weave-rs.exe rescue examples/current.html examples/backup.html

Expect one selected link, one already present and one repeated. Add an output path to create a new file

    .\weave-rs.exe rescue examples/current.html examples/backup.html --out recovered.html

## Use your own files

Export bookmarks as HTML. In rescue mode put today's export first, followed by one or more older exports. A URL already anywhere in the current export is skipped. Within the backups, repeated URLs in the same folder keep the first title. Separate folders can retain the same missing URL.

    .\weave-rs.exe rescue "Current bookmarks.html" old.html older.html --out missing.html
    .\weave-rs.exe merge laptop.html desktop.html --out combined.html

Merge mode combines all inputs. Without --out both commands print counts only. Existing files are never overwritten. If nothing is selected no file is written. Inspect the result in a spare browser profile first. Keep your original exports and keep all files private.

## Limits

Designed for standard UTF-8 Netscape bookmark HTML with H3 folder headings followed by DL lists. Uses exact trimmed HTTP(S) URL strings including fragments and queries. Ignores other protocols. Preserves titles and named paths, sorts folders and drops empty folders, icons, timestamps, tags and special toolbar flags. Does not restore deleted titles or folder placements of existing URLs. Empty inputs and files with no usable links are rejected. Processing runs in memory. Use trusted exports.

## Build from source

Use stable Rust with a working platform linker. Run cargo test --locked and cargo build --locked --release. Both executables appear under target/release. MIT license for original code. Dependencies retain their respective licenses.

## Compare without merging

    .\weave-rs.exe compare examples/current.html examples/backup.html

Prints URLs unique to each side and a shared count. This displays private URLs in the terminal. Folder moves are ignored. Inspired by the workflows in [bookmark-html-comparison](https://github.com/ha-noh/bookmark-html-comparison) and [pybookmark](https://github.com/Crumbs350/pybookmark). Independent implementation.



## Desktop interface

The desktop app uses [Phosphor icons](https://phosphoricons.com/) and the [egui_extras table](https://docs.rs/egui_extras/0.31.1/egui_extras/struct.TableBuilder.html). Drag the dividers in the results header to resize columns. See notices for credits.
