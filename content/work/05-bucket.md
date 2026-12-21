+++
title = "bucket"
kicker = "CT viewer in the browser"
thread = "tool"
summary = "A CT viewer that runs in the browser. Open a head CT and it traces the middle meningeal artery, labels the motor cortex and 50 more brain structures with our pigment model, and measures how close the artery comes to the cortex. We ran the same analysis over 11,736 head scans to see how close it comes across thousands of people."
repo = "https://github.com/thepiglab/bucket"
demo = "https://thepiglab.github.io/bucket/"
media = "bucket.webp"
media_alt = "A head CT as a 3D volume that turns, the brain inside it coloured by structure and the artery traced in cyan, beside a slice scrubbing through the same labelled brain"
media_caption = "A head CT in bucket: the brain coloured by structure, and the artery traced in cyan."
fit = "natural"
featured = true
+++

bucket opens a head CT in a browser tab. Nothing is installed and the scan stays on your machine.

It does two things a plain viewer does not. It traces the middle meningeal artery as a tree along the inside of the skull, and it labels the brain: the primary motor cortex and 50 more structures, left and right. The labels come from a small copy of [pigment](/work/pigment), our model for reading the brain on CT. Both run in the page and finish in seconds.

```picture
file = "bucket-artery.webp"
alt = "The inside of a skull from a CT scan. The artery is traced over the bone in cyan as a branching tree, and the motor cortex is filled in purple beneath it"
```

With the artery traced and the cortex labelled, the viewer measures how close the two come. We ran the same measurement over 11,736 public head scans, 23,164 sides of the head in all. On half of them the nearest branch passes within 0.8 mm of the motor cortex, and on nine in ten within 2.2 mm.

Pulled apart, the three pieces are the skull, the artery that runs along its inside, and the brain beneath it with the motor cortex in gold. The point where the artery comes closest to the cortex lines up across all three.

```picture
file = "bucket-exploded.webp"
alt = "From left to right, a skull, the branching red middle meningeal artery and the brain with the motor cortex in gold. Dashed lines join matching points, and rings mark where the artery comes closest to the motor cortex. A round inset shows a cross-section of the artery beside the cortex, 0.82 mm apart"
caption = "The skull, the middle meningeal artery and the brain, pulled apart. The rings mark the closest point in this head, 1.34 mm apart. The inset shows the typical gap across all 23,164 sides: 0.82 mm."
```

Put back together, the artery settles over the motor cortex and the skull closes over both.

```picture
file = "bucket-assembly.webp"
alt = "The artery moves onto the gold strip of motor cortex on the brain until the two rings overlap, the skull slides over them, and the three layers separate again"
caption = "The three layers coming together and apart again."
```

That is closer than it sounds. On 39 sides in a hundred the two touch, as far as the scan can tell.

It is also rarely just one branch. The artery splits as it climbs the skull, and several of its branches run close to the cortex on the same side.

```chart
title = "Five branches near the motor cortex"
sub = "How close each of the five nearest branches comes, over every side. The wider the shape, the more sides at that distance; the dot is the middle, the bar the middle half."
unit = "mm"
from = 0.0
to = 6.0
digits = 2
note = "Each side's branches are ranked by how close they come; some sides have fewer than five. A few lie further out than 6 mm and run off the right edge."

[[violin]]
label = "Nearest"
detail = "23,164 sides"
shape = [0.11, 0.32, 0.46, 0.67, 0.92, 1.0, 0.88, 0.72, 0.57, 0.47, 0.39, 0.32, 0.27, 0.23, 0.19, 0.17, 0.15, 0.12, 0.1, 0.09, 0.08, 0.06, 0.05, 0.04, 0.03, 0.03, 0.02, 0.02, 0.02, 0.01, 0.02, 0.02, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
low = 0.53
median = 0.82
high = 1.35
mark = true

[[violin]]
label = "2nd"
detail = "22,953 sides"
shape = [0.07, 0.19, 0.33, 0.5, 0.75, 0.96, 1.0, 0.93, 0.82, 0.7, 0.61, 0.52, 0.46, 0.42, 0.39, 0.37, 0.33, 0.28, 0.25, 0.22, 0.2, 0.17, 0.14, 0.11, 0.1, 0.09, 0.08, 0.07, 0.05, 0.04, 0.04, 0.04, 0.03, 0.03, 0.03, 0.03, 0.02, 0.02, 0.02, 0.02, 0.02, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01]
low = 0.71
median = 1.13
high = 1.91

[[violin]]
label = "3rd"
detail = "22,783 sides"
shape = [0.05, 0.14, 0.25, 0.41, 0.64, 0.87, 1.0, 0.99, 0.92, 0.84, 0.76, 0.69, 0.62, 0.56, 0.51, 0.49, 0.47, 0.44, 0.4, 0.36, 0.33, 0.3, 0.27, 0.23, 0.2, 0.17, 0.16, 0.14, 0.12, 0.11, 0.09, 0.08, 0.08, 0.07, 0.06, 0.06, 0.05, 0.05, 0.04, 0.04, 0.04, 0.04, 0.03, 0.03, 0.03, 0.03, 0.03, 0.02, 0.01]
low = 0.86
median = 1.43
high = 2.4

[[violin]]
label = "4th"
detail = "22,584 sides"
shape = [0.04, 0.1, 0.2, 0.34, 0.54, 0.77, 0.93, 1.0, 0.99, 0.93, 0.87, 0.81, 0.77, 0.72, 0.67, 0.62, 0.58, 0.55, 0.53, 0.5, 0.47, 0.43, 0.39, 0.35, 0.32, 0.29, 0.26, 0.23, 0.2, 0.18, 0.16, 0.14, 0.13, 0.12, 0.11, 0.11, 0.1, 0.1, 0.09, 0.09, 0.08, 0.08, 0.07, 0.07, 0.06, 0.06, 0.05, 0.04, 0.03]
low = 1.03
median = 1.75
high = 2.94

[[violin]]
label = "5th"
detail = "22,311 sides"
shape = [0.04, 0.09, 0.17, 0.29, 0.46, 0.65, 0.83, 0.94, 1.0, 1.0, 0.97, 0.93, 0.89, 0.85, 0.8, 0.76, 0.72, 0.68, 0.65, 0.61, 0.58, 0.54, 0.51, 0.47, 0.43, 0.4, 0.37, 0.34, 0.31, 0.28, 0.25, 0.23, 0.21, 0.2, 0.18, 0.17, 0.16, 0.15, 0.14, 0.14, 0.13, 0.12, 0.12, 0.11, 0.1, 0.09, 0.08, 0.07, 0.05]
low = 1.22
median = 2.1
high = 3.63
```

Even the fifth-nearest branch is usually about 2 mm away, and on 84 sides in a hundred it is within 5 mm.

Where the closest point falls is much the same from person to person: most often a spot on the side of the head above the temple, with a fainter band running from there up towards the top of the head.

```picture
file = "bucket-heatmap.webp"
alt = "A skull seen from the side, face to the right, painted dark red where the nearest artery branch most often comes closest to the motor cortex. A ring marks the darkest spot, on the side of the head above the temple, and a paler band runs from it up and back towards the top of the head"
caption = "Where the artery comes closest to the motor cortex, over all 23,164 sides. The ring marks the spot where it happens most often."
```

Turned around, the same map shows how the spot sits on the side of the head, just behind the forehead.

```picture
file = "bucket-skull-turn.webp"
alt = "The same skull turning slowly through a full circle, with the dark red patch on each side of the head above the temple"
caption = "The same map on a turning skull. Left and right sides are pooled, so both carry the same map."
```

You can also [turn the skull yourself](/work/bucket/skull): rotate it, zoom in, and switch the map on and off.

The artery has a front branch and a back branch, and either can be the one that comes closest. Across all the sides it is close to an even split: the back branch on 11,827, the front on 11,335.

The kind of scan changes the answer more than the person does. The artery shows up best on contrast scans, and there it measures closer to the cortex. Some of the spread between groups is the scan, not the anatomy.

```chart
title = "How close the nearest branch comes, by kind of scan"
sub = "Each shape is every side of that kind of scan; the dot is the middle."
unit = "mm"
from = 0.0
to = 5.0
digits = 2
note = "Measured automatically with the large pigment models. The cortex outline itself can be off by about a millimetre."

[[violin]]
label = "Radiotherapy scans"
detail = "1,007 sides"
shape = [0.68, 1.0, 0.94, 0.69, 0.49, 0.37, 0.29, 0.23, 0.19, 0.16, 0.14, 0.12, 0.1, 0.07, 0.05, 0.04, 0.04, 0.04, 0.03, 0.02, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.02, 0.01, 0.01, 0.01, 0.01, 0.0, 0.0, 0.0, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.0, 0.0]
low = 0.12
median = 0.3
high = 0.81

[[violin]]
label = "Contrast CT"
detail = "3,180 sides"
shape = [0.21, 0.6, 0.93, 1.0, 0.82, 0.6, 0.44, 0.34, 0.28, 0.22, 0.2, 0.2, 0.19, 0.16, 0.13, 0.11, 0.09, 0.08, 0.06, 0.05, 0.04, 0.04, 0.03, 0.02, 0.02, 0.02, 0.02, 0.02, 0.02, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.0, 0.01, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
low = 0.26
median = 0.45
high = 0.91
mark = true

[[violin]]
label = "Mixed hospital scans"
detail = "1,250 sides"
shape = [0.79, 0.9, 0.97, 1.0, 0.98, 0.93, 0.86, 0.76, 0.67, 0.58, 0.5, 0.44, 0.38, 0.33, 0.29, 0.26, 0.23, 0.21, 0.19, 0.17, 0.16, 0.15, 0.15, 0.14, 0.14, 0.13, 0.12, 0.12, 0.11, 0.1, 0.1, 0.1, 0.09, 0.09, 0.09, 0.09, 0.09, 0.08, 0.08, 0.07, 0.06, 0.06, 0.05, 0.05, 0.04, 0.04, 0.04, 0.03, 0.03]
low = 0.22
median = 0.72
high = 2.68

[[violin]]
label = "Stroke"
detail = "588 sides"
shape = [0.19, 0.41, 0.68, 0.9, 1.0, 0.99, 0.94, 0.91, 0.85, 0.72, 0.58, 0.48, 0.43, 0.4, 0.36, 0.31, 0.25, 0.2, 0.16, 0.12, 0.1, 0.09, 0.09, 0.08, 0.07, 0.05, 0.03, 0.02, 0.02, 0.02, 0.03, 0.03, 0.04, 0.03, 0.02, 0.01, 0.01, 0.0, 0.01, 0.01, 0.02, 0.02, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.0]
low = 0.44
median = 0.77
high = 1.25

[[violin]]
label = "Normal CT, no contrast"
detail = "10,576 sides"
shape = [0.0, 0.02, 0.09, 0.29, 0.62, 0.93, 1.0, 0.86, 0.69, 0.54, 0.43, 0.36, 0.31, 0.27, 0.23, 0.2, 0.18, 0.17, 0.15, 0.14, 0.12, 0.11, 0.09, 0.08, 0.07, 0.05, 0.04, 0.03, 0.03, 0.02, 0.02, 0.02, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
low = 0.59
median = 0.83
high = 1.36

[[violin]]
label = "Bleed in the head"
detail = "6,563 sides"
shape = [0.0, 0.02, 0.08, 0.24, 0.5, 0.76, 0.94, 1.0, 0.96, 0.87, 0.74, 0.63, 0.52, 0.43, 0.37, 0.32, 0.28, 0.24, 0.21, 0.19, 0.16, 0.12, 0.11, 0.11, 0.1, 0.07, 0.06, 0.05, 0.05, 0.04, 0.03, 0.03, 0.02, 0.02, 0.02, 0.01, 0.02, 0.02, 0.02, 0.02, 0.02, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 0.0]
low = 0.69
median = 0.98
high = 1.5
```

The viewer also estimates how wide the artery is at the point where it comes closest.

```chart
title = "How wide the artery is where it comes closest"
sub = "Estimated width of the nearest branch at its closest point, by kind of scan."
unit = "mm"
from = 0.25
to = 2.25
digits = 2
note = "On plain CT the artery is hard to see, and its width is estimated from the groove it leaves in the bone."

[[violin]]
label = "Contrast CT"
detail = "3,173 sides"
shape = [0.35, 0.56, 0.75, 0.87, 0.94, 0.97, 1.0, 1.0, 0.98, 0.94, 0.9, 0.86, 0.84, 0.82, 0.82, 0.83, 0.85, 0.86, 0.86, 0.86, 0.85, 0.82, 0.78, 0.73, 0.66, 0.58, 0.5, 0.44, 0.39, 0.34, 0.3, 0.26, 0.21, 0.17, 0.13, 0.11, 0.1, 0.09, 0.08, 0.08, 0.07, 0.07, 0.06, 0.06, 0.05, 0.05, 0.04, 0.03, 0.02]
low = 0.55
median = 0.85
high = 1.16
mark = true

[[violin]]
label = "Stroke"
detail = "586 sides"
shape = [0.47, 0.64, 0.79, 0.91, 0.98, 1.0, 0.99, 0.95, 0.88, 0.81, 0.75, 0.71, 0.7, 0.72, 0.75, 0.78, 0.79, 0.79, 0.77, 0.75, 0.71, 0.68, 0.65, 0.61, 0.58, 0.54, 0.49, 0.44, 0.39, 0.34, 0.29, 0.24, 0.19, 0.15, 0.11, 0.08, 0.06, 0.05, 0.04, 0.04, 0.03, 0.03, 0.03, 0.03, 0.03, 0.03, 0.03, 0.03, 0.02]
low = 0.5
median = 0.82
high = 1.13

[[violin]]
label = "Radiotherapy scans"
detail = "1,003 sides"
shape = [0.45, 0.66, 0.83, 0.94, 0.99, 1.0, 0.98, 0.94, 0.88, 0.82, 0.76, 0.71, 0.67, 0.64, 0.64, 0.64, 0.67, 0.69, 0.7, 0.68, 0.63, 0.56, 0.48, 0.4, 0.33, 0.28, 0.25, 0.23, 0.23, 0.23, 0.22, 0.18, 0.12, 0.07, 0.04, 0.03, 0.02, 0.02, 0.01, 0.01, 0.01, 0.01, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
low = 0.47
median = 0.71
high = 1.02

[[violin]]
label = "Bleed in the head"
detail = "6,542 sides"
shape = [0.3, 0.59, 0.84, 0.97, 1.0, 0.95, 0.84, 0.7, 0.56, 0.43, 0.32, 0.25, 0.21, 0.18, 0.16, 0.15, 0.14, 0.14, 0.15, 0.16, 0.16, 0.16, 0.15, 0.15, 0.15, 0.16, 0.17, 0.2, 0.23, 0.26, 0.22, 0.14, 0.06, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
low = 0.4
median = 0.52
high = 0.89

[[violin]]
label = "Mixed hospital scans"
detail = "1,246 sides"
shape = [0.29, 0.57, 0.82, 0.96, 1.0, 0.96, 0.86, 0.73, 0.59, 0.47, 0.39, 0.33, 0.29, 0.27, 0.25, 0.23, 0.2, 0.19, 0.18, 0.18, 0.17, 0.16, 0.14, 0.12, 0.1, 0.08, 0.06, 0.05, 0.04, 0.04, 0.03, 0.02, 0.01, 0.01, 0.01, 0.01, 0.02, 0.02, 0.02, 0.02, 0.01, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
low = 0.4
median = 0.51
high = 0.75

[[violin]]
label = "Normal CT, no contrast"
detail = "10,548 sides"
shape = [0.25, 0.58, 0.85, 0.97, 1.0, 0.94, 0.81, 0.64, 0.47, 0.33, 0.24, 0.18, 0.15, 0.13, 0.12, 0.11, 0.11, 0.12, 0.13, 0.14, 0.15, 0.16, 0.16, 0.16, 0.15, 0.14, 0.13, 0.14, 0.17, 0.22, 0.21, 0.13, 0.04, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
low = 0.39
median = 0.5
high = 0.85
```

On contrast scans, where the artery itself can be seen, the nearest branch is typically about 0.85 mm across. On plain CT the estimate comes out near 0.5 mm, not far above 0.3 mm, the smallest width the method can give. Those plain-CT widths are rough.

Age makes only a small difference. On 2,876 sides from contrast scans that came with the patient's age and sex, the gap grows by about 0.06 mm a decade.

```chart
title = "The gap grows a little with age"
sub = "Average closest approach of the nearest branch, by age, on contrast scans."
unit = "mm"
from = 0.0
to = 1.0
digits = 2
x = [30, 40, 50, 60, 70, 80]
x_names = ["under 40", "40s", "50s", "60s", "70s", "80+"]
x_label = "age"

[[series]]
name = "Women"
values = [0.47, 0.64, 0.72, 0.81, 0.81, 0.85]
mark = true

[[series]]
name = "Men"
values = [0.55, 0.74, 0.70, 0.74, 0.81, 0.75]
```

The chart covers 1,930 sides from women and 946 from men. The two sides of one head are alike but not the same: on 11,468 scans with both sides measured, they typically differ by about a quarter of a millimetre.

Around those tools it is a full viewer: 3D rendering with presets for surface, bone and vessels, slices along all three axes, a two-by-two layout with a shared crosshair like a clinical workstation, and measuring in any view. Under it is a Rust core compiled to WebAssembly, drawing with WebGL2.
