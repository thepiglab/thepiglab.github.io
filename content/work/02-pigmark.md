+++
title = "PigMark"
kicker = "Benchmark for EEG models"
thread = "tool"
summary = "One test for every EEG model. PigMark puts each model through the same 26 tasks, from spotting seizures and staging sleep to reading imagined movement, and always scores it on people it has not seen. The results are an open leaderboard you can explore in the browser, next to real examples of the recordings."
repo = "https://github.com/thepiglab/pigmark"
demo = "https://thepiglab.github.io/pigmark/"
media = "pigmark.webp"
media_alt = "PigMark's leaderboard chart: each model's average score over 26 tasks against the hours it took to run. A dashed line joins the best score at each cost, from teacup-pEEG at about 63 up to big-pEEG v9.5 at about 74"
featured = true
+++

New EEG models usually come with their own tests, so it is hard to tell which one is better. PigMark gives them all the same one: 26 tasks in four groups, covering hospital and intensive care, sleep, brain-computer interfaces, and cognition.

Every task is split by person into five groups. Each group takes a turn as the test, so nobody is ever in both training and test, and every score comes with a 95% interval. Models are tested four ways: with their weights frozen and a simple or a stronger readout on top, trained fully on the task, and adapting as the data streams in.

The leaderboard has 33 entries so far: 15 models from other groups, 16 of our own [pEEG](/work/peeg) models, and two simple baselines. Full training has finished for 21 of them.

The tasks are far from equally hard. With full training, the best model scores 0.979 at spotting seizures in the Siena recordings, where guessing gives 0.5. At telling which of four directions a person is silently saying to themselves, the best scores 0.367, where guessing gives 0.25.

We make some of the models on the board, so it shows which tasks each model had already learned from, and can rank models on only the tasks that were new to them. The newest pEEG entries also ran on a corrected version of the data that the other groups' models have not all been rerun on yet, so the order at the top may still move.

The software that runs it is one program written in Rust, and other groups can plug in their own model. 19 of the 26 datasets can be downloaded without an agreement.
