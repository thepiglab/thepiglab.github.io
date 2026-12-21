+++
title = "oink"
kicker = "Native EEG viewer"
thread = "tool"
summary = "A small, fast desktop viewer for EDF and BDF recordings. It reads samples on demand, builds the standard montages for you, and draws the active montage on a head so you can see which electrodes a trace comes from."
repo = "https://github.com/thepiglab/oink"
media = "oink.webp"
media_alt = "oink showing a double banana montage with one channel selected, a time measurement, and the montage drawn on a head diagram"
media_caption = "A double banana montage in oink, drawn on a head so you can see where each trace comes from."
featured = true
+++

oink opens EDF, EDF+, BDF and BDF+ files and draws them through wgpu on macOS, Windows and Linux. Samples are read as you scroll, so a long recording opens as quickly as a short one.

Montages are built for you: double banana, transverse, average reference, TUH's TCP, or as recorded. They work even when the file was recorded bipolar. The sidebar draws the active montage on a head diagram; hover a trace to see its electrodes, or an electrode to see its traces. Band-power scalp maps and EDF+ event tints are there when you want them.

oink only shows the recording. To see what our models make of it, open it in [pEEGui](/work/peegui).
