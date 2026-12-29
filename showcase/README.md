# Motion showcase

For the current vertical pilot, see [offline narration](../README.md#offline-narration). Generate the pilot before using the short post renderer. Rendered movies are local outputs.

## Earlier prototype

The illustrated preview uses programmed shapes, interface animation and original stereo sound effects. It contains no device recordings, personal content or music. The device screens and pointer path illustrate usage. They are not a performance measurement.

From a Windows development checkout with Python, Pillow, NumPy and FFmpeg on PATH, run `python showcase/render.py target/showcase`. Add `--portrait` after the output folder for a 1080 by 1920 cut with vertically arranged devices. Add `--stills` for the five key frames and sound effects alone. Change the TITLE constant to update the top label and final frame. The renderer reads the Windows Segoe UI fonts locally. Font files are not included.

The output is a 21-second, 1920 by 1080 H.264 video with 48 kHz stereo AAC. The WAV file is the separate sound effects mix.
