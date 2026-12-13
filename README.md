<h1 align="center">Brainworx Bx Console SSL 4000 E - Analog Console Channel Strip for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7c3aed?style=flat" alt="Version 2026"></p>

<p align="center"><i>Brainworx Bx Console SSL 4000 E - channel strip plugin, SSL 4000 E emulation, mixing, tracking, VST3</i></p>

<p align="center"><img src="./assets/cover.png" alt="Brainworx Bx Console SSL 4000 E on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup Button</h2>

<p align="center">
  <a href="https://kelechipeng45.github.io/brainworx-bx-console-ssl-4000-e/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Brainworx Bx Console SSL 4000 E

Brainworx Bx Console SSL 4000 E is a channel strip plugin from Brainworx that models the SSL 4000 E analog mixing console. It bundles EQ, dynamics, and console saturation into one insert for mixing and tracking inside Windows DAWs.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i3 or AMD equivalent | Intel Core i5 / Ryzen 5 or higher |
| RAM | 8 GB | 16 GB |
| GPU | Not required | Not required |
| Storage | 500 MB free | 1 GB free on SSD |
| Plugin format | VST3 or AAX host, 44.1 kHz | VST3 host, 48 kHz or higher |

## Recipes

### Recipe 1: Insert the channel strip on a vocal track
​
Load bx_console SSL 4000 E as the first insert so tracking and mix decisions share one strip.

1. Open your DAW's mixer and select the vocal track.
2. Click an empty insert slot and choose Brainworx, then bx_console SSL 4000 E.
3. Confirm the plugin window opens and the input meter responds to playback.
4. Save the project so the insert persists.

**Gotcha:** Some hosts default to mono-in/stereo-out; match the plugin instance to the track channel count first.

### Recipe 2: Dial in a high-pass filter on a muddy guitar bus

Remove low rumble before the EQ curve so the HPF does not fight the shelf.

1. Insert bx_console SSL 4000 E on the guitar bus.
2. Enable the HPF section and set the frequency knob around 80 to 100 Hz.
3. A/B the HPF in and out while the full mix plays.
4. Adjust until the low end clears without thinning the body.

**Gotcha:** The HPF sits before the EQ band on this strip, so re-check the low shelf after moving the HPF.

### Recipe 3: Compress a drum bus with the channel dynamics

Use the strip's compressor to glue kit pieces without a separate plugin.

1. Insert the plugin on the drum bus and open the dynamics section.
2. Set ratio to 4:1, attack to medium, and release to medium.
3. Lower the threshold until gain reduction peaks around 3 to 4 dB.
4. Compensate level with the output trim.
​
**Gotcha:** Fast attack settings can kill kick transients, so audition at the slowest attack that still controls peaks.

### Recipe 4: Add console saturation to a bass DI

Drive the input stage to add harmonic weight to a clean bass.

1. Select the bass DI track and open bx_console SSL 4000 E.
2. Raise the input gain knob in small steps while watching the output meter.
3. Trim the output gain to keep peak level matched to bypass.
4. Compare bypassed and engaged to confirm added body without distortion.

**Gotcha:** Console saturation is level dependent; normalize the output before A/B so loudness does not bias the choice.

### Recipe 5: Save a custom channel preset for kick drums

Capture a repeatable kick chain so new sessions start faster.

1. Set EQ, HPF, and dynamics on a kick track to taste.
2. Click the preset menu in the plugin header and choose Save As.
3. Name the preset, for example Kick Tight, and confirm the save location.
4. Reload the preset on a fresh kick track to verify settings recall.

**Gotcha:** Hosts store presets in different folders; use the plugin's own preset browser for portability.

### Recipe 6: Route a parallel crush on a room mic

Blend a heavily compressed copy of room mics under the close mics.

1. Duplicate the room mic track and insert bx_console SSL 4000 E on the copy.
2. Push the compressor threshold down for 10 dB or more of gain reduction.
3. Set the copy's output fader low, around -15 dB, and blend to taste.
4. Check mono compatibility of the blended pair.

**Gotcha:** Duplicated tracks can drift if latency compensation is off; enable plugin delay compensation in the host.

## FAQ

### Does bx_console SSL 4000 E include both EQ and dynamics?

Yes, the strip combines EQ bands, a high-pass filter, and a compressor/limiter section in one plugin instance, modeled on the SSL 4000 E console channel.

### Can I use bx_console SSL 4000 E while tracking with low latency?

Yes, provided your audio interface buffer is set low and the host uses the plugin's zero-latency path. Monitor through the DAW rather than direct monitoring to hear the strip.
​
### Which plugin formats does bx_console SSL 4000 E install on Windows?

The installer provides VST3 and AAX versions for 64-bit Windows hosts. Check that your DAW supports VST3 before installing.
​
### How do I reset a single section without losing the whole strip?

Use the section reset control in the plugin header area, or reload the default preset. Individual module resets keep your other settings intact.

## Notes

Brainworx and bx_console are trademarks of Brainworx. SSL and Solid State Logic are trademarks of Solid State Logic. This page is an independent guide and is not affiliated with or endorsed by either company.

<!-- m:7fba7e501e -->
