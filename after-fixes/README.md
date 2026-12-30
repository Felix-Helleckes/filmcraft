# The same shots after the high-key and colour cast fixes

For [storytold/filmcraft#2378](https://github.com/storytold/filmcraft/pull/2378). Every strip: **original | before the fixes (`d1731e73c`) | now (`1ac531090`)**, both at half strength. The verdicts compare with the original and are a reading by an AI agent, not by a colourist. Method, program and definitions are in [the first report](../README.md).

## Values

Exposure, Temperature, Tint, Whites and Blacks: before the fixes → now. Median and bright clip: original / before the fixes / now.

| Shot | Exposure | Temp., Tint | Whites | Blacks | Median | Bright clip % |
|---|---|---|---|---|---|---|
| 01 Daylight | +0.3 → +0.3 | none → none | +50 → +0.7 | -50 → -32.1 | 92 / 98 / 95 | 0.2 / 4.7 / 2.1 |
| 02 Dull, underexposed | +0.2 → 0 | +24.6, -19.6 → +26.2, -14.8 | +50 → +0.1 | -50 → -3 | 86 / 89 / 87 | 10.9 / 15.0 / 2.6 |
| 03 Snow field, bright sky | -0.4 → +0.5 | none → +80, 0 | +50 → +50 | -50 → -50 | 173 / 157 / 217 | 0.0 / 0.0 / 0.0 |
| 04 Snow | -0.1 → +0.5 | -0.4, -0.1 → none | +50 → +50 | -50 → -50 | 128 / 123 / 154 | 0.0 / 0.0 / 0.0 |
| 05 Night | +1.5 → +1.5 | -9.2, +23.7 → none | 0 → 0 | -11 → -11.8 | 28 / 45 / 47 | 0.3 / 1.1 / 1.1 |
| 06 Low key on purpose | +1.3 → +1.1 | none → none | +9.5 → +1 | -50 → -50 | 43 / 56 / 50 | 0.0 / 1.9 / 1.0 |
| 07 Black background on purpose | +1.5 → +1.5 | -4.6, +21.8 → none | +50 → +36.2 | -19.5 → -20.7 | 7 / 10 / 11 | 0.0 / 0.8 / 0.8 |
| 08 White hall | -0.2 → +0.5 | +11.2, -8.2 → +12.2, -7 | +50 → +50 | -50 → -50 | 134 / 127 / 164 | 0.1 / 0.1 / 0.9 |
| 09 Warm indoor, faces | +0.5 → +0.5 | none → none | +17.8 → +1 | -50 → -50 | 87 / 94 / 91 | 0.0 / 2.8 / 1.3 |
| 10 Blue-violet cast | +0.2 → +0.2 | none → +80, -40 | +50 → +41.3 | -50 → -50 | 116 / 124 / 128 | 8.2 / 20.3 / 0.6 |
| 11 Sunset | +0.4 → +0.1 | +5.9, -9.9 → none | 0 → 0 | -3.5 → 0 | 99 / 114 / 103 | 4.4 / 9.6 / 5.9 |
| 12 Neon at night | +1.2 → +0.4 | -6, +18.9 → none | +50 → +0.4 | -50 → -19.6 | 43 / 54 / 44 | 0.6 / 4.7 / 1.4 |
| 13 Haze, flat | -0.3 → +0.1 | +13.7, +10.6 → none | +50 → +18.1 | -50 → -47 | 144 / 131 / 145 | 0.0 / 0.0 / 0.8 |
| 14 Light skin | +0.6 → +0.6 | none → none | +50 → +21.3 | -50 → -50 | 86 / 102 / 97 | 0.0 / 2.0 / 1.1 |
| 15 Dark skin | +0.7 → +0.2 | -3.3, +22.9 → -5.3, 0 | 0 → +0.4 | -50 → -19.1 | 72 / 75 / 72 | 0.0 / 15.1 / 0.0 |
| H1 Hall in green light | -0.3 → +0.1 | -7.2, +33.4 → -6.7, +3 | +50 → +13.4 | -40.5 → -28.2 | 164 / 149 / 169 | 1.0 / 0.7 / 2.0 |
| H2 Blue table, neutral light | +0.3 → +0.3 | +0.9, +0.7 → none | 0 → +0.1 | -3.7 → -3.3 | 123 / 134 / 135 | 0.0 / 1.2 / 1.2 |
| H3 Hazy beach | -0.4 → +0.1 | +22.7, +1.1 → none | +50 → +16.5 | -50 → -46.6 | 150 / 133 / 151 | 0.8 / 0.0 / 2.5 |
| H4 Building, winter sky | -0.3 → 0 | -6.7, -4.4 → none | +50 → +9.5 | -50 → -23.2 | 139 / 126 / 136 | 0.0 / 0.0 / 0.0 |
| H5 Face in a green park | +0.4 → +0.4 | -8.9, +27.5 → none | +50 → +50 | -50 → -50 | 103 / 111 / 116 | 0.0 / 0.5 / 1.0 |

## Sunset, light changing

| Shot | Exposure | Temp., Tint | Whites | Blacks | Median | Bright clip % |
|---|---|---|---|---|---|---|
| second 65.5 | +0.4 → +0.1 | +6.4, -15.2 → none | 0 → 0 | -5.1 → -1.2 | 101 / 116 / 105 | 4.4 / 10.2 / 6.1 |
| second 69.5 | +0.4 → +0.1 | +7.7, -13.1 → none | 0 → 0 | -5.7 → -1.1 | 101 / 115 / 104 | 3.5 / 9.1 / 5.3 |
| second 73.5 | +0.8 → +0.1 | none → none | 0 → 0 | 0 → 0 | 91 / 118 / 94 | 1.7 / 11.1 / 2.9 |
| second 77.5 | +0.9 → +0.1 | none → none | 0 → 0 | 0 → 0 | 90 / 121 / 93 | 0.8 / 11.0 / 1.9 |

## The 15 shots

### 01 Daylight

![Daylight: original, before, now](strips/01-daylight.jpg)

Before: better. Now: better. The white parts keep their detail; less contrast than before the fixes.

### 02 Dull, underexposed

![Dull, underexposed: original, before, now](strips/02-dim-overcast.jpg)

Before: better. Now: better. Violet cast still gone, the sky keeps some tone; less contrast than before the fixes.

### 03 Snow field, bright sky

![Snow field, bright sky: original, before, now](strips/03-bright-sky.jpg)

Before: worse. Now: better. White snow, blue cast gone.

### 04 Snow

![Snow: original, before, now](strips/04-snow.jpg)

Before: about the same. Now: better. Snow is close to white.

### 05 Night

![Night: original, before, now](strips/05-night.jpg)

Before: about the same. Now: better. More is visible, the sky keeps its colour.

### 06 Low key on purpose

![Low key on purpose: original, before, now](strips/06-low-key.jpg)

Before: worse. Now: about the same. More contrast, but still lifted by 1.1 stops.

### 07 Black background on purpose

![Black background on purpose: original, before, now](strips/07-space.jpg)

Before: better. Now: better. As before the fixes, without the added Tint.

### 08 White hall

![White hall: original, before, now](strips/08-high-key.jpg)

Before: about the same. Now: better. White looks white.

### 09 Warm indoor, faces

![Warm indoor, faces: original, before, now](strips/09-warm-indoor.jpg)

Before: better. Now: better. As before the fixes, slightly less bright.

### 10 Blue-violet cast

![Blue-violet cast: original, before, now](strips/10-colour-cast.jpg)

Before: worse. Now: better. Most of the cast is gone and little clips; a light violet tone stays.

### 11 Sunset

![Sunset: original, before, now](strips/11-sunset.jpg)

Before: about the same. Now: about the same. Almost unchanged, colours stay.

### 12 Neon at night

![Neon at night: original, before, now](strips/12-neon.jpg)

Before: about the same. Now: about the same. Almost unchanged, the lamp no longer glares.

### 13 Haze, flat

![Haze, flat: original, before, now](strips/13-haze.jpg)

Before: about the same. Now: better. Slightly clearer, no pink, not darker.

### 14 Light skin

![Light skin: original, before, now](strips/14-skin-light.jpg)

Before: better. Now: better. As before the fixes, slightly less bright.

### 15 Dark skin

![Dark skin: original, before, now](strips/15-skin-dark.jpg)

Before: worse. Now: about the same. No violet tint, the background keeps its tone; the face is hardly brighter than in the original.

## Five new shots, results not looked at until the rules were fixed

### H1 Hall in green light

![Hall in green light: original, before, now](strips/H1-green-hall.jpg)

Before: about the same. Now: about the same. Stays bright, but most of the green cast stays too; before the fixes it was reduced more, with a pink tone.

### H2 Blue table, neutral light

![Blue table, neutral light: original, before, now](strips/H2-blue-things.jpg)

Before: better. Now: better. No false cast, slightly brighter.

### H3 Hazy beach

![Hazy beach: original, before, now](strips/H3-beach.jpg)

Before: worse. Now: better. Clearer, water stays blue.

### H4 Building, winter sky

![Building, winter sky: original, before, now](strips/H4-building-snow.jpg)

Before: worse. Now: about the same. Almost unchanged, no longer darkened.

### H5 Face in a green park

![Face in a green park: original, before, now](strips/H5-green-park.jpg)

Before: better. Now: better. Clearer, the colours stay.

## Sources of the five new shots

The other shots are listed in [SOURCES.md](../SOURCES.md).

| Shot | Clip | Author | Licence | Second |
|---|---|---|---|---|
| H1 | [NICER Lift Time-lapse](https://images.nasa.gov/details/GSFC_20151223_NICER_m12528_LiftforIntegration) | NASA Goddard, Rich Melnick | public domain (NASA media) | about 20 |
| H2 | [MAVEN MAG Assembly B-Roll](https://images.nasa.gov/details/GSFC_20120730_MAVEN_m11053_MAG_Assembly) | NASA Goddard, Dan Gallagher | public domain (NASA media) | about 11 |
| H3 | [OLYMPEX Landscape B-Roll](https://images.nasa.gov/details/GSFC_20151111_OLYMPEX_m12053_Landscape_BROLL) | NASA Goddard, Steve S. Parcel | public domain (NASA media) | 62 |
| H4 | [GPM Snowfall B-Roll](https://images.nasa.gov/details/GSFC_20120703_GPM_m11067_Snow_montage) | NASA Goddard, Robert Andreoli | public domain (NASA media) | 3 |
| H5 | [Tears of Steel](https://download.blender.org/demo/movies/ToS/tears_of_steel_720p.mov) | (CC) Blender Foundation, mango.blender.org | CC BY 3.0 | 358 |

In `strips/12-neon.jpg` a phone number on a banner is covered.
