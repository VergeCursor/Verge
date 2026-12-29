"""Cut vertical feature posts. Run from public. Optional voice takes go in --voices."""
import argparse
import json
import subprocess
from pathlib import Path

cli = argparse.ArgumentParser()
cli.add_argument("--voices", type=Path, help="Directory of optional <post>.wav takes")
cli.add_argument("--out", type=Path, default=Path("showcase-output"))
cli.add_argument("--plan", type=Path, default=Path("showcase/posts.json"))
args = cli.parse_args()
args.out.mkdir(exist_ok=True, parents=True)
for name, cuts in json.loads(args.plan.read_text(encoding="utf8")).items():
    if not name.replace("-", "").isalnum():
        raise ValueError(name)
    # Half-open frame ranges keep adjacent shots from duplicating boundary frames.
    filters = []
    for i, (start, end) in enumerate(cuts):
        if not 0 <= start < end <= 450:
            raise ValueError((start, end))
        filters.append(
            f"[0:v]trim=start_frame={start}:end_frame={end},setpts=PTS-STARTPTS[v{i}]"
        )
    streams = "".join(f"[v{i}]" for i in range(len(cuts)))
    filters.append(f"{streams}concat=n={len(cuts)}:v=1:a=0[post]")
    inputs = ["-i", "site/pilot.mp4"]
    audio = ["-an"]
    if args.voices:
        take = args.voices / f"{name}.wav"
        duration = sum(b - a for a, b in cuts) / 30
        actual = float(subprocess.check_output([
            "ffprobe", "-v", "error", "-show_entries", "format=duration",
            "-of", "csv=p=0", str(take)
        ]))
        if actual > duration + 0.01:
            raise ValueError(f"{take} exceeds {duration:.2f}s")
        inputs += ["-i", str(take)]
        audio = ["-map", "1:a", "-af", "apad", "-shortest", "-c:a", "aac", "-b:a", "160k"]
    subprocess.run([
        "ffmpeg", "-v", "error", "-y", *inputs, "-filter_complex", ";".join(filters),
        "-map", "[post]", *audio, "-c:v", "libx264", "-threads", "4",
        "-preset", "veryfast", "-crf", "16", "-movflags", "+faststart",
        str(args.out / f"{name}.mp4")
    ], check=True)
