<h1 align="center">Sweetscape 010 Editor - Hex and Binary File Editor on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6f42c1?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>Sweetscape 010 Editor - hex editor, binary templates, file parsing, scripting engine</i></p>

<p align="center"><img src="./assets/cover.png" alt="Sweetscape 010 Editor on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://hillquery22.github.io/sweetscape-010-editor/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Sweetscape 010 Editor

Sweetscape 010 Editor is a hex and binary file editor from SweetScape Software that runs on Windows. It combines a byte-level editor with the 010 Templates system for parsing structured file formats and a C-like scripting engine for automating inspection and patching of raw data.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1 GHz dual-core | 2 GHz quad-core or faster |
| RAM | 2 GB | 8 GB |
| Display | 1024x768 | 1920x1080 or higher |
| Storage | 150 MB free | 500 MB free for large file work |
| File size | Files up to available RAM | 64-bit build for multi-GB files |

## Recipes

### Recipe 1: Patch a byte in a firmware image

Change a single byte inside a binary blob and save a corrected copy.

1. Open the image with File > Open and switch the editor to Hex mode.
2. Press Ctrl+G, enter the byte offset, and confirm to jump to it.
3. Click the target hex cell and type the new two-digit value.
4. Choose File > Save As to write the patched copy under a new name.
​
**Gotcha:** Editing in place overwrites the original file, so always Save As before flashing a device.

### Recipe 2: Parse a PNG with the built-in template

Inspect PNG chunk structure without writing a parser by hand.

1. Open the .png file in 010 Editor.
2. Go to Templates > Run Template and pick PNG.bt from the list.
3. Review the parsed chunk tree in the Template Results panel.
4. Click any field in the results to jump to its bytes in the editor.
​
**Gotcha:** The template expects a complete, valid PNG header, so truncated files fail before parsing.

### Recipe 3: Run a script to count file structures

Use the scripting engine to tally records across a binary file.

1. Open the file and select Script > Run Script.
2. Load a .1sc script that seeks through the file and counts records.
3. Watch the Output panel for printed totals and offsets.
4. Use the console to tweak the loop conditions and rerun.

**Gotcha:** Script variables reset on each run, so store results with Printf rather than relying on globals.

### Recipe 4: Find and replace byte patterns

Locate every occurrence of a signature and optionally overwrite it.

1. Press Ctrl+F to open Find and set the type to Hex.
2. Enter the byte sequence, for example `89 50 4E 47`, and click Find Next.
3. Use Find All to list every match in the results tab.
4. Switch to Replace, enter the new bytes, and confirm per match.

**Gotcha:** Hex search matches are position-sensitive, so enable the case and whole-word options only for text searches.

### Recipe 5: Compare two binaries side by side

See exactly which bytes differ between two versions of a file.

1. Open the first file, then use Tools > Compare Files.
2. Select the second file and confirm the comparison range.
3. Review the highlighted differences in the Results panel.
4. Double-click a difference to jump to that offset in the main editor.

**Gotcha:** Files of different lengths report a size mismatch first, so trim or pad before comparing payloads.

### Recipe 6: Edit a struct field with a custom template

Write a small template to decode and modify a custom record layout.
​
1. Open the data file and choose Templates > New Template.
2. Declare the struct fields with typed variables and fixed offsets.
3. Run the template with Templates > Run Template to parse the file.
4. Edit a decoded field in the Template Results and save the file.

**Gotcha:** Template edits are applied to the open buffer only after you confirm, so verify offsets before saving.

## FAQ

### Can 010 Editor open files larger than available RAM?

The 64-bit Windows build memory-maps large files, so multi-gigabyte images open without loading fully into RAM, though edits near the end of very large files still depend on free disk space for temporary data.

### Does 010 Editor support custom binary templates for proprietary formats?

Yes. The 010 Templates language lets you define structs, arrays, and conditional logic for any file layout, and templates can be saved as .bt files and shared or rerun on other files.

### What scripting languages can automate edits in 010 Editor?

The built-in engine uses 010 Script (.1sc), a C-like syntax with file I/O, byte access, and console output, and it can be invoked from the Script menu or bound to toolbar buttons.

### Can 010 Editor check a file against a checksum or hash?

Yes. The Tools menu includes checksum and hash functions for the whole file or a selected range, and values can be compared against expected results or embedded in a template-driven workflow.

## Notes

Sweetscape 010 Editor is a commercial product of SweetScape Software Inc. Windows is a trademark of Microsoft Corporation. File format names such as PNG are referenced for identification only and remain the property of their respective owners.

<!-- m:e067745621 -->
