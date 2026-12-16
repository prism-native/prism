# Lossless video compressor

This example uses the native Prism file dialogs and the permission-gated process API to run [FFmpeg](https://ffmpeg.org/).

It encodes video with `libx264 -qp 0`, which is lossless: decoding the result produces the same video pixels as the input. Audio and subtitle streams are copied without re-encoding. The output is created beside the source with a `_lossless` suffix, such as `clip_lossless.mp4`.

Lossless encoding preserves quality, but it cannot guarantee a smaller file. The source video must have FFmpeg available as `ffmpeg` on `PATH`. On Windows, verify this with `Get-Command ffmpeg`; restart Prism after installing it or changing `PATH`.

Run it from the repository root:

```powershell
prism run examples/video-compressor
```
