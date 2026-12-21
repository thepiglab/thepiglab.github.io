+++
title = "pEEG"
kicker = "EEG foundation models"
thread = "brain"
summary = "A foundation model for EEG: a family of models that learned what brain recordings look like from more than 20,000 hours of EEG, mostly with no labels. One model can then be pointed at many tasks, such as spotting seizures, staging sleep and reading ICU patterns. The best of them lead PigMark, our 26-task benchmark, and the smallest are light enough to run in a browser tab."
demo = "https://huggingface.co/spaces/mkieffer/eeg-encoder-demo"
media = "peeg.webp"
media_alt = "Chart of PigMark score, out of 100 and higher is better, against model size in millions of parameters on a log scale from 0.1 to a few hundred. The pink pEEG models fill the top of the chart: base-pEEG, at 23 million parameters, scores highest at about 80, and the smallest, lil-pEEG at 0.2 million, scores about 69, level with the best models from other labs at about 68 to 70. A red line marks the simple no-model baseline at about 55."
media_caption = "PigMark's leaderboard: each model's score against its size. The pink dots are pEEG models."
fit = "contain"
featured = true
model = true
+++

pEEG began as one model and is now a family. Each encoder turns a window of EEG into features, and a small linear head per task turns the features into an answer: is a seizure under way, which sleep stage is this, which pattern is on an ICU recording.

The first models came in two lines. One cuts each channel into half-second patches and trains a Transformer to predict a teacher's features for the patches that are hidden; it comes in 18M, 39M, 279M and 605M sizes, and the two small ones are distilled from the largest. The other, pEEG-Flow, skips patches. It reads the raw 200 Hz waveform with a small U-Net over time and attention across electrodes that knows where each electrode sits, so any 10-20 montage works. It is trained to remove noise from the waveform and to agree with the 605M model's features. The current generation comes in six sizes, from 0.2M to 135M parameters, all trained on the same data.

The first models were pretrained on the Temple University Hospital EEG corpus and public sleep recordings; the largest multi-source models added more collections, 24 in all. The current generation learned with no labels from 21,718 hours of EEG from 20,709 people in 84 public collections, then trained on the training part of most PigMark tasks. Every patient in an evaluation split was taken out first.

With the encoder frozen and only linear heads trained, the 6M pEEG-Flow model reaches an AUROC of 0.999 for seizures on CHB-MIT and 0.962 on Siena, on patients it has not seen, and a balanced accuracy of 0.751 on five-stage sleep. It is a 5 MB download and scores a ten-second window in about half a second in a desktop browser. These are single runs, and some heads are weak: motor imagery and dementia are near chance.

The newer models are tested on [PigMark](/work/pigmark), the same 26 tasks for every EEG model, always scored on people left out of training, alongside 31 models from other labs and simple baselines. The pEEG models lead, but it is not a like-for-like win: they had already trained on the training part of 19 of the 26 tasks, more than any other model on the board.

```chart
title = "Average score over 26 EEG tasks"
sub = "Each model trained fully on each task, then scored on people it had not seen. Higher is better."
to = 1.0
digits = 3
note = "PigMark, 19 December 2026, five folds. Each score is good to about ±0.01. Before the test, the pEEG model had trained on the training part of 19 of the tasks, Universal Brain Base had seen data from 15, and the next three models from 4."

[[bar]]
label = "base-pEEG"
detail = "ours, 23M"
value = 0.798
mark = true

[[bar]]
label = "Universal Brain Base"
value = 0.697

[[bar]]
label = "REVE-Large"
value = 0.685

[[bar]]
label = "LaBraM-Base"
value = 0.654

[[bar]]
label = "CBraMod"
value = 0.554

[[bar]]
label = "No pretrained model"
detail = "simple measures of the signal"
value = 0.553
```

Size matters less than you might expect. The middle size, base-pEEG, scores highest, and the two larger ones do no better. pEEglet, about a twenty-fifth of its size at 0.9M parameters, still scores 0.740, above every model from other labs. The previous generation's largest model, big-pEEG v9 at 152M, scores 0.746.

```chart
title = "Small models keep most of the score"
sub = "The same average over 26 tasks, for the six current pEEG sizes."
to = 1.0
digits = 3
note = "M is millions of parameters, a measure of a model's size. All six learned from the same data and had trained on the training part of 19 of the 26 tasks beforehand."

[[bar]]
label = "lil-pEEG"
detail = "0.2M"
value = 0.689
mark = true

[[bar]]
label = "pEEglet"
detail = "0.9M"
value = 0.740

[[bar]]
label = "smol-pEEG"
detail = "5.5M"
value = 0.780

[[bar]]
label = "base-pEEG"
detail = "23M"
value = 0.798

[[bar]]
label = "67-pEEG"
detail = "65M"
value = 0.793

[[bar]]
label = "big-pEEG"
detail = "135M"
value = 0.778
```

```picture
file = "mock-tweet.webp"
alt = "A mock-up of a tweet that reads \"this model mogs\" over a photograph of a pig's head marked with numbered EEG electrode positions. The tweet is made up."
caption = "Not a real tweet: we made it up for fun."
```

An earlier idea, letting the model learn where its own tokens begin and end, did not beat fixed patches and was set aside. The lab's earlier signal work on spinal cord evoked potentials used small task-specific models and is folded into this line of work.

Weights for the earlier models are on Hugging Face, and [pEEGui](/work/peegui) runs the pEEG-Flow ones in the page. The models scored on PigMark are not released yet.
