+++
title = "pEEG"
kicker = "EEG foundation models"
thread = "brain"
summary = "A foundation model for EEG: a family of models that learned what brain recordings look like from thousands of hours of clinical EEG with no labels. One model can then be pointed at many tasks, such as spotting seizures, staging sleep and reading ICU patterns. The best of them lead PigMark, our 26-task benchmark, and the smallest are light enough to run in a browser tab."
demo = "https://huggingface.co/spaces/mkieffer/eeg-encoder-demo"
media = "peeg.webp"
media_alt = "pEEG-Flow 6M with a frozen encoder and one linear layer per task, on unseen patients: AUROC from 0.999 for seizures in children down to 0.768 for normal against abnormal recordings"
fit = "contain"
featured = true
model = true
+++

pEEG began as one model and is now a family. Each encoder turns a window of EEG into features, and a small linear head per task turns the features into an answer: is a seizure under way, which sleep stage is this, which pattern is on an ICU recording.

The first models came in two lines. One cuts each channel into half-second patches and trains a Transformer to predict a teacher's features for the patches that are hidden; it comes in 18M, 39M, 279M and 605M sizes, and the two small ones are distilled from the largest. The other, pEEG-Flow, skips patches. It reads the raw 200 Hz waveform with a small U-Net over time and attention across electrodes that knows where each electrode sits, so any 10-20 montage works. It is trained to remove noise from the waveform and to agree with the 605M model's features.

Pretraining uses the Temple University Hospital EEG corpus and public sleep recordings; the largest multi-source models add more collections, 24 in all. Every patient in an evaluation split was taken out first.

With the encoder frozen and only linear heads trained, the 6M pEEG-Flow model reaches an AUROC of 0.999 for seizures on CHB-MIT and 0.962 on Siena, on patients it has not seen, and a balanced accuracy of 0.751 on five-stage sleep. It is a 5 MB download and scores a ten-second window in about half a second in a desktop browser. These are single runs, and some heads are weak: motor imagery and dementia are near chance. It is a research model, not a medical device.

The newer models are tested on [PigMark](/work/pigmark), the same 26 tasks for every EEG model, always scored on people left out of training. pEEG v8 is the fairest one to compare, because it learned with no labels and the benchmark lists no overlap between its training data and any of the tasks.

```chart
title = "Average score over 26 EEG tasks"
sub = "Each model trained fully on each task, then scored on people it had not seen. Higher is better."
to = 1.0
digits = 3
note = "PigMark, 14 December 2026, five folds. Each score is good to about ±0.01, so pEEG v8 and Universal Brain Base are too close to call. Universal Brain Base had already seen data from 15 of the tasks, and the next three models from 4."

[[bar]]
label = "pEEG v8"
detail = "ours, learned without labels"
value = 0.701
mark = true

[[bar]]
label = "Universal Brain Base"
value = 0.696

[[bar]]
label = "REVE-Large"
value = 0.667

[[bar]]
label = "LaBraM-Base"
value = 0.644

[[bar]]
label = "CBraMod"
value = 0.555

[[bar]]
label = "No pretrained model"
detail = "simple measures of the signal"
value = 0.553
```

Our highest scorer, big-pEEG v9.5, averages 0.738. That is not a like-for-like win: it also learned from labels for 19 of the 26 tasks beforehand, and it ran on a corrected version of the data.

Size matters less than you might expect. We trained four small models to copy the large ones, and the smallest, about a thousandth of the size, keeps most of the score.

```chart
title = "Small models keep most of the score"
sub = "The same average over 26 tasks, for five pEEG models tested the same way."
to = 1.0
digits = 3
note = "M is millions of parameters, a measure of a model's size. All five had learned from labels for 19 of the 26 tasks beforehand."

[[bar]]
label = "teacup-pEEG"
detail = "0.13M, a 0.3 MB file"
value = 0.630
mark = true

[[bar]]
label = "piglet-pEEG"
detail = "1M"
value = 0.651

[[bar]]
label = "smol-pEEG"
detail = "5M"
value = 0.663

[[bar]]
label = "base-pEEG"
detail = "25M"
value = 0.673

[[bar]]
label = "big-pEEG v9.5"
detail = "144M"
value = 0.738
```

```picture
file = "mock-tweet.webp"
alt = "A mock-up of a tweet that reads \"this model mogs\" over a photograph of a pig's head marked with numbered EEG electrode positions. The tweet is made up."
caption = "Not a real tweet: we made it up for fun."
```

An earlier idea, letting the model learn where its own tokens begin and end, did not beat fixed patches and was set aside. The lab's earlier signal work on spinal cord evoked potentials used small task-specific models and is folded into this line of work.

Weights for the earlier models are on Hugging Face, and [pEEGui](/work/peegui) runs the pEEG-Flow ones in the page. The models scored on PigMark are not released yet.
