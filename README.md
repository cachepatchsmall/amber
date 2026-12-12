<h1 align="center">Amber - Gameplay Clip Capture and Match History for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2563eb?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><i>Amber - gameplay recorder, match history, clip sharing, highlight capture</i></p>

<p align="center"><img src="./assets/cover.png" alt="Amber on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">Install Wizard for Windows</h2>

<p align="center">
  <a href="https://cachepatchsmall.github.io/amber/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Amber

Amber is a Windows application by Amber that records PC gameplay clips and assembles shareable match histories. It targets players who want fast highlight capture with organized, exportable session records rather than raw screen recordings.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (1909) | Windows 11 23H2 |
| CPU | Quad-core 2.5 GHz | Six-core 3.5 GHz or better |
| RAM | 8 GB | 16 GB |
| GPU | DirectX 11 capable, 2 GB VRAM | DirectX 12 capable, 6 GB VRAM |
| Storage | 20 GB free on recording drive | SSD with 100 GB free |
| Capture | Hardware encoder (NVENC, AMF, or QuickSync) | Same, with dedicated encoding GPU |

## Recipes

### Recipe 1: Capture a rolling replay buffer during a match

Save the last 30 seconds of gameplay without recording the whole session.

1. Open Settings > Capture and toggle Replay Buffer on.
2. Set buffer length to 30 seconds and pick your encoder.
3. Leave the buffer running while you play.
4. Press the save hotkey (default Ctrl+F10) after a highlight.

**Gotcha:** The buffer only holds footage from after you enable it, so turn it on before the match starts.

### Recipe 2: Trim a saved clip before sharing

Cut dead time off a clip so the share link starts on the action.

1. Open the Clips library and double-click the clip.
2. Drag the in and out handles on the timeline.
3. Click Trim and confirm the export name.
4. Use Share to copy the link or save to disk.

**Gotcha:** Trimming keeps the original file untouched, so delete old captures manually to free space.

### Recipe 3: Build a match history from a session

Group several clips and results into one shareable match record.

1. Go to Match History and click New Match.
2. Name the match and set the game from the dropdown.
3. Attach clips from the library and add the final score.
4. Click Publish to generate the shareable match page.

**Gotcha:** A match needs at least one clip attached before Publish becomes active.

### Recipe 4: Set a game-specific capture profile

Give a demanding title lower bitrate and a lighter one higher quality.

1. Open Settings > Profiles and click Add Profile.
2. Select the game executable from the file picker.
3. Set resolution, bitrate, and frame rate for that title.
4. Toggle Use automatically when this game launches.

**Gotcha:** Profiles match on the exact executable path, so a game update that moves the binary breaks the match.

### Recipe 5: Export clips for a video editor
​
Produce files your editing software can import without re-encoding pain.

1. Select clips in the library and click Export.
2. Choose MKV for lossless audio or MP4 for direct import.
3. Set the output folder on your editing drive.
4. Click Start Export and let the queue finish.

**Gotcha:** Exporting to the same drive you are recording to can stutter in-game capture.

### Recipe 6: Recover audio that landed out of sync

Fix desynced game audio after a capture without re-recording.

1. Open the clip in the editor and switch to the Audio tab.
2. Nudge the audio offset slider in 50 ms steps.
3. Preview until voices line up with on-screen action.
4. Save the adjusted copy as a new clip.

**Gotcha:** Offset fixes apply per clip, so a capture device change may desync every earlier recording differently.

## FAQ

### Can Amber record without a hardware encoder?

Yes, but software encoding raises CPU load and usually forces a lower resolution or frame rate.

### Where are my clips stored by default?

The Clips library points to a folder under your Videos directory unless you change the recording path in Settings > Capture.

### Does Amber work with windowed games?

It captures windowed and borderless modes, though exclusive fullscreen gives the most consistent frame pacing.
​
### Can I delete a published match history?

Yes. Open the match, choose Unpublish to kill the share link, then delete the record locally.

## Notes

Amber is a product of Amber. Windows, DirectX, NVENC, AMF, and QuickSync are trademarks of their respective owners. Capture behavior and hotkey defaults may change between Amber releases; check the in-app changelog for version-specific details.

<!-- m:d432f56e63 -->
