+++
title = "UltraOink"
kicker = "Brain ventricles from ultrasound"
thread = "image"
summary = "Models that find the fluid-filled spaces deep in the brain, the ventricles, on an ultrasound scan and measure each one in millilitres. Labelled ultrasound is scarce, so they learned from MRI scans re-rendered as ultrasound. Small copies run in a browser tab and take under two seconds a scan. They do well on fetal scans and still struggle with adults."
repo = "https://github.com/thepiglab/ultraoink"
media = "ultraoink.webp"
media_alt = "Two slices through a 3D ultrasound of a newborn's head, taken through the soft spot on top, one from above and one from the front: the two large ventricles UltraOink found are filled in blue and orange"
media_caption = "A newborn's head scanned with ultrasound through the soft spot. The colours are the model's answer: these scans have no reference outline to check it against."
fit = "dark"
featured = true
model = true
+++

The ventricles are four connected spaces in the middle of the brain, filled with the same fluid that cushions it. When that fluid cannot drain they swell, and when the brain swells they are squeezed, so their size is one of the first things doctors check. MRI and CT show them clearly. Ultrasound is cheaper, fits at the bedside and in the operating room, and is how unborn babies and newborns are scanned, but it is grainy and sees only a wedge of the head.

UltraOink outlines the two large ventricles, left and right, and the two small ones beneath them, and gives the volume of each with a range it is 90% sure of. Where the scan does not reach, it fills in the rest from what it has learned about their shape.

Hardly anyone has ultrasound scans with the ventricles traced on them. So the models learned from about 1,100 brain MRIs, where the ventricles are easy to mark. A simulator replays each MRI as ultrasound: the grain, the shadows behind bone, and the narrow view through a gap in the skull, a newborn's soft spot or a mother's belly. A few real scans were mixed in: surgical ultrasound lined up with the same patient's MRI, and fetal ultrasound images with the large ventricles traced by hand.

A model with about 41 million parameters learned first, then taught one with about 9 million to give the same answers. The small one is a 35 MB download and measures a scan in about a second and a half on an ordinary processor, in the browser, without sending the scan anywhere.

```chart
title = "Good on fetal scans, not yet on adults"
sub = "How well the browser model's outline of the ventricles matches the reference (Dice), on scans it never trained on. 1.0 is a perfect match."
to = 1.0
digits = 2
note = "The reference is the ventricles traced on each patient's MRI. For fetal ultrasound it is the outline drawn on the 2D image, and only the large ventricle is scored."

[[bar]]
label = "MRI"
detail = "160 scans"
value = 0.89

[[bar]]
label = "Fetal ultrasound"
detail = "72 images"
value = 0.80
mark = true

[[bar]]
label = "Simulated ultrasound"
detail = "160 scans"
value = 0.79

[[bar]]
label = "Adults, in surgery"
detail = "20 patients, another hospital"
value = 0.28

[[bar]]
label = "Adults, through the skull"
detail = "16 scans"
value = 0.08
```

```picture
file = "ultraoink-adult-fetal.webp"
alt = "Left: a slice from an adult brain ultrasound taken during surgery, where the ventricles the model filled in cover only part of the larger shape traced on the patient's MRI. Right: a fetal head ultrasound, where the model's filled-in ventricle sits almost exactly inside the outline an expert drew"
caption = "An adult in surgery (left) and a fetus (right). Colour is the model's answer; white is the reference."
```

On real adult scans the outlines are still poor. The volumes hold up better in surgery: on those 20 patients the typical total was off by 3.9 mL, against an average of 23 mL. Through the intact skull they do not: the model guessed about twice the true volume. Bone blocks most of the sound there, and the simulator does not yet copy what is left closely enough.

Several of these numbers once looked far better. Looking at the model's outlines over the real scans showed why: scans where a ventricle was out of view were counted as perfect, and some of the surgical scans did not line up with their MRI. Those are fixed, and the numbers above are the honest ones.
