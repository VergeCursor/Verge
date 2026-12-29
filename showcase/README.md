# Motion showcase

## Vertical pilot

The renderer uses local Flaviotte.ttf and Shippori-Reader.ttf in `iPad USB/fonts`. Supply licensed copies for rendering. The monochrome artwork can be rendered with `python showcase/pilot.py` on Windows with Pillow and NumPy. To re-render the film, supply a 15-second narration WAV as the first argument and install FFmpeg. The English script and timing are in `site/pilot.vtt`.

For short feature edits, run `python showcase/posts.py`. The default exports are silent. Edit `showcase/posts.json` to arrange shots using inclusive start and exclusive end frames at 30 fps. Pass `--voices DIR` for one narration WAV per post named after its key. Each take must fit the edit. Review the timing and captions for each post before publishing.

### Offline narration

Use a separate media environment with kokoro-onnx 0.7.0 and soundfile. Put kokoro-v1.0.int8.onnx and voices-v1.0.bin from the [Kokoro ONNX model release](https://github.com/thewh1teagle/kokoro-onnx/releases/tag/model-files-v1.0) in a local models directory outside the repository. The controller does not need these packages or assets.

Run `python showcase/narrate.py PATH_TO_MODELS target/read.wav` from the repository root. It reads the English cues from site/pilot.vtt and defaults to am_puck. Add `--voice am_fenrir` to compare a second voice. Review each take before rendering with `python showcase/pilot.py target/read.wav`.

## Earlier prototype

The illustrated preview uses programmed shapes, interface animation and original stereo sound effects. It contains no device recordings, personal content or music. The device screens and pointer path illustrate usage. They are not a performance measurement.

From a Windows development checkout with Python, Pillow, NumPy and FFmpeg on PATH, run `python showcase/render.py target/showcase`. Add `--portrait` after the output folder for a 1080 by 1920 cut with vertically arranged devices. Add `--stills` for the five key frames and sound effects alone. Change the TITLE constant to update the top label and final frame. The renderer reads the Windows Segoe UI fonts locally. Font files are not included.

The output is a 21-second, 1920 by 1080 H.264 video with 48 kHz stereo AAC. The WAV file is the separate sound effects mix.
