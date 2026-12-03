<h1 align="center">On1 HDR 2026 - HDR Photo Merging and Tone Mapping Editor on Windows 10/11</h1>

<p align="center"><i>On1 HDR 2026 is a Windows application for merging exposure brackets into a single high dynamic range photograph and shaping the result with tone mapping controls. It is aimed at landscape and architecture photographers who shoot scenes brighter or darker than a single frame can hold, and who want the blend, the deghosting, and the final look handled in one place.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6f42c1?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="On1 HDR 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://light-soft-south.github.io/on1-hdr-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About On1 HDR 2026

On1 HDR 2026 is a high dynamic range photo editor from On1, a software company known for its photo editing and effects products. It sits in the same category as dedicated HDR merge tools and the HDR modules inside larger editors, and what sets it apart is that merging, deghosting, tone mapping, and preset style filters all live in one window rather than being split across separate applications.

The program was built for photographers who bracket exposures, meaning they capture the same scene several times at different shutter speeds so that both the brightest highlights and the darkest shadows are recorded somewhere. On Windows it reads common camera raw formats as well as JPEG and TIFF, combines a bracket into a 32-bit or 16-bit working file, and then lets you adjust contrast, color, and detail before exporting back to a standard image. It works well as a companion to a raw converter or a cataloging tool: those handle culling and library management, and On1 HDR 2026 handles the merge and the tonal work.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel or AMD quad-core processor | Recent six-core or better processor |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 compatible graphics | Dedicated GPU with 4 GB or more VRAM |
| Storage | 4 GB free space for installation | SSD with extra room for bracket sets and exports |
| Camera support | JPEG, TIFF, and common raw formats | Raw files from current interchangeable-lens cameras |

## What It Does

* Merges a set of bracketed exposures into one image that keeps detail in both highlights and shadows.
* Removes ghosting artifacts caused by moving subjects such as leaves, water, or people between frames.
* Applies tone mapping controls that adjust dynamic contrast, brightness, and color balance across the merged result.
* Offers preset style filters that give a merged photo a finished look without building an edit from scratch.
* Reads raw files directly from supported cameras so the merge starts from full sensor data.
* Exports the finished image to JPEG, TIFF, or PSD for use in other software.
* Lets you compare the merged result against individual source frames before committing to an export.

## Why It's Useful

A single photograph of a sunset over a lake usually cannot hold both the sky and the foreground. Expose for the sky and the ground goes black; expose for the ground and the sky turns into a white patch. Bracketing solves the capture problem but creates a new one: now you have three or five files that need to be combined, and doing that by hand in a layer-based editor takes time and skill. On1 HDR 2026 takes the bracket and produces a usable starting image in a few clicks, which is the difference between finishing a shoot in an evening and leaving it in a folder for a month.

Moving subjects are the part that trips up simpler merge tools. A breeze moves the grass between frames, and a naive blend leaves a doubled, ghosted edge that has to be painted out later. The deghosting step here picks a reference frame and holds that version of the moving area steady while the rest of the scene is blended, which removes most of the cleanup work before tone mapping even begins.

Tone mapping is where HDR images either look natural or look like a 2010 internet gallery. The dynamic contrast control adjusts how much local contrast appears in the midtones, so you can pull structure out of a stone facade or a cloud bank without flattening the whole picture. Having that control next to the merge, rather than in a separate editor, means you can judge the result while the source frames are still loaded and re-merge if the blend itself was the problem.

## Getting Started

1. Run the installer, accept the license terms, and let it finish; launch On1 HDR 2026 from the Start menu when it completes.
2. Choose File > Add Photos and select the bracketed frames from your shoot, or drag the folder onto the filmstrip.
3. In the merge panel, confirm that the frames are recognized as a bracket and pick the frame you want used as the deghosting reference, usually the one with the most natural midtone exposure.
4. Press Merge and wait for the progress indicator to finish; the combined image opens in the editing view.
5. Open the Tone Mapping panel and move the Dynamic Contrast slider until the midtones show the structure you want, then adjust Highlights and Shadows to taste.
6. Choose File > Export, pick JPEG or TIFF, set the output folder, and open the exported file in your usual viewer to confirm it looks correct at full size.

## Common Tasks

**Merge a three-shot bracket of a building interior.** Add the three frames, set the middle exposure as the deghosting reference, and press Merge. Once the result opens, raise Dynamic Contrast slightly so the window frames and the ceiling detail both read clearly.

**Fix ghosting on a scene with moving water.** In the merge panel, switch the deghosting reference to the frame where the water looks best, then re-merge. The blend will hold that version of the water while still using the other frames for shadow and highlight detail.

**Apply a preset look to a finished merge.** Open the Presets panel on the right, browse the landscape or architecture categories, and click a thumbnail to preview it. Adjust the Strength slider if the effect is stronger than you want, then export.

**Export a merged file for printing.** Choose File > Export, select TIFF, set the color space to match your printer's profile, and pick a 16-bit depth. Save to a folder on your working drive and open the file in your print software.

## FAQ

### Does On1 HDR 2026 work with raw files from my camera?

It reads raw formats from most current interchangeable-lens cameras and applies its own processing to the demosaiced data. If a brand-new camera model is not yet recognized, converting the frames to 16-bit TIFF in the manufacturer's software first will let you merge them.

### How many frames can I merge in a single bracket?

The merge panel accepts the typical three, five, and seven frame brackets that cameras produce in auto exposure bracketing mode. Very large sets still work, but each additional frame adds processing time and increases the chance that something moved during the sequence.

### Can I re-edit a merged HDR file after saving and closing it?

Yes, if you save the project file rather than only exporting a flat image. The project keeps the source frames referenced and the tone mapping settings stored, so reopening it restores the full editing state.

### Does the program change the original photos on disk?

No. Merging reads the source frames and writes a new file; the originals are left untouched. Exports go to whichever folder you choose in the export dialog.

## Notes

On1 and On1 HDR are trademarks of On1, Inc. Windows is a trademark of Microsoft Corporation. This page describes the 2026 release of the Windows application; camera support and interface details may change between updates.