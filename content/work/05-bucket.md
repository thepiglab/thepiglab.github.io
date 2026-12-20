+++
title = "bucket"
kicker = "CT viewer in the browser"
thread = "tool"
summary = "A CT viewer that runs in the browser. Open a head CT and it traces the middle meningeal artery, labels the motor cortex and 50 more brain structures with our pigment model, and measures how close the artery comes to the cortex, all in the page."
repo = "https://github.com/thepiglab/bucket"
demo = "https://thepiglab.github.io/bucket/"
media = "bucket.webp"
media_alt = "A head CT as a 3D volume that turns, the brain inside it coloured by structure and the artery traced in cyan, beside a slice scrubbing through the same labelled brain"
fit = "natural"
featured = true
+++

bucket opens a head CT in a browser tab. Nothing is installed and the scan stays on your machine.

It does two things a plain viewer does not. It traces the middle meningeal artery as a tree along the inside of the skull, and it labels the brain: the primary motor cortex and 50 more structures, left and right. The labels come from a small copy of [pigment](/work/pigment), our model for reading the brain on CT. Both run in the page and finish in seconds.

```picture
file = "bucket-artery.webp"
alt = "The inside of a skull from a CT scan. The artery is traced over the bone in cyan as a branching tree, and the motor cortex is filled in purple beneath it"
```

With the artery traced and the cortex labelled, the viewer measures how close the two come. We ran the same measurement over 11,736 public head scans. On half of the 23,164 sides measured, the nearest branch passes within 0.8 mm of the motor cortex, and on nine in ten within 2.2 mm.

```chart
title = "How close does the artery come to the motor cortex?"
sub = "Closest approach of the nearest branch on a typical side (the median), by kind of scan."
unit = "mm"
digits = 2
note = "23,164 sides of 11,736 scans, measured automatically with the large pigment models. The artery shows up best on contrast scans. The cortex outline itself can be off by about a millimetre, and no one has checked the measurements by hand."

[[bar]]
label = "Radiotherapy scans"
detail = "1,007 sides"
value = 0.30

[[bar]]
label = "Contrast CT"
detail = "3,180 sides"
value = 0.45
mark = true

[[bar]]
label = "Mixed hospital scans"
detail = "1,250 sides"
value = 0.72

[[bar]]
label = "Stroke"
detail = "588 sides"
value = 0.77

[[bar]]
label = "Normal CT, no contrast"
detail = "10,576 sides"
value = 0.83

[[bar]]
label = "Bleed in the head"
detail = "6,563 sides"
value = 0.98
```

No expert has reviewed the artery trees or the outlines. They are an aid to looking, not a clinical annotation.

Around those tools it is a full viewer: 3D rendering with presets for surface, bone and vessels, slices along all three axes, a two-by-two layout with a shared crosshair like a clinical workstation, and measuring in any view. Under it is a Rust core compiled to WebAssembly, drawing with WebGL2.
