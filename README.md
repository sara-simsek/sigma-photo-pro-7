<h1 align="center">Sigma Photo Pro 7 - X3F RAW Development Console for Windows 10/11</h1>

<p align="center"><i>A reference for photographers and retouchers who develop Sigma X3F files on Windows, covering exposure and color controls, noise reduction, batch export, CLI usage, and known issues. It documents paths, settings, shortcuts, and the RAW pipeline in enough depth to work without the manual.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ea580c?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Sigma Photo Pro 7 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sara-simsek.github.io/sigma-photo-pro-7/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Sigma Photo Pro 7 is the vendor-supplied RAW developer for X3F files from Sigma cameras (fp, sd Quattro, dp Quattro, and earlier Foveon and Bayer generations). It decodes the sensor data, applies exposure, white balance, and noise reduction, and writes finished JPEG or TIFF files for downstream editing.

### What It Does

Reads an X3F container, reconstructs the three-layer Foveon (or Bayer) data, applies per-image adjustment groups, and exports to 8-bit or 16-bit TIFF, JPEG, or the intermediate Sigma RAW format. It also supports batch processing through a filmstrip and queue.

### Who It Is For

Owners of Sigma bodies who need the reference demosaic and color engine before sending files to Lightroom, Capture One, or Photoshop. Administrators and power users typically use the CLI and batch queue instead of the GUI for large shoots.

### What Ships in the Build

The main Sigma Photo Pro executable, a still-image developer, a batch export helper, a lens/body firmware checker, a `%PROGRAMDATA%` color profile bundle, and documented CLI switches for headless conversion.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU / Display | DirectX 11, 1280x720 | DirectX 12, 2560x1440, color-managed |
| Storage | 2 GB free for install, 20 GB for scratch | SSD with 100 GB free for RAW + TIFF work |
| RAW support | X3F from fp, sd Quattro, dp Quattro, SD1 | Same plus legacy SD9 through SD15 |

## Key Features

* **X3F Demosaic** , reconstructs Foveon three-layer data and Bayer data per camera body profile.
* **Exposure and Tone** , adjusts EV, highlight recovery, shadow lift, and tone curve before export.
* **White Balance** , applies preset and custom WB using a neutral reference or Kelvin input.
* **Noise Reduction** , controls luminance and chroma NR per ISO band and previews in the viewer.
* **Batch Queue** , processes a folder of X3F files to JPEG or TIFF with shared adjustment groups.
* **16-bit TIFF Export** , writes 8-bit or 16-bit TIFF plus JPEG at configurable quality.
* **Lens Correction** , applies the Sigma lens profile for vignetting and distortion.
* **Headless Conversion** , converts files via CLI for scripted or scheduled runs.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%APPDATA%\Sigma\PhotoPro7\settings.ini` | User preferences, last session, viewer layout |
| `%LOCALAPPDATA%\Sigma\PhotoPro7\cache\` | Decoded thumbnails and preview RAM-disk spillover |
| `%PROGRAMDATA%\Sigma\PhotoPro7\profiles\` | Body and lens color profiles, NR tables |
| `%PROGRAMDATA%\Sigma\PhotoPro7\firmware\` | Staged camera firmware packages for the checker |
| `%LOCALAPPDATA%\Sigma\PhotoPro7\logs\` | Rotating developer and export logs |
| `%APPDATA%\Sigma\PhotoPro7\queues\` | Saved batch queue and adjustment groups |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| Preview Quality | High | Lower to Medium on 4K displays for faster culling |
| Working Color Space | sRGB | Switch to Adobe RGB or ProPhoto for print pipelines |
| Export Bit Depth | 8-bit | Use 16-bit TIFF for downstream grading |
| Default Export Format | JPEG | Change to TIFF when round-tripping to an editor |
| Batch Threads | Auto (CPU count) | Cap at 4 if RAM pressure causes preview stalls |
| Scratch Disk | System temp | Point at a fast SSD with 100 GB free for batch runs |
| Log Level | Info | Set to Debug only when filing a bug with logs |

## Format Comparison

| Format | Bit Depth | Approx. Export Time per 24MP X3F | File Size (relative) | When to Pick |
|--------|-----------|----------------------------------|----------------------|--------------|
| JPEG (quality 90) | 8-bit | 1.2 s | 1x | Fast sharing, web delivery, client previews |
| JPEG (quality 100) | 8-bit | 1.6 s | 2.5x | Minimum-loss JPEG when TIFF is not accepted |
| TIFF (8-bit) | 8-bit | 2.0 s | 6x | Legacy editors and print shops that reject 16-bit |
| TIFF (16-bit) | 16-bit | 3.4 s | 12x | Grading in Lightroom, Capture One, Photoshop |
| Sigma RAW (X3F intermediate) | 16-bit | 2.8 s | 10x | Preserving full sensor data across sessions |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open X3F file or folder | `Ctrl+O` |
| Next image in filmstrip | `Right Arrow` |
| Previous image in filmstrip | `Left Arrow` |
| Zoom to fit | `Ctrl+0` |
| Zoom 100 percent | `Ctrl+1` |
| Toggle before/after adjustment | `\` |
| Reset current image adjustments | `Ctrl+R` |
| Apply adjustment group to selection | `Ctrl+Shift+A` |
| Open batch export dialog | `Ctrl+E` |
| Toggle preview render quality | `Ctrl+Q` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--input` | path | X3F file or folder to process |
| `--output` | path | Destination folder for exported files |
| `--format` | jpeg \| tiff \| x3f | Output format for the run |
| `--bitdepth` | 8 \| 16 | TIFF bit depth, ignored for JPEG |
| `--quality` | 1-100 | JPEG encoder quality |
| `--group` | name | Apply a saved adjustment group by name |
| `--recursive` | none | Recurse into subfolders of `--input` |
| `--log` | path | Write a debug log to the given file |

```bash
SigmaPhotoPro.exe --input "D:\Shoots\2024-05-fp" --output "D:\Exports" --format tiff --bitdepth 16 --quality 95 --recursive --log "%LOCALAPPDATA%\Sigma\PhotoPro7\logs\batch.log"
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | All files converted successfully |
| 1 | One or more inputs failed to decode |
| 2 | Invalid argument or missing `--output` |
| 3 | License or camera profile missing |
| 4 | Out of disk space or scratch disk full |

## Troubleshooting

### Preview renders blank or green on first open

Usually a stale decoded thumbnail in the cache after a driver or app update.
1. Close Sigma Photo Pro 7 completely from the tray.
2. Delete the contents of `%LOCALAPPDATA%\Sigma\PhotoPro7\cache\`.
3. Confirm the GPU driver is current and hardware acceleration is enabled in settings.
4. Reopen the X3F and wait for the first full render to complete before scrolling.

### Batch export stalls at 99 percent

A single file in the queue exceeds available scratch disk space or the free space check is stale.
1. Check free space on the scratch disk set in settings.
2. Move the scratch disk to an SSD with at least 100 GB free.
3. Confirm the input folder does not contain a partially copied X3F file.
4. Re-run with `--log` enabled to identify the blocking filename.

### Noise reduction invisible on Foveon files at high ISO

Per-ISO NR tables come from `%PROGRAMDATA%`, so a missing profile bundle silently disables NR.
1. Confirm the profile bundle for your camera body exists under `%PROGRAMDATA%\Sigma\PhotoPro7\profiles\`.
2. If absent, reinstall the latest Sigma Photo Pro 7 package.
3. Restart the app so the profile registry reloads.
4. Reopen the file and confirm NR previews update at 100 percent zoom.

### Camera not recognized by the firmware checker

USB mode or a driver mismatch prevents enumeration by the helper.
1. Set the camera to the mass-storage or PC-tethered mode documented for your body.
2. Use a known USB data cable, not a charge-only cable.
3. Reinstall the Sigma USB driver bundled with the installer.
4. Restart the firmware checker before retrying enumeration.

## FAQ

### Can Sigma Photo Pro 7 develop X3F files from third-party cameras?

No. The decoder is keyed to Sigma body profiles. Other RAW formats are not recognized, so use a different developer for non-Sigma files.

### Why is 16-bit TIFF slower than JPEG in batch runs?

The 16-bit TIFF path writes roughly twelve times the data per image and doubles decode work. Use 8-bit JPEG for culling and reserve 16-bit TIFF for files that go into an external editor.

### Can I run headless exports from Task Scheduler?

Yes. Point Task Scheduler at `SigmaPhotoPro.exe` with the CLI flags from the options table, set the working directory to the output folder, and capture the exit code to detect failed runs.

## Notes

Sigma, Foveon, and Sigma Photo Pro are trademarks of Sigma Corporation. This page documents the Windows build for Sigma camera owners. Windows 10 and Windows 11 are Microsoft trademarks. Camera firmware and color profiles are supplied by Sigma.