+++
title = "pigment"
kicker = "Brain labels on head CT"
thread = "image"
summary = "Models that label the brain on a head CT: the motor cortex and 50 more structures, left and right. CT barely shows them, so the models learned from patients who had both a CT and an MRI. The largest has about a billion parameters, and a copy small enough for a browser runs inside bucket."
media = "pigment.webp"
media_alt = "Slices through a head CT from the top of the brain down and back: the plain scan on the left, and on the right the same slice with each brain structure pigment-101 found filled in its own colour"
fit = "dark"
featured = true
model = true
+++

A head CT is the scan most patients get first, but on CT the folds and deep structures of the brain are hard to tell apart. On MRI they are easy. pigment finds them on the CT alone.

No one drew the labels by hand. For each patient in several public datasets who had both scans, an automatic method labelled the brain on the MRI, and the model learned to find the same structures on that patient's CT. Scans used to check it were kept apart from training, patient by patient.

To see more brains than the paired scans offer, a second model learned to turn an MRI into a CT, so brains that were only ever scanned by MRI could be used in training as well. Its newest version, tested on 91 scans it had not seen, is off by 7.6 units on average inside the brain, on a scale where water is 0 and air is -1000. The largest pigment model also labelled thousands of hospital CTs that had no MRI, and those went into training too. Only real CTs are used to check the result.

```picture
file = "pigment-mri2ct.webp"
alt = "Three slices side by side, moving through the head together: an MRI, the CT the model made from it, and the same patient's real CT"
caption = "An MRI, the CT made from it, and the patient's real CT."
```

```chart
title = "The small models keep up"
sub = "Overlap with the MRI labels (Dice), averaged over 100 structures on 142 scans set aside from training. 1.0 is a perfect match."
to = 1.0
digits = 3
note = "M is millions of parameters, a measure of a model's size. The labels come from an automatic method on MRI, not from a person."

[[bar]]
label = "1,111M"
detail = "graphics card"
value = 0.769

[[bar]]
label = "220M"
detail = "graphics card"
value = 0.766

[[bar]]
label = "57M"
detail = "graphics card"
value = 0.766

[[bar]]
label = "14M"
detail = "ordinary processor"
value = 0.756

[[bar]]
label = "9.5M"
detail = "browser, runs in bucket"
value = 0.718
mark = true
```

The smallest is the one in [bucket](/work/bucket). It is a 19 MB download and labels a whole scan in the page in a few seconds.

```picture
file = "pigment-bucket.webp"
alt = "A head CT in the bucket viewer: a 3D skull turning with the brain inside it coloured by structure, beside one slice with the same colours, then single structures picked out one at a time"
caption = "The browser model at work in bucket."
```

```chart
title = "Which structures does it find best?"
sub = "The same overlap for the browser model, one structure at a time."
to = 1.0
digits = 2

[[bar]]
label = "Thalamus"
value = 0.892

[[bar]]
label = "Brainstem"
value = 0.891

[[bar]]
label = "Motor cortex"
value = 0.844
mark = true

[[bar]]
label = "Putamen"
value = 0.834

[[bar]]
label = "Hippocampus"
value = 0.794

[[bar]]
label = "Insula"
value = 0.756

[[bar]]
label = "Broca's area"
value = 0.676

[[bar]]
label = "Visual cortex"
value = 0.557
```

Deep structures are mostly found better than the folds of the cortex. A second set of models concentrates on the motor cortex and 15 more structures, and does better there: 0.87 for the best, and 0.86 for the one small enough for a browser.

The models have since been run over 11,736 public head scans to measure how close an artery on the inside of the skull comes to the motor cortex. [bucket](/work/bucket) has the result. No expert has reviewed the outlines: they are an aid to looking, not a clinical annotation.
