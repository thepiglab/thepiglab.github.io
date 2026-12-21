+++
title = "pEEGui"
kicker = "EEG viewer with models inside"
thread = "tool"
summary = "An EEG viewer that runs in the browser and opens recordings from your own computer or from a remote server. It runs pEEG in the page and draws what the model sees (seizures, ICU patterns, sleep stages) as lanes right under the expert's labels, so you can compare the two at a glance."
repo = "https://github.com/thepiglab/pEEGui"
media = "peegui.webp"
media_alt = "pEEGui showing a recording at seizure onset, with a model's seizure lane filling in beneath the expert's annotation"
media_caption = "A recording at the start of a seizure: the model's seizure lane fills in under the expert's label."
featured = true
+++

pEEGui is where we look at EEG. It opens a recording from the local disk, or from a cluster over ssh, and shows the traces alongside annotations, a hypnogram, scalp maps, trends and measurements.

The part we use most is the prediction lanes. The lab's [pEEG-Flow](/work/peeg) encoders run inside the page, and their output is drawn directly under the expert's labels: seizure, ICU patterns, sleep stage. You can scroll to the moment a model and a neurologist disagree and look at the signal that caused it.

For a small desktop viewer without the models, there is [oink](/work/oink).
