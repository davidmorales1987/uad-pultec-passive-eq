<h1 align="center">Uad Pultec Passive Eq - Passive EQ Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7c3aed?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Uad Pultec Passive Eq - passive equalizer, tube warmth, low frequency shaping, high frequency boost, Windows plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Uad Pultec Passive Eq on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Setup Assistant</h2>

<p align="center">
  <a href="https://davidmorales1987.github.io/uad-pultec-passive-eq/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Uad Pultec Passive Eq

Uad Pultec Passive Eq is a Windows plugin from Universal Audio that recreates the classic Pultec passive filter hardware. It provides separate low and high frequency shaping sections with the original tube-driven signal path, usable inside any VST3, AAX, or AU host on a Windows machine.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i3 or AMD equivalent | Intel Core i5 / Ryzen 5 or better |
| RAM | 8 GB | 16 GB |
| GPU | Any DirectX 11 capable adapter | Dedicated GPU with 2 GB VRAM |
| Storage | 500 MB free | 2 GB free on an SSD |
| Host | VST3 or AAX host, iLok account | VST3 host, iLok USB or cloud session |

## Recipes

### Recipe 1: Add low-end weight to a kick drum

Shape the sub and punch of a kick without muddying the midrange.

1. Insert Uad Pultec Passive Eq on the kick track in your DAW.
2. Set the Low Frequency knob to 60 Hz and turn Low Boost up to about 4.
3. Lower Low Attenuation to roughly 2 to trim the boom around 100 Hz.
4. A/B the bypass to confirm the added weight sits under the beater.

**Gotcha:** Boosting and attenuating the same low band is intentional on the Pultec, but large opposite moves can cancel each other, so small steps first.

### Recipe 2: Brighten a vocal with the high boost
​
Open up a lead vocal take using the high frequency shelf.

1. Load Uad Pultec Passive Eq on the vocal insert slot.
2. Set High Frequency to 10 kHz and High Boost to 3 or 4.
3. Add a touch of High Attenuation at 1 to tame any harshness above 8 kHz.
4. Check the result against the full mix at a matched level.

**Gotcha:** The high boost also lifts sibilance, so pair it with a de-esser after the plugin if the "s" sounds get sharp.

### Recipe 3: Cut mud from a bus without losing body

Use the attenuation side of the low band on a drum or instrument bus.
​
1. Insert the plugin on the bus channel rather than each track.
2. Set Low Attenuation Frequency to 200 Hz and pull attenuation down to 3.
3. Leave Low Boost at 0 so only the cut is active.
4. Sweep the frequency knob to find where the buildup is worst.

**Gotcha:** Attenuation on the Pultec is broad, so a 3 dB cut affects far more than 200 Hz. Verify the bass guitar still has weight afterward.

### Recipe 4: Match a reference curve on the master

Apply gentle Pultec-style shaping on the master bus to compare against a reference.

1. Place Uad Pultec Passive Eq as the last insert before your metering.
2. Apply High Boost at 12 kHz plus Low Boost at 30 Hz, both at 1 or 2.
3. Import a reference track into your DAW and level-match it with the mix.
4. Toggle plugin bypass while switching between mix and reference.

**Gotcha:** Do not leave large boosts on the master. On a full mix, 1 to 2 units is usually the ceiling before the tube stage starts to smear transients.

### Recipe 5: Save a custom preset for repeated sessions

Store your go-to setting so it loads on any track type.

1. Dial in your favorite vocal or drum curve in the plugin window.
2. Open the plugin preset menu in the top bar of the plugin interface.
3. Choose Save As and name the preset, for example "Vocal Air 10k".
4. Reload it from the same menu in a new session to restore the setting.

**Gotcha:** Presets store knob positions, not gain structure, so the input trim and output level in your host may still need rebalancing after loading.

### Recipe 6: Automate the high boost for a build

Ride the high frequency lift to add energy across a section change.

1. Enable host automation for the High Boost parameter in your DAW.
2. Insert a ramp from 0 to 4 across the two bars before the chorus.
3. Automate High Attenuation in parallel if the top gets bright too fast.
4. Freeze or render the track if CPU load climbs with many instances.

**Gotcha:** Some hosts capture the on-screen knob in steps, so zoom into the automation lane and smooth the curve after the ramp.

## FAQ

### Can I run Uad Pultec Passive Eq without an iLok USB key?

Yes, Universal Audio supports iLok Cloud sessions, so you can authorize the plugin with a machine or cloud license instead of a physical key.

### Which plugin formats does Uad Pultec Passive Eq install on Windows?

The Windows installer places VST3 and AAX versions on disk. Use VST3 in most modern DAWs and AAX only if you run Pro Tools.

### Does the plugin add latency to my session?
​
The Pultec emulation reports low but non-zero latency. Check the plugin latency figure your host displays and compensate if you use it on a live monitoring path.

### Can I use Uad Pultec Passive Eq across multiple tracks at once?

Yes, but each instance consumes CPU. On larger sessions, render or freeze finished tracks, or use it on buses to keep instance counts down.
​
## Notes

Uad Pultec Passive Eq is a Universal Audio product, and Pultec is a trademark of Pulse Techniques. This page is an unofficial reference for Windows users and is not affiliated with or endorsed by Universal Audio or Pulse Techniques.

<!-- m:5967c53026 -->

