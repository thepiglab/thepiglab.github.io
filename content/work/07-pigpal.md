+++
title = "Pig Pal"
kicker = "Surgical monitor recorder"
thread = "tool"
summary = "A desktop app that listens to a Waveline Pro patient monitor over Ethernet. It records the raw bytes, the decoded vitals, notes, markers and audio, then replays the session with the notes on the timeline."
repo = "https://github.com/thepiglab/pigpal"
media = "pigpal.webp"
media_alt = "Pig Pal replaying a saved session: ECG, pleth and arterial traces sweep across a monitor view while a note from surgery appears on the timeline"
media_caption = "Pig Pal replaying a saved session, with a note from surgery on the timeline."
featured = true
+++

Pig Pal sits next to the patient monitor during surgery. It receives the monitor's data over Ethernet, shows it in a view laid out like the monitor itself, and records everything: raw bytes, decoded vitals, typed notes, markers and audio.

Afterwards the session replays. Notes taken during the procedure appear on the timeline, and choosing one jumps the monitor to that moment. Audio can be transcribed offline, and a session exports to CSV. A rhythm watch that looks for ventricular arrhythmia and pulse loss without raising alarms, built on our ECG models, is in development and not yet in a release.

Release builds exist for macOS and Windows. For machines with a screen and no data port, there is [iOink](/work/ioink).
