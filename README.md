# Auto Color Correction on real footage, half and full exposure strength

Evidence for [storytold/filmcraft#2378](https://github.com/storytold/filmcraft/pull/2378). This branch is not meant to be merged.

Every strip: **original | half strength (as in the PR) | full strength**. The verdicts are a reading by an AI agent, not by a colourist.

- Code: `d1731e73c`. The full-strength build changes only `EXPOSURE_STRENGTH` in `crates/render/src/auto_tone.rs` from 0.5 to 1.0.
- `program/auto_eval.rs` was placed in `crates/engine/examples/` and built with `cargo build -p filmcraft-engine --example auto_eval`. It imports the clip with FilmCraft's own decoders, makes a sequence from it, runs `lumetri.autoBasic` with default options at one time and renders the program frame before and after at half size, in the default SDR sequence.
- The clips were cut from the sources with ffmpeg without re-encoding (`-c copy`). [SOURCES.md](SOURCES.md) lists them with authors and licences.
- Data: `half.jsonl`, `full.jsonl`.

## Measurements

One value means that half and full are the same. Mean and median are the luminance as a 0 to 255 signal: original / half / full. Dark clip: share of pixels with all channels at 2 or below. Bright clip: share of pixels with at least one channel at 253 or above.

| Shot | Exposure | Temp., Tint | Whites | Blacks | Mean | Median | Dark clip % | Bright clip % |
|---|---|---|---|---|---|---|---|---|
| 01 Daylight | +0.3 / +0.5 | not applied | +50 | -50 | 103 / 112 / 120 | 92 / 98 / 106 | 0.0 / 0.1 / 0.1 | 0.2 / 4.7 / 11.2 |
| 02 Dull, underexposed | +0.2 / +0.4 | +24.6, -19.6 | +50 | -50 | 114 / 119 / 126 | 86 / 89 / 96 | 0.0 / 0.0 / 0.0 | 10.9 / 15.0 / 15.6 |
| 03 Snow field, bright sky | -0.4 / -0.9 | not applied | +50 | -50 | 160 / 141 / 118 | 173 / 157 / 131 | 0.0 / 0.0 / 0.1 | 0.0 / 0.0 / 0.0 |
| 04 Snow | -0.1 / -0.2 | -0.4, -0.1 | +50 | -50 | 127 / 122 / 117 | 128 / 123 / 119 | 0.0 / 0.2 / 0.2 | 0.0 / 0.0 / 0.0 |
| 05 Night | +1.5 | -9.2, +23.7 | 0 | -11 | 30 / 49 / 49 | 28 / 45 / 45 | 0.4 / 0.4 / 0.4 | 0.3 / 1.1 / 1.1 |
| 06 Low key on purpose | +1.3 / +1.5 | not applied | +9.5 / +16.9 | -50 | 53 / 72 / 79 | 43 / 56 / 62 | 0.0 / 0.0 / 0.0 | 0.0 / 1.9 / 2.7 |
| 07 Black background on purpose | +1.5 | -4.6, +21.8 | +50 | -19.5 | 22 / 37 / 37 | 7 / 10 / 10 | 0.3 / 0.3 / 0.3 | 0.0 / 0.8 / 0.8 |
| 08 White hall | -0.2 / -0.3 | +11.2, -8.2 | +50 | -50 | 130 / 123 / 118 | 134 / 127 / 122 | 0.0 / 0.0 / 0.0 | 0.1 / 0.1 / 0.1 |
| 09 Warm indoor, faces | +0.5 / +1.1 | not applied | +17.8 / +17.6 | -50 | 90 / 97 / 121 | 87 / 94 / 118 | 0.0 / 0.0 / 0.0 | 0.0 / 2.8 / 10.9 |
| 10 Blue-violet cast | +0.2 / +0.4 | not applied | +50 | -50 | 115 / 121 / 131 | 116 / 124 / 133 | 0.0 / 0.0 / 0.0 | 8.2 / 20.3 / 27.1 |
| 11 Sunset | +0.4 / +0.9 | +5.9, -9.9 | 0 | -3.5 / -9.2 | 101 / 114 / 129 | 99 / 114 / 133 | 0.1 / 0.1 / 0.1 | 4.4 / 9.6 / 16.2 |
| 12 Neon at night | +1.2 / +1.5 | -6, +18.9 | +50 / +42.2 | -50 | 57 / 77 / 85 | 43 / 54 / 62 | 0.0 / 0.0 / 0.0 | 0.6 / 4.7 / 7.2 |
| 13 Haze, flat | -0.3 / -0.5 | +13.7, +10.6 | +50 | -50 | 150 / 136 / 127 | 144 / 131 / 121 | 0.0 / 0.0 / 0.0 | 0.0 / 0.0 / 0.0 |
| 14 Light skin | +0.6 / +1.1 | not applied | +50 / +20.9 | -50 | 90 / 106 / 122 | 86 / 102 / 117 | 0.0 / 0.0 / 0.0 | 0.0 / 2.0 / 7.5 |
| 15 Dark skin | +0.7 / +1.3 | -3.3, +22.9 | 0 / +10.2 | -50 | 96 / 103 / 121 | 72 / 75 / 98 | 0.0 / 0.0 / 0.0 | 0.0 / 15.1 / 18.6 |

## Same shot, light changing (11, sunset)

| Shot | Exposure | Temp., Tint | Whites | Blacks | Mean | Median | Dark clip % | Bright clip % |
|---|---|---|---|---|---|---|---|---|
| second 65.5 | +0.4 / +0.8 | +6.4, -15.2 | 0 | -5.1 / -10.4 | 104 / 117 / 129 | 101 / 116 / 131 | 0.0 / 0.1 / 0.1 | 4.4 / 10.2 / 15.5 |
| second 69.5 | +0.4 / +0.9 | +7.7, -13.1 | 0 | -5.7 / -12 | 101 / 114 / 129 | 101 / 115 / 134 | 0.0 / 0.1 / 0.1 | 3.5 / 9.1 / 14.9 |
| second 73.5 | +0.8 / +1.5 | not applied | 0 | 0 | 87 / 110 / 133 | 91 / 118 / 148 | 1.0 / 0.7 / 0.5 | 1.7 / 11.1 / 17.5 |
| second 77.5 | +0.9 / +1.5 | not applied | 0 | 0 | 83 / 108 / 127 | 90 / 121 / 147 | 2.8 / 1.8 / 1.6 | 0.8 / 11.0 / 16.4 |

![series](strips/P1-sunset.jpg)
![series](strips/P2-sunset.jpg)
![series](strips/P3-sunset.jpg)
![series](strips/P4-sunset.jpg)

## Shots

### 01 Daylight

![Daylight: original, half, full](strips/01-daylight.jpg)

- Half, better: more contrast, deeper sky; the white parts start to clip.
- Full, about the same: white paint on the rocket and tower loses detail.

### 02 Dull, underexposed

![Dull, underexposed: original, half, full](strips/02-dim-overcast.jpg)

- Half, better: violet cast gone, more contrast; the sky turns plain white.
- Full, better: as half, slightly brighter.

### 03 Snow field, bright sky

![Snow field, bright sky: original, half, full](strips/03-bright-sky.jpg)

- Half, worse: snow gets greyer, the blue cast stays.
- Full, worse: looks like dusk.

### 04 Snow

![Snow: original, half, full](strips/04-snow.jpg)

- Half, about the same: slightly darker, although grey snow needs the opposite.
- Full, worse: a little darker still.

### 05 Night

![Night: original, half, full](strips/05-night.jpg)

- Half, about the same: more is visible, but the grey-green sky turns violet.
- Full, about the same: same values as half (exposure limit).

### 06 Low key on purpose

![Low key on purpose: original, half, full](strips/06-low-key.jpg)

- Half, worse: the dark mood is weakened, the bright background gets hard.
- Full, worse: more of the same.

### 07 Black background on purpose

![Black background on purpose: original, half, full](strips/07-space.jpg)

- Half, better: station is brighter, black stays black; a few modules clip.
- Full, better: same values as half (exposure limit).

### 08 White hall

![White hall: original, half, full](strips/08-high-key.jpg)

- Half, about the same: a little more contrast, white a little greyer.
- Full, worse: white turns grey.

### 09 Warm indoor, faces

![Warm indoor, faces: original, half, full](strips/09-warm-indoor.jpg)

- Half, better: clearer, the warm mood stays.
- Full, worse: forehead and hair burn out.

### 10 Blue-violet cast

![Blue-violet cast: original, half, full](strips/10-colour-cast.jpg)

- Half, worse: the cast stays, and the snow clips.
- Full, worse: more snow clips.

### 11 Sunset

![Sunset: original, half, full](strips/11-sunset.jpg)

- Half, about the same: foreground slightly brighter, sky clips more.
- Full, worse: the sky around the sun is mostly white.

### 12 Neon at night

![Neon at night: original, half, full](strips/12-neon.jpg)

- Half, about the same: tree and wall clearer, but the night sky is greyer and noisier.
- Full, worse: the lamp glares, sky and noise come up further.

### 13 Haze, flat

![Haze, flat: original, half, full](strips/13-haze.jpg)

- Half, about the same: slightly clearer, but darker and a little pink.
- Full, worse: dull and too dark.

### 14 Light skin

![Light skin: original, half, full](strips/14-skin-light.jpg)

- Half, better: clearer, skin looks natural.
- Full, about the same: face is on the bright side.

### 15 Dark skin

![Dark skin: original, half, full](strips/15-skin-dark.jpg)

- Half, worse: face hardly lifted, background clips, skin turns violet.
- Full, about the same: face is readable, but the same clipping and violet tint.
