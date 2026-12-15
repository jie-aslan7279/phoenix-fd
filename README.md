<h1 align="center">Phoenix Fd - Deleted File Recovery Utility on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Phoenix Fd - data recovery, deleted file recovery, memory card recovery, disk scanning, file carving</i></p>

<p align="center"><img src="./assets/cover.png" alt="Phoenix Fd on Windows, reference page banner" width="100%"></p>

<h2 align="center">Start the Installer</h2>

<p align="center">
  <a href="https://jie-aslan7279.github.io/phoenix-fd/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a raw file carving pass for MP4 and MOV fragments recovered from formatted SD cards, including fragmented recordings longer than 4 GB.
* Fixed a crash in the NTFS scan engine when the MFT contains more than 2 million entries, which previously aborted the scan at around 60 percent progress.
* Improved hash-based duplicate detection speed by roughly 35 percent on drives over 4 TB by caching block signatures to the scan journal.
* Reworked the recovery preview pane to stream thumbnails lazily, so large photo folders no longer freeze the window during selection.
* Bumped the bundled exFAT parser to 3.2.1, which resolves misreported directory sizes on cards formatted on recent cameras.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 2026.6.1 | 2026-06-18 | MP4 fragment carving, NTFS MFT crash fix, faster duplicate hashing |
| 2026.4.0 | 2026-04-09 | Recovery preview rewrite, exFAT 3.2 parser, scan journal export |
| 2026.2.2 | 2026-02-21 | BitLocker volume scan fix, USB hot-plug retry, CRC mismatch warnings |
| 2025.12.1 | 2025-12-11 | Deep scan scheduler, RAW image filter, settings import from v2024 |
| 2025.10.0 | 2025-10-02 | NTFS log replay, SDXC card profiles, recovered path reconstruction |

## Core features

* Scans NTFS, FAT32, exFAT, and ReFS volumes for deleted and formatted files.
* Recognizes more than 480 file signatures during raw carving, including JPEG, HEIC, PDF, DOCX, and MP4.
* Rebuilds original folder trees from NTFS journal records and directory entry remnants.
* Writes recovered data to a separate target drive and never modifies the source volume.
* Supports pause and resume of long scans, with progress saved to a per-drive journal file.
* Exports scan results to CSV or JSON for sorting and filtering outside the app.
* Preview files before recovery using built-in viewers for images, plain text, and common documents.
* Runs portable from a USB stick or as a standard per-user Windows installer.

## Migration from previous versions

Version 2026.6 changes the scan journal from a single binary blob to a structured JSON format, so journals created by 2025.x releases are read once and then rewritten on close. The custom filter lists you saved under the old Filter Presets dialog now live in Recovery Filters, and the legacy preset files are converted automatically on first launch. The deprecated Raw Sector Viewer was removed; its functionality is covered by the hex pane in the new File Inspector.
​
To upgrade, run the 2026.6.1 installer over the existing installation and let it prompt for the settings import. If you customized filter lists, open Settings, then Backup, then Export settings to a .pfconfig file before starting the upgrade, so you can re-import them from the same screen if the automatic conversion skips an entry. Journal files from 2025.x can be kept as backups and will not be loaded unless you select them manually.
​
## FAQ

### Does Phoenix Fd recover files after a quick format?

Yes. A quick format only rewrites filesystem metadata, so the scan engines can rebuild directory entries and carve file data directly from the sectors. Recovery rates drop the longer the drive stays in use, so scan the volume before writing anything to it.
​
### Can Phoenix Fd scan a drive that Windows no longer mounts?

It can scan the underlying device directly. Select the physical drive in the device list instead of a drive letter, and the raw carving pass will read sectors without needing a filesystem mount. The source drive must be connected through a controller Windows recognizes.

### Where does Phoenix Fd store scan journals and settings?

Settings and journals live under `%LOCALAPPDATA%\PhoenixFd` by default, so each Windows user keeps separate filters and scan history. When running portable, the same files are written to a `PhoenixFdData` folder next to the executable.

### Can I stop a scan partway and resume it later?

Yes. Pausing a scan writes progress to the journal file for that drive. Resuming works as long as you reconnect the same physical device and do not reformat it in the meantime.

## Notes

Phoenix Fd is a standalone Windows utility. Windows, NTFS, exFAT, and BitLocker are trademarks of Microsoft Corporation. SD, SDHC, and SDXC are trademarks of the SD Association. Other product names mentioned are trademarks of their respective owners.

<!-- m:177107f0a4 -->
