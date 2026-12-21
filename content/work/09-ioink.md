+++
title = "iOink"
kicker = "Ventilator reader for iPhone"
thread = "tool"
summary = "Point an iPhone at a ventilator and it logs the numbers. iOink finds the screen, straightens it, reads it with on-device OCR, and keeps a value only after three of five frames agree. It writes a CSV and never stores a photo."
repo = "https://github.com/thepiglab/iOink"
media = "ioink.webp"
media_alt = "A ventilator screen photographed straight on and from an angle, each corrected to the same flat view before reading"
media_caption = "The same ventilator screen photographed straight on and at an angle, each flattened before reading."
fit = "dark"
featured = true
+++

Some machines in the operating room have a screen and no data port. iOink reads the screen instead. It runs on an iPhone on a tripod, finds the ventilator's display, corrects the perspective, and runs Apple's Vision OCR on a single strip of the image.

A reading is logged only when it validates and three of the last five frames agree. Against a simulated Dispomed InsPurr display, from straight on, off-axis, below and under ceiling glare, it logged 95 to 100% of readings and none of them wrong.

It sits beside [Pig Pal](/work/pigpal), which records the patient monitor over a cable.

Everything stays on the phone. The output is a CSV; no photos or video are kept.
