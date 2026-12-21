+++
title = "PigMark"
kicker = "Benchmark for EEG models"
thread = "tool"
summary = "One test for every EEG model. PigMark puts each model through the same 26 tasks, from spotting seizures and staging sleep to reading imagined movement, and always scores it on people it has not seen. The results are an open leaderboard you can explore in the browser, with a page for every task and every model."
repo = "https://github.com/thepiglab/pigmark"
demo = "https://thepiglab.github.io/pigmark/"
demo_label = "Leaderboard"
media = "pigmark.webp"
media_alt = "PigMark's task map as a ring chart: the inner ring splits its 26 tasks into four fields (clinical and intensive care, sleep, brain-computer interfaces, and cognition), and the outer ring breaks each field into the kinds of task in it, such as seizure detection, sleep staging and motor imagery"
media_caption = "PigMark's 26 tasks, grouped into four fields and the kinds of task in each."
featured = true
+++

New EEG models usually come with their own tests, so it is hard to tell which one is better. PigMark gives them all the same one: 26 tasks in four groups, covering hospital and intensive care, sleep, brain-computer interfaces, and cognition.

Every task is split by person into five groups. Each group takes a turn as the test, so nobody is ever in both training and test, and every score comes with a 95% interval. Models are tested four ways: with their weights frozen and a simple or a stronger readout on top, trained fully on the task, and adapting as the data streams in.

The leaderboard has 39 entries so far: 29 models from other groups, 8 of our own [pEEG](/work/peeg) models, and two simple baselines. Full training has finished for 36 of them. Next to each score it lists how big the model is, how long it took to run, the memory it needed and how fast it answers.

The tasks are far from equally hard. With full training, the best model that had not seen the Siena recordings before scores 0.967 at spotting seizures in them, where guessing gives 0.5. At telling which of four directions a person is silently saying to themselves, the best model new to the task scores 0.263, where guessing gives 0.25.

We make some of the models on the board, so it shows which tasks each model had already learned from, and can rank models on only the tasks that were new to them. Every model, ours and everyone else's, runs on the same corrected version of the data.

Separate stress tests check how models hold up when things go wrong or change: electrodes dropping out, noise from intensive care equipment, a different way of wiring the electrodes, and telling which side of the brain an abnormal pattern comes from.

The software that runs it is one program written in Rust, and other groups can plug in their own model. 19 of the 26 datasets can be downloaded without an agreement.
