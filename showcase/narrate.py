"""Produce a synced local narration from a WebVTT script using Kokoro ONNX."""
import argparse
from pathlib import Path

import numpy as np
import soundfile as sf
from kokoro_onnx import Kokoro

parser = argparse.ArgumentParser()
parser.add_argument("models", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("--voice", default="am_puck")
parser.add_argument("--script", type=Path, default=Path("site/pilot.vtt"))
parser.add_argument("--duration", type=float, default=15.0)
args = parser.parse_args()
engine = Kokoro(str(args.models / "kokoro-v1.0.int8.onnx"), str(args.models / "voices-v1.0.bin"))
hz = 24000
track = np.zeros(round(args.duration * hz), dtype=np.float32)
cues = []
for block in args.script.read_text(encoding="utf-8-sig").strip().split("\n\n")[1:]:
    times, text = block.split("\n", 1)
    hour, minute, second = map(float, times.split(" --> ")[0].split(":"))
    start = round((hour * 3600 + minute * 60 + second) * hz)
    if cues and cues[-1][1].endswith(","):
        cues[-1][1] += " " + text
    else:
        cues.append([start, text])
for i, (start, text) in enumerate(cues):
    samples, rate = engine.create(
        " ".join(text.split()), voice=args.voice, speed=1.03,
        lang="en-gb" if args.voice.startswith("b") else "en-us", clause_pause=0.04,
    )
    limit = cues[i+1][0] if i+1 < len(cues) else len(track)
    if rate != hz or start + len(samples) > limit:
        raise ValueError(f"Adjust timing or shorten line {i+1}")
    track[start:start+len(samples)] = samples
if not cues:
    raise ValueError("No narration cues")
sf.write(args.output, track, hz)
