<h1 align="center">Output Rev Xl - Audio Restoration Suite on Windows 10/11</h1>

<p align="center"><i>Output Rev Xl is a multi-track audio restoration suite for Windows that repairs damaged, noisy, and clipped recordings. It is used by post-production engineers, archivists, and podcast editors who need to salvage audio that would otherwise be unusable.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-166534?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Output Rev Xl on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://proxylongwhite46.github.io/output-rev-xl/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Output Rev Xl

Output Rev Xl is a Windows desktop application for repairing and cleaning up recorded audio. It is developed by Output, a company known for music production software, and it stands apart from single-purpose noise reducers by combining spectral repair, click removal, declipping, and batch processing in one non-destructive editing environment. Where a typical DAW expects clean source material, Output Rev Xl is built around the assumption that the recording is already damaged and needs to be rescued.

The program was designed for post-production houses, broadcast facilities, and archives working with legacy tape transfers, field recordings, and interview audio on Windows 10 and 11. It reads common delivery formats such as WAV, AIFF, FLAC, and MP3, and it works alongside a conventional editor rather than replacing it, so restored stems can be exported straight into a mixing or mastering session. Batch queues let large archive jobs run overnight without supervision.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit), version 21H2 | Windows 11 (64-bit), latest release |
| CPU | Quad-core Intel or AMD, 2.5 GHz | Eight-core or higher, 3.5 GHz |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 2 GB VRAM | Dedicated GPU with 4 GB VRAM |
| Storage | 2 GB free for installation | SSD with 20 GB free for working audio |
| Audio format support | WAV, AIFF, FLAC, MP3 up to 96 kHz | WAV, AIFF, FLAC, MP3, OGG up to 192 kHz, 32-bit float |

## What It Does

* Repairs clicks, crackle, and digital dropouts by redrawing the waveform across the damaged region.
* Removes steady background noise such as hum, hiss, and room tone using a learned noise profile.
* Reconstructs clipped peaks in recordings that were captured too hot and restores headroom.
* Splits a session into multiple tracks and applies restoration per track with independent undo history.
* Processes folders of files in a batch queue with saved presets so long archive jobs run unattended.
* Exports restored audio to WAV, AIFF, FLAC, or MP3 while leaving the original file untouched.

## Why It's Useful

Old cassette and reel-to-reel transfers often arrive with a layer of hiss and the occasional pop that makes them painful to listen to. Output Rev Xl lets you sample a quiet passage, teach the noise remover what the background sounds like, and subtract it across the whole recording, which is far faster than drawing over every click by hand.

Interview and field recordings are frequently clipped because the recorder was set too high in the moment. The declipping tool rebuilds those flattened peaks from the surrounding waveform, so a ruined take can often be saved instead of rescheduled. For an archivist, that can mean the difference between preserving a recording and losing it.

Batch processing matters when you have hundreds of files and a deadline. You can build a chain of repairs once, save it as a preset, point Output Rev Xl at a folder, and let the queue run while you work on something else. Because edits are non-destructive, you can always go back to the original and try a different chain if the first result is not right.

## Getting Started

1. Run the installer from the download page, accept the license terms, and let setup finish before launching Output Rev Xl from the Start menu.
2. Open File > Open Audio and load a single damaged file so you can hear the source before changing anything.
3. Go to the Restoration panel and enable the Noise Remover, then click Learn Profile and select two seconds of background noise from the waveform.
4. Press Preview to hear the result, adjust the reduction amount with the slider, and apply when it sounds clean.
5. Choose File > Export Audio, pick a destination folder on a fast drive, and confirm the restored file plays back correctly.

## Common Tasks

**Clean up a noisy interview recording.** Open the file, select a silent passage, and click Learn Profile in the Noise Remover. Set the reduction slider to taste, preview, then export the cleaned track.

**Fix a clipped live recording.** Load the file and open the Declip module. Set the threshold just below the clipped peaks, run it across the whole selection, and audition the result before exporting.

**Restore a folder of tape transfers.** Choose File > Batch Processing, add the source folder, and select a saved preset that combines noise removal and click repair. Press Start and the queue processes each file in turn.

**Repair a single loud click.** Zoom into the waveform, select the damaged region, and use the Spectral Repair tool to redraw it. Preview the repair and apply once the click is gone.

## FAQ

### Can Output Rev Xl work on a file while it is still open in my DAW?
Yes. Output Rev Xl reads the source file directly and writes a separate restored copy, so your original session keeps working while you repair.

### Does the batch queue support mixed file formats?
Yes. You can add WAV, AIFF, FLAC, and MP3 files to the same queue, and each one is processed with the preset you choose.

### Can I undo a repair after I export the file?
Edits inside Output Rev Xl are non-destructive and can be undone in the session. Once exported, the new file is a separate copy, and the original remains on disk untouched.

### Does the declipping tool work on recordings above 96 kHz?
Yes. Declipping and noise removal support sample rates up to 192 kHz on the recommended system, though very high rates increase memory use during preview.

## Notes

Output Rev Xl is a product of Output, and Output is a trademark of Output Inc. Windows is a trademark of Microsoft Corporation. Audio format names are the property of their respective owners.